//! A request that a model does as it does things in Live: it writes the whole
//! way at once, and looks again only where it has to. That takes a model that
//! is kept running, which is Claude Code. The planner asks the others.

use std::rc::{Rc, Weak};

use dardo_kernel::job::unless;
use dardo_kernel::{Conversation, Frame, ModelError, StreamTiming};
use dardo_live::{Answer, Errand, Past, Reaches, after_the_end, instructions};
use dardo_planner::{Briefing, Outcome};
use dardo_protocol::{Label, Mode};
use futures_util::StreamExt;
use futures_util::future::{LocalBoxFuture, join};
use futures_util::stream::LocalBoxStream;
use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::{AtWork, More, Planning};
use crate::session::board::Ending;
use crate::session::desk::LiveDesk;
use crate::session::spoken::Spoken;
use crate::session::workplace::{Cut, cut};

impl Planning {
    /// Has a model started for what the user asks next.
    pub async fn get_ready(&self) {
        if let Some(mut model) = self.for_an_errand() {
            // Whoever asks it gets the problem.
            let _ = model.ready().await;
            self.next.replace(Some(model));
        }
    }

    /// `None`: the planner has to do it. Only Drive has all of the screen to
    /// act on.
    pub(super) fn for_an_errand(&self) -> Option<Box<dyn Conversation>> {
        let place = &self.place;
        if place.terms.mode() != Mode::Drive {
            return None;
        }
        self.next.take().or_else(|| {
            let system = instructions(place.terms.platform, Reaches::AsRequest);
            place.services.conversation(&place.config.provider, &system)
        })
    }

    pub(super) async fn run_errand(
        self: &Rc<Self>,
        at_work: &AtWork,
        model: Box<dyn Conversation>,
        asks: Option<String>,
    ) -> Ending {
        let (place, task) = (&self.place, at_work.task);
        place.show(Label::Thinking);
        let (title, spec) = (at_work.asked.cause().task, model.name().to_owned());
        let Briefing { mut hints, app_notes } = self.briefing(task, at_work.turn.trace());
        let is_new = asks.is_none();
        // Another program sees on its picture what an app asks, and can ask for more.
        // What went on by itself would be in nobody's name, and wait for no yes.
        let is_theirs = at_work.asked.cause().asked.program().is_none();
        hints.extend(asks.map(|asks| after_the_end(&asks)));
        let about = app_notes().map(|notes| notes.told().join("\n"));
        let desk = LiveDesk {
            place: place.clone(),
            planning: self.clone(),
            turn: Some(at_work.turn.clone()),
            asked: at_work.asked.clone(),
            spoken: Spoken::new(place.clone(), at_work.turn.trace().clone()).into(),
            live: Weak::new(),
        };
        let (begins, began) = oneshot::channel();
        let begins = Some(begins);
        // Another program says by itself what is left to do. Their list is not for it, and one
        // of its own never takes the place of that.
        let past = if is_theirs {
            self.memory.past.clone()
        } else {
            Past::default()
        };
        let (words, more) = unbounded_channel();
        self.more.replace(Some(More { words, along: vec![] }));
        let errand = Errand {
            model: Box::new(Watched { model, begins }),
            finder: desk.finder(None),
            online: place.config.online.clone(),
            steps: place.config.most_turns() as usize,
            is_new,
            tongue: place.tongue(),
            more,
            past,
        };
        let work = errand.run(about.into_iter().chain(hints).collect(), &title);
        // A request that interrupts this one must not wait until a model has
        // started for it. Before the first reply, that would slow this one down.
        let next = async {
            let _ = began.await;
            self.get_ready().await;
        };
        let work = async { join(work, next).await.0 };
        let began = Instant::now();
        let ended = unless(cut(&at_work.turn, self.too_late()), work).await;
        // With what they added to it since.
        let title = at_work.asked.cause().task;
        let outcome = match ended {
            Err((Cut::Stopped, _)) => return Ending::Stopped,
            Err((Cut::Late, _)) => Outcome::OutOfTime,
            Ok(Answer::Given(words)) => {
                // Once is enough.
                if is_new && is_theirs {
                    self.looks_after(task, format!("{title} {words}"));
                }
                Outcome::Done {
                    summary: Some(words).filter(|words| !words.is_empty()),
                }
            }
            Ok(Answer::Asked(question)) => Outcome::Asked { question },
            Ok(Answer::GaveUp(failure)) => return self.did_not_work(task, &title, &failure),
            Ok(Answer::Unfinished(steps)) => Outcome::OutOfTurns(steps as u32),
            Ok(Answer::Stuck) => Outcome::Stuck(vec![]),
            Ok(Answer::Blocked(by)) => Outcome::Blocked(by),
            Ok(Answer::Failed(error)) => Outcome::call_failed(&spec, &error, ""),
        };
        self.remember(task, &title, &outcome, "");
        let left = is_theirs.then(|| self.memory.past.left_since(began, place.tongue()));
        self.report(task, &outcome, &spec, left.flatten())
    }
}

/// A conversation that drops `begins` when its first reply does.
struct Watched {
    model: Box<dyn Conversation>,
    begins: Option<oneshot::Sender<()>>,
}

impl Conversation for Watched {
    fn name(&self) -> &str {
        self.model.name()
    }

    fn ready(&mut self) -> LocalBoxFuture<'_, Result<bool, ModelError>> {
        self.model.ready()
    }

    fn ask<'a>(
        &'a mut self,
        text: &'a str,
        images: &'a [Rc<Frame>],
        timing: &'a StreamTiming,
    ) -> LocalBoxStream<'a, Result<String, ModelError>> {
        let begins = &mut self.begins;
        Box::pin(
            self.model
                .ask(text, images, timing)
                .inspect(move |_| drop(begins.take())),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_gate::AskedFor;
    use dardo_kernel::ModelError;
    use dardo_kernel::config::{Config, SpokenShortcut};
    use dardo_kernel::online::OFFLINE;
    use dardo_kernel::testing::{Reply, ScriptedModel};
    use dardo_planner::why_unread;
    use dardo_protocol::Origin;
    use dardo_protocol::brain::Unread;
    use serde_json::json;
    use tokio::time::sleep;

    use super::*;
    use crate::session::planning::Wanted;
    use crate::session::testing::{World, judged, judged_by_words, named};

    /// The model that is kept running plays `replies`; the planner has none.
    fn world<R: Into<Reply>>(mode: &str, replies: impl IntoIterator<Item = R>) -> (World, Rc<ScriptedModel>) {
        let (world, _) = World::planning(json!({"mode": mode}), [""; 0]);
        let kept = ScriptedModel::new(replies);
        world.services.kept.replace(Some(kept.clone()));
        (world, kept)
    }

    async fn ask(world: &World, wanted: Wanted) -> serde_json::Value {
        let started = world.session.planning.start(wanted).unwrap();
        started.work.await.unwrap();
        // Let the app read the last of it.
        sleep(Duration::from_millis(1)).await;
        json!(world.place.board.describe(started.task).unwrap())
    }

    fn typed(words: &str) -> Wanted {
        Wanted::new(words, Origin::User)
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_whole_way_is_one_reply() {
        let (world, model) = world("drive", ["press tab\npress space\nDONE Checked."]);
        let done = ask(&world, typed("check the box")).await;
        assert_eq!(world.app.lines(), ["press tab", "press space"]);
        assert_eq!((&done["state"], &done["notes"]), (&json!("done"), &json!(["Checked."])));
        assert_eq!(world.app.heard("say"), [json!({"text": "Checked."})]);
        assert_eq!(world.app.labels(), ["Thinking", "Working", "Listening"]);
        let told = model.prompt(0);
        assert!(
            told.contains("[the user asks] check the box") && model.sent.borrow()[0].images == 1,
            "{told}"
        );
        assert!(!world.place.floor.is_busy());
    }

    /// What the model is told, and the lines that ran by the time it answers.
    async fn first_step(terms: serde_json::Value, open: &[&str], words: &str) -> (String, Vec<String>) {
        let slow = Reply {
            before_first: Duration::from_secs(1),
            ..Reply::from("DONE")
        };
        let (world, _) = World::planning(terms, [""; 0]);
        let model = ScriptedModel::new([slow]);
        world.services.kept.replace(Some(model.clone()));
        world.app.apps.replace(vec!["Safari"]);
        world
            .place
            .config
            .open
            .set(open.iter().map(|name| (*name).into()).collect());
        ask(&world, typed(words)).await;
        (model.prompt(0), world.app.lines())
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_app_opens_while_the_model_reads_the_request() {
        let terms = || json!({"mode": "drive", "capabilities": ["ax.app"]});
        let (told, lines) = first_step(terms(), &[], "Abre Safari y busca vuelos a Roma").await;
        assert_eq!(lines, ["open \"Safari\""]);
        assert!(told.contains("runs already: open \"Safari\"."), "{told}");
        for (terms, words) in [
            // Nothing here is called so.
            (terms(), "Abre Roma y busca un hotel"),
            // It covers what they mean.
            (terms(), "Abre Safari y resume esta página"),
            // The app cannot say what there is.
            (json!({"mode": "drive"}), "Abre Safari y busca vuelos a Roma"),
        ] {
            let (told, lines) = first_step(terms, &[], words).await;
            assert!(lines.is_empty() && !told.contains("runs already"), "{words}: {told}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_tab_comes_to_the_front_while_the_model_reads_the_request() {
        let terms = || json!({"mode": "drive", "capabilities": ["ax.app"]});
        let open = &["✳ dardo"][..];
        for words in [
            "Vete a Dardo y dile que siga",
            "Vete a la pestaña de Dardo y dile que siga",
        ] {
            let (told, lines) = first_step(terms(), open, words).await;
            assert_eq!(lines, ["tab \"Dardo\""], "{words}");
            assert!(told.contains("runs already: tab \"Dardo\"."), "{told}");
            assert!(!told.contains('✳'), "what else is open is nobody's business: {told}");
        }
        for (open, words) in [
            (&[][..], "Vete a la pestaña de Dardo y dile que siga"),
            (open, "Vete a la pestaña de Audio y dile que siga"),
            // Its place is not known, nor whether there are so many.
            (open, "Vete al tab dos y dile que siga"),
        ] {
            let (told, lines) = first_step(terms(), open, words).await;
            assert!(lines.is_empty() && !told.contains("runs already"), "{words}: {told}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn without_internet_it_waits_and_makes_room_for_another() {
        for (last, asks, lines, others) in [
            (
                "then save it",
                "then save it",
                &["press tab"][..],
                "\"check the box\" and \"and the one below it\".",
            ),
            // That needs no model, and then the one before it goes on.
            (
                "next tab",
                "and the one below it",
                &["press control+tab", "press tab"],
                "\"check the box\".",
            ),
        ] {
            let (world, model) = world("drive", ["press tab\nDONE Sent."]);
            world.place.config.online.set(false);
            for words in ["check the box", "and the one below it", last] {
                world.session.planning.begin(typed(words)).await.unwrap();
                sleep(Duration::from_secs(600)).await;
            }
            assert_eq!(
                (model.turns(), world.app.labels().pop()),
                (0, Some("Thinking".to_owned()))
            );
            assert_eq!(world.app.values("say", "text"), [OFFLINE[0]; 3]);
            world.place.config.online.set(true);
            sleep(Duration::from_secs(1)).await;
            assert_eq!(world.app.lines(), lines);
            assert_eq!(model.turns(), 1);
            let told = model.prompt(0);
            assert!(told.contains(&format!("[the user asks] {asks}")), "{told}");
            let others = format!("another one of theirs that was at work: {others}");
            assert!(told.contains(&others), "{told}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_users_own_words_go_along() {
        let (world, model) = world("drive", ["DONE", "DONE"]);
        ask(&world, typed("look what is new in graphana")).await;
        assert!(!model.prompt(0).contains("own words"));
        world.place.config.words.set(vec!["Grafana".into()]);
        ask(&world, typed("look what is new in graphana")).await;
        let told = model.prompt(1);
        assert!(
            told.contains("as they write them: Grafana.") && told.contains("new in graphana"),
            "{told}"
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_is_the_users_own_is_nothing_for_another_program() {
        const CHANGES: &str =
            "learn \"Grafana\"\nunlearn \"Figma\"\nshortcut \"mail\"\ntask \"Buy milk\"\nuntask \"Ana\"\ntasks";
        for (asked, words, shortcuts, to_do) in [
            (None, "Grafana", 0, "Buy milk"),
            (Some(AskedFor::by_a_program("Claude Code")), "Figma", 1, "Call Ana"),
        ] {
            let (world, model) = world("drive", [CHANGES, "DONE"]);
            let is_refused = asked.is_some();
            let config = &world.place.config;
            config.words.set(vec!["Figma".into()]);
            let mail = SpokenShortcut {
                says: "mail".into(),
                means: "open Gmail".into(),
            };
            config.shortcuts.set(vec![mail], true);
            config.to_do.set(vec!["Call Ana".into()]);
            let wanted = Wanted {
                asked,
                ..typed("forget Figma and the shortcut mail, learn Grafana, and I called Ana")
            };
            ask(&world, wanted).await;
            assert_eq!(
                (config.words.list(), config.shortcuts.list().len(), config.to_do.list()),
                (vec![words.into()], shortcuts, vec![to_do.into()])
            );
            let told = model.prompt(1);
            assert_eq!(told.contains("only the user changes"), is_refused, "{told}");
            assert_eq!(told.contains("Call Ana"), !is_refused, "{told}");
        }
    }

    /// What the user is asked while a request runs that is these lines, written
    /// by the planner and by the model that is kept running. They say yes.
    async fn questions(asked: &str, lines: &str, can: &[&str], setup: impl Fn(&World)) -> [Vec<String>; 2] {
        let mut questions = [vec![], vec![]];
        for (at_once, questions) in [false, true].into_iter().zip(&mut questions) {
            let planned = ScriptedModel::new([&*format!("{lines}done \"did it\"\n")]);
            let terms = json!({"mode": "drive", "capabilities": can});
            let world = World::with(terms, planned, judged_by_words());
            if at_once {
                let kept = ScriptedModel::new([&*format!("{lines}DONE Did it.")]);
                world.services.kept.replace(Some(kept));
            }
            world.app.says_yes.set(true);
            setup(&world);
            ask(&world, typed(asked)).await;
            *questions = world.app.values("confirm.request", "summary");
        }
        questions
    }

    /// Where nobody knows what a click or a Return does, what was asked says
    /// how risky it is.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_gate_hears_what_was_asked_whoever_writes_the_lines() {
        const MESSAGE: &str = "press cmd+n\ntype \"Bob\"\npress return\ntype \"I am late\"\npress return\n";
        const CLICK: &str = "click 10 10\n";
        for (asked, lines, asks) in [
            // They said so.
            ("Send Bob a message: I am late", MESSAGE, 0),
            ("Delete the last report", CLICK, 0),
            ("Note down that Bob is late", MESSAGE, 0),
            ("Open the last report", CLICK, 0),
            ("Pay the invoice of March", CLICK, 1),
        ] {
            for questions in questions(asked, lines, &[], |_| {}).await {
                assert_eq!(questions.len(), asks, "{asked}: {questions:?}");
            }
        }
    }

    /// Mail throws a letter away with it and asks nothing.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_nobody_said_to_delete_asks_before_the_delete_key() {
        let app = |world: &World| {
            let letter = named("AXRow", "Ana, Lunch on Friday");
            world.app.there.replace(Some(letter.clone()));
            world.app.focused.replace(Some(letter));
        };
        let lines = "click 10 10\npress delete\n";
        let asks = ["Delete “Ana, Lunch on Friday”?"];
        for (asked, expected) in [
            ("Delete the email from Ana", &[][..]),
            ("Borra el correo de Ana", &[]),
            ("Answer the email from Ana", &asks),
            ("Go back to the list", &asks),
            ("Contesta al correo de Ana", &["¿Borro «Ana, Lunch on Friday»?"]),
        ] {
            for questions in questions(asked, lines, &["ax.at", "ax.focus"], app).await {
                assert_eq!(questions, expected, "{asked}");
            }
        }
    }

    /// The way everybody fills in a form: the name, Tab, the password.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_password_asks_after_a_tab_as_after_a_click() {
        for lines in [
            "click 10 10\ntype \"hunter2\"\n",
            "click 10 10\npress tab\ntype \"hunter2\"\n",
        ] {
            let app = |world: &World| {
                let password = named("AXSecureTextField", "Password");
                let clicked = if lines.contains("tab") {
                    named("AXTextField", "Name")
                } else {
                    password.clone()
                };
                world.app.there.replace(Some(clicked));
                world.app.focused.replace(Some(password));
            };
            for questions in questions("fill in what Bob uses", lines, &["ax.at", "ax.focus"], app).await {
                assert_eq!(questions, ["Type your password?"], "{lines}");
            }
        }
    }

    /// It waits in Claude Code, which compacts its conversation: the app presses
    /// no key for it.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_no_key_can_hurry_is_never_said_to_be_sent() {
        for words in ["y envía", "envíalo", "send it"] {
            let replies = ["press ctrl+x\npress ctrl+s\nDONE Enviado.", "DONE Está en la cola."];
            let (world, model) = world("drive", replies);
            world.app.fails.borrow_mut().push_back("compacting");
            let done = ask(&world, typed(words)).await;
            assert_eq!(world.app.lines(), ["press control+x"], "{words}");
            assert_eq!(world.app.heard("say"), [json!({"text": "Está en la cola."})], "{words}");
            assert_eq!(done["notes"], json!(["Está en la cola."]), "{words}");
            let told = model.prompt(1);
            assert!(told.contains(why_unread(Unread::Compacting)), "{told}");
        }
    }

    /// The key went out, and Claude Code answers something else first.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_waits_in_a_queue_is_never_said_to_be_sent() {
        let replies = ["type \"go on\"\npress return\nDONE Sent.", "DONE It is in the queue."];
        let (world, model) = world("drive", replies);
        world.app.unread.set(Some(Unread::Queued));
        ask(&world, typed("tell Claude to go on")).await;
        assert_eq!(world.app.values("say", "text"), ["It is in the queue."]);
        let told = model.prompt(1);
        assert!(told.contains(why_unread(Unread::Queued)), "{told}");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_question_and_a_failure_end_the_task_as_such() {
        let (world, _) = world("drive", ["Which Marta?"]);
        ask(&world, typed("text Marta")).await;
        assert_eq!(world.place.board.ending(1), Some(Ending::Asked));

        let (world, _) = self::world("drive", [ModelError::other("no network")]);
        let failed = ask(&world, typed("text Marta")).await;
        assert_eq!(failed["state"], "stopped");
        let error = &world.app.heard("error")[0];
        assert!(error["message"].as_str().unwrap().contains("no network"), "{error}");
        assert_eq!((&error["code"], &error["tried"]), (&json!("error"), &json!([])));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_did_not_work_is_told_with_what_was_tried() {
        let failed = "failed \"I cannot find it.\" \"Look in Downloads: it is not there\"";
        let (world, model) = world("drive", ["press tab", failed, "DONE"]);
        world.session.planning.memory.set("likes tea").unwrap();
        let ended = ask(&world, typed("send the contract to Ana")).await;
        assert_eq!(
            (&ended["state"], &ended["notes"]),
            (&json!("stopped"), &json!(["I cannot find it."]))
        );
        let tried = ["Look in Downloads: it is not there"];
        let error = json!({"code": "failed", "message": "I cannot find it.", "tried": tried});
        assert_eq!(world.app.heard("error"), [error]);
        assert!(world.app.heard("say").is_empty(), "once is enough");
        // The next one need not try the same. That card was no drawing of it.
        world
            .say("draw.event", json!({"kind": "dismissed", "by": "user"}))
            .await;
        ask(&world, typed("look for it again")).await;
        let told = model.prompt(2);
        let result = "result: not finished (stopped); I cannot find it. Tried: Look in Downloads: it is not there";
        assert!(told.contains(result) && !told.contains("dismissed"), "{told}");
    }

    /// What needs no model came in between, or nothing did.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn go_on_is_about_the_list_that_was_broken_off_last() {
        for (between, told) in [
            (
                None,
                "A list of theirs goes on. They had asked: \"close the shop as it says there\". 1 of 2 are",
            ),
            (Some("next tab"), "your whole reply is the one word plan"),
        ] {
            let begins = "plan \"1. Lock the door\" \"2. Count the till\"\nskip 1 \"it was so already\"\npress tab";
            let replies = [
                begins.into(),
                ModelError::other("no network").into(),
                "DONE".into(),
                "DONE".into(),
            ];
            let (world, model) = world::<Reply>("drive", replies);
            let broken_off = ask(&world, typed("close the shop as it says there")).await;
            let error = &world.app.heard("error")[0];
            let why = error["message"].as_str().unwrap();
            assert!(
                why.ends_with("no network. 0 of 2 steps done, 1 skipped. Say “go on” and I go on from there."),
                "{why}"
            );
            assert_eq!(broken_off["notes"], json!([why]));
            if let Some(words) = between {
                ask(&world, typed(words)).await;
            }
            assert_eq!(model.turns(), 2);
            ask(&world, typed("go on")).await;
            assert!(model.prompt(2).contains(told), "{}", model.prompt(2));
        }
    }

    /// They type something else while it is at the list. The model reads that the rest of it
    /// comes after that, and how.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_list_goes_on_after_what_came_in_between() {
        let thinks = Reply {
            before_first: Duration::from_secs(9999),
            ..Reply::from("DONE")
        };
        let replies = [
            "plan \"1. Lock the door\" \"2. Count the till\"\nskip 1 \"it was so already\"\npress tab".into(),
            thinks,
            "It leaves at seven.\nplan".into(),
            "press space".into(),
            "tick 2\nDONE".into(),
        ];
        let (world, model) = world::<Reply>("drive", replies);
        for words in ["close the shop as it says there", "when does the train leave?"] {
            world.session.planning.begin(typed(words)).await.unwrap();
            sleep(Duration::from_secs(3)).await;
        }
        let told = model.prompt(2);
        for part in [
            "This request stopped another one of theirs that was at work: \"close the shop as it says there\".",
            "They had asked: \"close the shop as it says there\".",
            "If this request stopped it, do what they ask for now first, and then write that word.",
        ] {
            assert!(told.contains(part), "{part}: {told}");
        }
        assert_eq!(world.app.lines(), ["press tab", "press space"]);
        assert_eq!(
            world.app.values("say", "text"),
            [
                "It leaves at seven.",
                "1 of 2 steps done, 1 skipped: 1 (it was so already)."
            ]
        );
    }

    /// Claude Code asks for something while their list waits, and has a list for that.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn another_program_neither_reads_their_list_nor_takes_its_place() {
        let fails = || Reply::from(ModelError::other("no network"));
        let replies = [
            "plan \"1. Lock the door\" \"2. Count the till\"\nskip 1 \"it was so already\"\npress tab".into(),
            fails(),
            "plan \"1. Open the log\" \"2. Read it\"\npress tab".into(),
            fails(),
            "DONE".into(),
        ];
        let (world, model) = world::<Reply>("drive", replies);
        ask(&world, typed("close the shop as it says there")).await;
        let by_a_program = Wanted {
            asked: Some(AskedFor::by_a_program("Claude Code")),
            ..Wanted::new("read the log", Origin::Model)
        };
        let told = ask(&world, by_a_program).await;
        assert!(!told.to_string().contains("go on"), "nobody keeps that one: {told}");
        assert!(!model.prompt(2).contains("the shop"), "{}", model.prompt(2));
        ask(&world, typed("go on")).await;
        let told = model.prompt(4);
        assert!(
            told.contains("2. Count the till") && !told.contains("the log\""),
            "{told}"
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn at_its_time_limit_they_hear_how_far_the_list_got() {
        for (begins, has_a_list) in [
            (
                "plan \"1. Lock the door\" \"2. Count the till\"\nskip 1 \"it was so already\"\npress tab",
                true,
            ),
            ("press tab", false),
        ] {
            let never = Reply {
                before_first: Duration::from_secs(9999),
                ..Reply::from("DONE")
            };
            let config = Config {
                max_seconds: 120.0,
                ..judged()
            };
            let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), config);
            let model = ScriptedModel::new([Reply::from(begins), never]);
            world.services.kept.replace(Some(model));
            ask(&world, typed("close the shop as it says there")).await;
            let why = world.app.values("error", "message").remove(0);
            assert!(why.starts_with("Task exceeded its time limit"), "{why}");
            let how = ". 0 of 2 steps done, 1 skipped. Say “go on” and I go on from there.";
            assert_eq!(
                (why.ends_with(how), why.contains("steps")),
                (has_a_list, has_a_list),
                "{why}"
            );
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_stop_ends_it_in_the_middle_of_a_line() {
        let (world, _) = world("drive", ["press tab\npress space\nDONE"]);
        world.app.takes.set(Duration::from_secs(3));
        let started = world.session.planning.start(typed("check the box")).unwrap();
        sleep(Duration::from_secs(1)).await;
        let nack = json!({"scope": "user-input", "cmd_ids": [], "released": []});
        world.say("computer.input.nack", nack).await;
        started.work.await.unwrap();
        assert_eq!(world.app.lines(), ["press tab"]);
        assert_eq!(
            json!(world.place.board.describe(started.task).unwrap())["state"],
            "stopped"
        );
        assert!(!world.place.floor.is_busy());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_planner_keeps_what_is_not_for_an_errand() {
        for mode in ["background", "guide"] {
            let (world, model) = world(mode, ["DONE"]);
            ask(&world, typed("tidy up")).await;
            assert_eq!(model.turns(), 0, "{mode}");
            assert_eq!(world.services.asked.borrow()[0], "claude-code:m");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_next_request_finds_a_model_that_has_started() {
        let (world, model) = world("drive", ["DONE One.", "DONE Two."]);
        let planning = &world.session.planning;
        ask(&world, typed("tidy up")).await;
        assert!(planning.next.take().is_some(), "one is ready");
        planning.get_ready().await;
        ask(&world, typed("tidy up again")).await;
        assert_eq!(model.turns(), 2);
    }

    /// The start of its program would be the longest part of it.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_request_that_interrupts_another_waits_for_no_start() {
        let thinks = Reply {
            before_first: Duration::from_secs(9999),
            ..Reply::from("DONE")
        };
        let replies = ["press tab".into(), thinks, "press space\nDONE".into()];
        let (world, _) = world::<Reply>("drive", replies);
        let start = Duration::from_secs(9);
        world.services.starts_in.set(start);
        for (words, lines) in [
            ("check the box", &["press tab"][..]),
            ("check the other box", &["press tab", "press space"]),
        ] {
            sleep(start).await;
            world.session.planning.begin(typed(words)).await.unwrap();
            sleep(Duration::from_secs(1)).await;
            assert_eq!(world.app.lines(), lines, "{words}");
        }
    }
}
