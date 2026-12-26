use std::sync::atomic::Ordering;
use std::time::Duration;

use dardo_kernel::testing::{Reply, ScriptedModel};
use dardo_kernel::{Config, SpeechError};
use dardo_protocol::brain::Unread;
use dardo_protocol::media;
use futures_util::FutureExt;
use futures_util::future::join;
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

use super::asked::{Asked, Cause};
use super::testing::{World, judged_by_words, named};
use super::*;

mod by_name;
mod calls;
mod known;
mod language;
mod paid;
mod pays;
mod record;
mod remembered;

const ACTIVE: &str = "active";
const STOPPED: &str = "stopped";

/// Of a model that never gets there.
fn endless() -> Reply {
    Reply {
        before_first: Duration::from_secs(9999),
        ..Reply::from("done\n")
    }
}

/// A session whose first task never ends by itself.
fn busy(asked: Value) -> World {
    World::new(asked, ScriptedModel::new([endless(), "done\n".into(), "done\n".into()]))
}

fn state(consent: Option<bool>) -> Value {
    json!({"held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": consent})
}

/// A second of it, as the microphone sends it.
fn voice() -> Vec<u8> {
    let wave = |i: u32| ((f64::from(i) * 0.05).sin() * 6000.0) as i16;
    let sound: Vec<u8> = (0..24_000).flat_map(|i| wave(i).to_le_bytes()).collect();
    media::encode(MediaKind::AudioIn, 1.0, 1, &sound)
}

impl World {
    fn states(&self) -> Vec<String> {
        self.app.values("task.updated", "state")
    }

    fn task(&self) -> u64 {
        self.app.heard("task.updated").last().unwrap()["task_id"]
            .as_u64()
            .unwrap()
    }

    /// These lines are done, whoever wrote them.
    async fn acts(&self, lines: &[&str]) -> Vec<String> {
        let turn = self.place.floor.take().unwrap();
        let lines = lines.iter().map(ToString::to_string).collect();
        let ended = self.place.act(turn.into(), Asked::once(Cause::default()), lines).await;
        ended.unwrap().iter().map(ToString::to_string).collect()
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_user_types_a_task_and_repeats_one() {
    let (world, _) = World::planning(json!({}), ["done\n", "done\n"]);
    world.say("input.text.append", json!({"text": "tidy up"})).await;
    sleep(Duration::from_secs(1)).await;
    world
        .say("input.text.append", json!({"text": "tidy up", "replay": true}))
        .await;
    sleep(Duration::from_secs(1)).await;
    let origins = world.app.values("task.updated", "origin");
    assert_eq!(origins, ["user", "user", "model", "model"]);
}

/// Or said with the talk keys. A list of messages waits all the while.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_that_comes_after_another_request_is_none_to_the_messages() {
    let (world, _) = World::planning(json!({}), ["done\n"]);
    let asks = world.place.client.agrees("Shall I send them?".into(), "Still?".into());
    let types = async |words: &str| {
        world.say("input.text.append", json!({"text": words})).await;
        sleep(Duration::from_secs(1)).await;
    };
    let (reply, ()) = join(asks, async {
        types("tidy up").await;
        types("yes").await;
        assert_eq!(
            world.app.values("confirm.request", "summary"),
            ["Shall I send them?", "Still?"]
        );
        types("yes").await;
    })
    .await;
    assert_eq!(reply, dardo_gate::Reply::Yes);
    assert_eq!(world.states(), [ACTIVE, "done"], "neither yes was a request");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_stop_ends_what_works_and_the_next_thing_waits_for_it() {
    let world = busy(json!({}));
    world.say("input.text.append", json!({"text": "wait"})).await;
    let nack = |scope: &str| json!({"scope": scope, "cmd_ids": [], "released": []});
    world
        .session
        .read(&json!({"type": "computer.input.nack", "ts": 1.0, "data": nack("user-input")}).to_string());
    world.say("input.text.append", json!({"text": "next"})).await;
    // What the screen showed before the stop no longer counts.
    world.app.show_screen();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.states(), [ACTIVE, STOPPED, ACTIVE, "done"]);
    assert_eq!(world.app.labels()[..3], ["Thinking", "Paused", "Thinking"]);
    assert!(world.app.heard("error").is_empty());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn live_goes_on_after_a_stop() {
    let world = World::with(
        json!({}),
        ScriptedModel::new([""; 0]),
        Config {
            live_provider: "claude-code:m".into(),
            ..Config::default()
        },
    );
    world.say("live.start", json!({})).await;
    for (scope, stops) in [("user-input", 1), ("escape", 2)] {
        let nack = json!({"scope": scope, "cmd_ids": [], "released": []});
        world.say("computer.input.nack", nack).await;
        assert_eq!(world.services.call.stops.get(), stops);
    }
    assert!(
        world.app.labels().iter().all(|label| label != "Paused"),
        "nothing was at work"
    );
    let states = || world.app.heard("live.state").len();
    assert_eq!(states(), 1);
    world.say("live.stop", json!({})).await;
    assert_eq!((states(), world.services.call.ended.get()), (2, 1));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_microphone_is_lives_while_it_is_on() {
    let world = World::with(
        json!({}),
        ScriptedModel::new([""; 0]),
        Config {
            live_provider: "claude-code:m".into(),
            ..Config::default()
        },
    );
    let sound = |samples: usize| media::encode(MediaKind::AudioIn, 1.0, 1, &vec![0; 2 * samples]);
    world.session.take(&sound(100));
    world.say("live.start", json!({})).await;
    world.session.take(&sound(200));
    world.say("live.stop", json!({})).await;
    assert_eq!(*world.services.call.heard.borrow(), [200]);
    let nothing_is_left = async |times: usize| {
        world.say("input.audio.end", json!({})).await;
        assert_eq!(world.app.values("error", "code"), vec!["audio_empty"; times]);
    };
    nothing_is_left(1).await;
    // They only tapped the keys.
    world.session.take(&sound(300));
    world.say("live.stop", json!({})).await;
    nothing_is_left(2).await;
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_user_says_is_a_task_a_stop_or_nothing() {
    let world = busy(json!({}));
    let spoken = |text: &str| json!({"text": text, "spoken": true});
    world.say("input.text.append", spoken("[BLANK_AUDIO]")).await;
    assert_eq!(world.app.values("error", "message"), ["No speech heard"]);
    world.say("input.text.append", spoken("tidy up my notes")).await;
    assert_eq!(world.app.heard("task.updated")[0]["origin"], "user");
    world.say("input.text.append", spoken("Stop.")).await;
    assert_eq!(world.states(), [ACTIVE, STOPPED]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_answer_to_nothing_is_no_task_and_no_error_while_something_works() {
    for spoken in [false, true] {
        let world = busy(json!({}));
        for text in ["tidy up my notes", "Sí.", "No.", "No cierres nada.", "Gracias."] {
            let said = json!({"text": text, "spoken": spoken});
            world.say("input.text.append", said).await;
        }
        assert_eq!(world.states(), [ACTIVE]);
        assert!(world.app.heard("error").is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_text_that_is_dictated_and_cannot_be_typed_is_not_lost() {
    for (asked, shown, told) in [
        (
            json!({"capabilities": ["draw"]}),
            &["answer \"llego tarde\""][..],
            "Te he oído, pero no he podido empezar.",
        ),
        (json!({}), &[], "Te he oído, pero no he podido empezar. «llego tarde»"),
    ] {
        let config = Config {
            decider: "acme".into(),
            ..Config::default()
        };
        let world = World::with(asked, ScriptedModel::new([""; 0]), config);
        let spoken = json!({"text": "Escribe llego tarde.", "spoken": true});
        world.say("input.text.append", spoken).await;
        sleep(Duration::from_millis(50)).await;
        assert_eq!(world.app.lines(), shown);
        assert_eq!(world.app.values("error", "message"), [told]);
        assert_eq!(world.states(), [""; 0]);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_question_hears_a_yes_that_is_said_with_the_keys_held() {
    let lines = ScriptedModel::new(["click 10 10\ndone \"paid\"\n"]);
    let world = World::with(json!({"mode": "background"}), lines, judged_by_words());
    world.say("input.text.append", json!({"text": "pay the invoice"})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.heard("confirm.request").len(), 1);
    let spoken = |text: &str| json!({"text": text, "spoken": true});
    world.say("input.text.append", spoken("Sí, págala.")).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.lines(), ["click 10 10", "done \"paid\""]);
    assert_eq!(world.states(), [ACTIVE, "done"]);
}

/// It asks whether to do the one, and they want the other. The model hears it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_word_for_something_else_lets_nothing_go() {
    for (button, words) in [("Send", "Bórralo."), ("Delete", "Envíala.")] {
        let model = ScriptedModel::new(["click 10 10\n", "done \"ok\"\n"]);
        let terms = json!({"mode": "background", "capabilities": ["ax.at"]});
        let world = World::with(terms, model.clone(), judged_by_words());
        world.app.there.replace(Some(named("AXButton", button)));
        world.types("ordena el correo", false).await;
        assert!(world.waits().is_some(), "{button}");
        world.types(words, false).await;
        assert_eq!(world.waits(), None, "{button}");
        assert_eq!(world.app.lines(), ["done \"ok\""], "{button}");
        let told = model.prompt(1);
        assert!(told.contains(words), "{told}");
        assert_eq!(world.states(), [ACTIVE, "done"], "{button}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_no_that_is_said_with_the_keys_held_is_heard_at_once() {
    let lines = ScriptedModel::new(["press cmd+q\n"]);
    let world = World::with(json!({"mode": "background"}), lines, judged_by_words());
    world
        .services
        .speech
        .texts
        .borrow_mut()
        .push_back(Ok("No, espera.".into()));
    world.say("input.text.append", json!({"text": "tidy up"})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.heard("confirm.request").len(), 1);
    world.session.take(&voice());
    world.say("input.audio.end", json!({})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.states(), ["active", "stopped"]);
    assert_eq!(
        world.app.values("error", "code"),
        ["stopped"],
        "and not that it is busy"
    );
    assert!(world.app.lines().is_empty());
}

/// The card said that a step had not worked.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_ends_a_job_with_a_no_reads_that_they_said_it() {
    for (words, answer, told) in [
        ("tidy up", Some("no"), "You said no."),
        ("ordena el correo", Some("no"), "Dijiste que no."),
        ("tidy up", None, "You were asked, and did not answer."),
    ] {
        let lines = ScriptedModel::new(["press cmd+q\n"]);
        let world = World::with(json!({"mode": "background"}), lines, judged_by_words());
        world.types(words, false).await;
        assert!(world.waits().is_some(), "{words}");
        match answer {
            Some(no) => world.types(no, false).await,
            // It waits for two minutes.
            None => sleep(Duration::from_secs(150)).await,
        }
        assert_eq!(world.states(), [ACTIVE, STOPPED], "{words}");
        assert_eq!(world.app.values("error", "message"), [told]);
        assert!(world.app.lines().is_empty());
    }
    let (world, _) = announcing("background", ["press cmd+q\n"]);
    world.types("tidy up", false).await;
    world.types("no", false).await;
    assert_eq!(world.app.values("error", "message"), ["You stopped it."]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_with_the_keys_held_is_for_what_was_asked_when_they_began() {
    let lines = ScriptedModel::new(["press cmd+delete\npress cmd+q\ndone \"tidy\"\n"]);
    let world = World::with(json!({"mode": "background"}), lines, judged_by_words());
    let said = [Ok("yes".into()), Ok("yes".into())];
    world.services.speech.texts.borrow_mut().extend(said);
    world
        .say("input.text.append", json!({"text": "pay both invoices"}))
        .await;
    sleep(Duration::from_secs(1)).await;
    world.session.take(&voice());
    // They click on it, too, and the next line asks.
    let first = &world.app.values("confirm.request", "confirm_id")[0];
    world
        .say("confirm.reply", json!({"confirm_id": first, "approved": true}))
        .await;
    sleep(Duration::from_secs(1)).await;
    for (asked, lines) in [(2, 1), (2, 3)] {
        assert_eq!(world.app.heard("confirm.request").len(), asked);
        world.say("input.audio.end", json!({})).await;
        sleep(Duration::from_secs(1)).await;
        assert_eq!(world.app.lines().len(), lines);
        world.session.take(&voice());
    }
    assert!(world.app.heard("error").is_empty());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn their_ears_know_that_a_line_waited_when_they_held_the_keys() {
    let lines = ScriptedModel::new(["press cmd+q\n"]);
    let world = World::with(json!({"mode": "background"}), lines, judged_by_words());
    let hears = || {
        world.session.take(&voice());
        world.place.config.asked.load(Ordering::Relaxed)
    };
    assert!(!hears());
    world.say("input.text.append", json!({"text": "tidy up"})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.heard("confirm.request").len(), 1);
    assert!(!hears(), "they began before it was there");
    world.say("input.audio.end", json!({})).await;
    assert!(hears());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_spoken_click_lands_where_the_user_pointed() {
    let world = World::new(json!({}), ScriptedModel::new([""; 0]));
    let shown = |seq: u32| json!({"seq": seq, "region": [0, 0, 128, 96]});
    world.say("media.frame.meta", shown(1)).await;
    let heard = [Ok("Click.".into()), Err(SpeechError::Network)];
    world.services.speech.texts.borrow_mut().extend(heard);
    for pointer in [json!({"x": 30, "y": 40}), json!({"x": 50, "y": 60})] {
        world.session.take(&voice());
        world.say("input.audio.end", json!({ "pointer": pointer })).await;
        sleep(Duration::from_secs(1)).await;
    }
    assert_eq!(world.app.lines(), ["click 30 40"]);
    assert_eq!(world.app.heard("error")[0]["speech_fallback"], true);
    // The app recognizes by itself what the brain could not.
    world.say("media.frame.meta", shown(2)).await;
    world
        .say("input.text.append", json!({"text": "click", "spoken": true}))
        .await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.lines()[1..], ["click 50 60"]);
    // What they type comes from nowhere on the screen.
    world.say("media.frame.meta", shown(3)).await;
    world.say("input.text.append", json!({"text": "click"})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.lines().len(), 2);
    assert_eq!(world.app.values("error", "code"), ["audio", "instant"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_starts_a_brain_can_record_what_it_hears() {
    let config = Config::default();
    let mut phrases = config.phrases.follow();
    let world = World::with(json!({}), ScriptedModel::new([""; 0]), config);
    world.services.speech.texts.borrow_mut().push_back(Ok("tierra".into()));
    world.session.take(&voice());
    world.say("input.audio.end", json!({})).await;
    sleep(Duration::from_secs(1)).await;
    let phrase = phrases.try_recv().unwrap();
    assert_eq!((phrase.words.unwrap().as_str(), phrase.sound.len()), ("tierra", 24_000));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_mouse_is_the_users_again_as_soon_as_they_take_it_back() {
    let world = busy(json!({"mode": "drive"}));
    world.say("client.state", state(None)).await;
    world.say("input.text.append", json!({"text": "wait"})).await;
    world.say("client.state", state(Some(true))).await;
    assert_eq!((world.place.terms.mode(), world.states().len()), (Mode::Drive, 1));
    world.say("client.state", state(Some(false))).await;
    assert_eq!(world.place.terms.mode(), Mode::DryRun);
    assert_eq!(world.states(), [ACTIVE, STOPPED]);
    let refused = world.place.terms.check(Mode::Drive).unwrap_err().to_string();
    assert_eq!(refused, "drive requires explicit app consent");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_works_where_the_user_wants_it_and_what_is_under_way_goes_on() {
    let world = busy(json!({"mode": "drive", "modes": ["dry-run", "background", "drive"]}));
    world.say("client.state", state(Some(true))).await;
    world.say("input.text.append", json!({"text": "wait"})).await;
    world.say("session.update", json!({"mode": "background"})).await;
    assert_eq!(world.place.terms.mode(), Mode::Background);
    world
        .say("session.update", json!({"mode": "drive", "ultra_fast": true}))
        .await;
    assert!(world.place.terms.mode() == Mode::Drive && world.place.terms.is_ultra_fast());
    assert_eq!(world.states(), [ACTIVE]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_user_manages_the_list() {
    let world = busy(json!({}));
    world.say("input.text.append", json!({"text": "wait"})).await;
    let task = json!({"task_id": world.task()});
    world.say("task.dismiss", task.clone()).await;
    assert_eq!(world.states(), [ACTIVE, STOPPED]);
    assert!(!world.place.floor.is_busy(), "closing a task that runs ends it");
    world
        .say("task.finish", json!({"task_id": world.task().to_string()}))
        .await;
    assert_eq!(world.states().last().unwrap(), "done");
    world.say("task.activate", task.clone()).await;
    world.app.show_screen();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.states()[3..], [ACTIVE, "done"]);
    world.say("task.activate", json!({"task_id": 99})).await;
    assert_eq!(world.app.values("error", "message"), ["unknown task"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn running_a_task_again_ends_the_one_that_runs() {
    let endless = Reply {
        before_first: Duration::from_secs(9999),
        ..Reply::from("done\n")
    };
    let world = World::new(
        json!({}),
        ScriptedModel::new(["done\n".into(), endless, "done\n".into()]),
    );
    world.say("input.text.append", json!({"text": "first"})).await;
    sleep(Duration::from_secs(1)).await;
    let first = world.task();
    world.say("input.text.append", json!({"text": "second"})).await;
    world.say("task.activate", json!({"task_id": first})).await;
    world.app.show_screen();
    sleep(Duration::from_secs(1)).await;
    let updates = world.app.heard("task.updated");
    let seen: Vec<_> = updates
        .iter()
        .map(|t| (t["title"].as_str().unwrap(), t["state"].as_str().unwrap()))
        .collect();
    assert_eq!(
        seen[2..],
        [
            ("second", ACTIVE),
            ("second", STOPPED),
            ("first", ACTIVE),
            ("first", "done")
        ]
    );
}

/// Every app can paste a PNG.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_a_line_copies_reaches_the_app_as_a_png() {
    let (world, _) = World::planning(json!({"mode": "drive"}), []);
    world.acts(&["copy 20 30 64 48"]).await;
    let image = &world.app.heard("computer.commands")[0]["cmds"][0]["image"];
    assert_eq!((&image["width"], &image["height"]), (&json!(64), &json!(48)));
    assert!(image["png"].as_str().unwrap().starts_with("iVBORw0KGgo"), "{image}");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_leaves() {
    let world = busy(json!({}));
    world.say("live.start", json!({})).await;
    world.say("input.text.append", json!({"text": "wait"})).await;
    world.session.close().await;
    assert!(!world.place.floor.is_busy());
    assert_eq!(world.services.call.ended.get(), 1);
}

/// The modes of an app that counts down, and what a model writes there: the
/// planner, and one that is kept running.
fn announcing<R: Into<Reply>>(mode: &str, replies: impl IntoIterator<Item = R>) -> (World, Rc<ScriptedModel>) {
    let terms = json!({"mode": mode, "confirmations": false, "capabilities": ["countdown", "cancel"]});
    let model = ScriptedModel::new(replies);
    let world = World::with(terms, model.clone(), judged_by_words());
    if mode == "drive" {
        world.services.kept.replace(Some(model.clone()));
    }
    (world, model)
}

impl World {
    async fn types(&self, text: &str, spoken: bool) {
        self.say("input.text.append", json!({"text": text, "spoken": spoken}))
            .await;
        sleep(Duration::from_secs(1)).await;
    }

    /// The line that waits for the user, and whether the app counts down.
    fn waits(&self) -> Option<(String, bool)> {
        self.place.client.question()?;
        let asked = self.app.heard("confirm.request").pop()?;
        Some((asked["summary"].as_str()?.into(), asked["by_itself"] == true))
    }
}

/// Typed or said with the keys held, it does not wait. Its model goes on with the
/// other one afterwards.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_ask_for_now_stops_what_is_at_work() {
    for spoken in [false, true] {
        let model = ScriptedModel::new([endless(), "done\n".into()]);
        let world = World::new(json!({}), model.clone());
        world.types("read all my mail", spoken).await;
        world.types("turn the wifi off", spoken).await;
        assert_eq!(world.states(), [ACTIVE, STOPPED, ACTIVE, "done"]);
        assert!(world.app.heard("error").is_empty());
        let stopped = &world.app.heard("task.updated")[1];
        assert_eq!(stopped["notes"], json!(["the user asked for something else"]));
        let told = model.prompt(1);
        assert!(told.contains("that was at work: \"read all my mail\"."), "{told}");
    }
}

/// Whatever it noted since.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_stopped_for_something_else_hears_that_when_it_goes_on() {
    let model = ScriptedModel::new([endless(), "done\n".into(), "done\n".into()]);
    let world = World::new(json!({}), model.clone());
    world.types("read all my mail", false).await;
    let task = world.task();
    world.types("turn the wifi off", false).await;
    world.place.board.note(task, "half of it is read");
    world.say("task.activate", json!({"task_id": task})).await;
    sleep(Duration::from_secs(1)).await;
    let told = model.prompt(2);
    assert!(told.contains("This was stopped in the middle"), "{told}");
}

/// The text is sent, and only what the program there made of it is not known yet.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_done_when_they_asked_for_the_next_is_not_done_again() {
    let terms = json!({"mode": "drive", "capabilities": ["ax.focus"]});
    let world = World::with(terms, ScriptedModel::new(["done\n"]), judged_by_words());
    world.app.focused.replace(Some(named("AXTextArea", "Message")));
    world.app.unread.set(Some(Unread::Sending));
    for words in ["Escribe llego tarde y envíalo.", "next tab"] {
        world.say("input.text.append", json!({"text": words})).await;
        sleep(Duration::from_millis(100)).await;
    }
    sleep(Duration::from_secs(9)).await;
    assert_eq!(world.app.lines()[1..], ["press return", "press control+tab"]);
    assert_eq!(world.states(), [ACTIVE, "done", ACTIVE, "done"]);
}

/// No model takes it up there, so it begins again. Part of it may be done, so what
/// they had asked for is no longer done without a word.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_an_order_stopped_goes_on_after_it() {
    let lines = "press cmd+return\nDONE";
    let (world, model) = announcing("drive", [endless(), lines.into()]);
    world.types("send Ana the report", false).await;
    world.types("next tab", false).await;
    assert_eq!(world.app.lines(), ["press control+tab"]);
    assert_eq!(world.states(), [ACTIVE, STOPPED, ACTIVE, "done", ACTIVE]);
    assert!(world.waits().is_some_and(|(_, by_itself)| by_itself));
    let told = model.prompt(1);
    assert!(told.contains("This was stopped in the middle"), "{told}");
    // Both end with a stop, also when whoever said it is gone before the app has let
    // go of the line.
    for stays in [true, false] {
        let (world, _) = announcing("drive", [endless(), lines.into()]);
        world.types("send Ana the report", false).await;
        world.app.takes.set(Duration::from_secs(9));
        world.types("next tab", false).await;
        if stays {
            world.types("stop", false).await;
        } else {
            assert!(world.place.halt("the user said stop").now_or_never().is_none());
        }
        sleep(Duration::from_secs(9)).await;
        assert_eq!(world.states(), [ACTIVE, STOPPED, ACTIVE, STOPPED], "{stays}");
    }
}

/// A yes lets it go, a no ends it, and the model hears everything else. If it writes the
/// line again then, they have the time to stop that one as well.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_while_it_counts_down_stops_it_and_is_heard() {
    for (mode, done) in [("background", "done"), ("drive", "DONE")] {
        for (text, spoken) in [
            ("espera, guarda antes", true),
            ("how much is it?", true),
            ("no, a Ana", false),
            ("mejor mañana", false),
        ] {
            let replies = [
                format!("press cmd+q\npress tab\n{done} \"tidy\"\n"),
                format!("press cmd+s\npress cmd+q\n{done} \"saved\"\n"),
            ];
            let (world, model) = announcing(mode, replies.iter().map(String::as_str));
            world.types("tidy up", false).await;
            assert_eq!(world.waits(), Some(("Quit this app".into(), true)));
            world.types(text, spoken).await;
            // The screen has to come to rest.
            sleep(Duration::from_secs(2)).await;
            assert!(model.prompt(1).contains(text), "{}", model.prompt(1));
            assert_eq!(world.app.lines(), ["press cmd+s"], "{text}");
            // In the language that they speak by now.
            let goes_by_itself = world.waits().map(|(_, by_itself)| by_itself);
            assert_eq!(goes_by_itself, Some(true), "{text}");
            world.types("vale", spoken).await;
            assert_eq!(world.app.lines()[1], "press cmd+q");
            assert_eq!(world.app.values("error", "message"), [""; 0]);
        }
        for (text, spoken) in [("cancela", true), ("cancela", false), ("no", false), ("stop", false)] {
            let replies = [
                format!("press cmd+q\npress tab\n{done}"),
                format!("{done} \"all right\""),
            ];
            let (world, _) = announcing(mode, replies.iter().map(String::as_str));
            world.types("tidy up", false).await;
            world.types(text, spoken).await;
            assert_eq!((world.waits(), world.app.lines()), (None, vec![]), "{text}");
            assert!(!world.place.floor.is_busy(), "{text}");
        }
    }
}

/// It takes the card away, and no key goes to what is behind it. Where nothing waits it is the key.
#[tokio::test(flavor = "local", start_paused = true)]
async fn escape_is_a_no_to_a_line_and_a_key_where_none_waits() {
    for spoken in [false, true] {
        let model = ScriptedModel::new(["press cmd+q\n", "done \"all right\"\n"]);
        let world = World::with(json!({"mode": "background"}), model, judged_by_words());
        world.types("tidy up", false).await;
        assert!(world.waits().is_some_and(|(_, by_itself)| !by_itself));
        world.types("escape", spoken).await;
        assert_eq!((world.waits(), world.app.lines()), (None, vec![]), "{spoken}");
        world.types("escape", spoken).await;
        assert_eq!(world.app.lines(), ["press escape"], "{spoken}");
    }
}

fn cancelling(mode: &str) -> Value {
    json!({"mode": mode, "capabilities": ["cancel"]})
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_says_cancel_may_mean_what_an_app_asks() {
    for mode in ["dry-run", "background", "drive"] {
        for (words, spoken, lines) in [
            ("Cancela.", true, &["cancel any"][..]),
            ("cancel that", false, &["cancel any"]),
            ("Para.", true, &[]),
            ("stop", false, &[]),
        ] {
            for error in [None, Some("nothing_to_cancel")] {
                let (world, model) = World::planning(cancelling(mode), [""; 0]);
                world.app.fails.borrow_mut().extend(error);
                world.types(words, spoken).await;
                assert_eq!(world.app.lines(), lines, "{mode}: {words}");
                for told in ["error", "say", "task.updated"] {
                    assert!(world.app.heard(told).is_empty(), "{told}: {words}");
                }
                assert!(!world.place.floor.is_busy() && model.turns() == 0);
            }
        }
    }
}

/// Then only what loses nothing goes with it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_cancel_may_be_for_the_work_alone() {
    for spoken in [true, false] {
        let world = busy(cancelling("drive"));
        world.types("tidy up", false).await;
        world.app.fails.borrow_mut().push_back("nothing_to_cancel");
        world.types("cancela", spoken).await;
        assert_eq!(world.app.lines(), ["cancel"]);
        assert_eq!(world.app.labels().last().unwrap(), "Paused", "they see that it stopped");
        world.types("cancela", spoken).await;
        assert_eq!(world.app.lines()[1..], ["cancel any"]);
    }
    // They had begun to say it when that was still at work.
    let slow = Reply {
        before_first: Duration::from_millis(1500),
        ..Reply::from("done\n")
    };
    let world = World::new(cancelling("drive"), ScriptedModel::new([slow]));
    world
        .services
        .speech
        .texts
        .borrow_mut()
        .push_back(Ok("Cancela.".into()));
    world.types("tidy up", false).await;
    world.session.take(&voice());
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.states(), [ACTIVE, "done"]);
    world.session.take(&voice());
    world.say("input.audio.end", json!({})).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.app.lines().last().unwrap(), "cancel");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_typed_cancel_may_be_for_live_alone() {
    let world = World::with(
        cancelling("drive"),
        ScriptedModel::new([""; 0]),
        live::testing::config(),
    );
    world.say("live.start", json!({})).await;
    for (is_at_work, line) in [(true, "cancel"), (false, "cancel any")] {
        world.services.call.at_work.set(is_at_work);
        world.types("cancel", false).await;
        assert_eq!(world.app.lines().last().unwrap(), line);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_model_looks_at_what_stays_after_a_cancel() {
    for (mode, done) in [("background", "done"), ("drive", "DONE")] {
        let (world, model) = announcing(mode, [format!("press escape\n{done} \"it is gone\"\n").as_str()]);
        world.app.fails.borrow_mut().push_back("not_closed");
        world.types("Cancela.", true).await;
        sleep(Duration::from_secs(2)).await;
        assert_eq!(world.app.lines()[..2], ["cancel any", "press escape"], "{mode}");
        let told = model.prompt(0);
        let tried = "This was tried before you, and it did not work: cancel what an app asks in front of them (error: \
                     not_closed";
        assert!(told.contains("Cancela.") && told.contains(tried), "{told}");
        assert_eq!(world.states(), [ACTIVE, "done"]);
        assert!(world.app.heard("error").is_empty());
    }
    let nobody = Config {
        provider: "openai:x".into(),
        ..judged_by_words()
    };
    let world = World::with(cancelling("drive"), ScriptedModel::new([""; 0]), nobody);
    world.app.fails.borrow_mut().push_back("not_closed");
    world.types("cancel", false).await;
    assert_eq!(world.app.heard("error").len(), 1, "they hear that no model can look");
}

/// An app may take its time to put it away.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_waits_until_it_is_cancelled() {
    let (world, _) = World::planning(cancelling("background"), ["press tab\n", "done\n"]);
    world.app.takes.set(Duration::from_secs(3));
    world.types("cancela", false).await;
    assert!(world.place.floor.is_busy());
    let stop = json!({"scope": "escape", "cmd_ids": [], "released": []});
    world.say("computer.input.nack", stop).await;
    assert!(!world.place.floor.is_busy());
    world.types("cancela", false).await;
    world.types("tidy up", false).await;
    assert!(world.place.board.current().is_some());
    sleep(Duration::from_secs(20)).await;
    assert_eq!(world.app.lines()[..3], ["cancel any", "cancel any", "press tab"]);
    assert_eq!(world.app.values("error", "message"), [""; 0]);
}

/// They held the keys before the line was there: a yes is for something else,
/// and all the rest stops it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_began_to_say_before_it_counts_down_is_no_yes_to_it() {
    for (says, stops) in [("Sí.", false), ("No.", true), ("Espera, guarda antes.", true)] {
        let slow = Reply {
            before_first: Duration::from_secs(2),
            ..Reply::from("press cmd+q\ndone \"tidy\"\n")
        };
        let (world, _) = announcing("background", [slow, "say \"All right.\"\ndone \"\"\n".into()]);
        world.services.speech.texts.borrow_mut().push_back(Ok(says.into()));
        world.types("tidy up", false).await;
        world.session.take(&voice());
        sleep(Duration::from_secs(2)).await;
        assert!(world.waits().is_some_and(|(_, goes)| goes), "it is announced");
        world.session.take(&voice());
        world.say("input.audio.end", json!({})).await;
        sleep(Duration::from_secs(1)).await;
        assert_eq!(world.waits().is_none(), stops, "{says}");
        assert!(!world.app.lines().contains(&"press cmd+q".into()), "{says}");
    }
}

/// It counts down again then, and only the brain knows when that is.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_hears_when_it_is_known_what_they_said_with_the_keys() {
    let world = busy(json!({}));
    let told = || {
        let heard = world.app.heard("live.activity");
        let ends = |it: &&Value| it["who"] == "user" && it["active"] == false;
        heard.iter().filter(ends).count()
    };
    let speech = &world.services.speech;
    let says = async |words: Result<String, SpeechError>| {
        speech.texts.borrow_mut().push_back(words);
        world.session.take(&voice());
        world.say("input.audio.end", json!({})).await;
        sleep(Duration::from_secs(1)).await;
    };
    says(Ok("open Notes".into())).await;
    assert_eq!(told(), 1);
    says(Ok(String::new())).await;
    assert_eq!(told(), 2, "only a noise");
    // Too short for the microphone.
    world.say("input.audio.end", json!({})).await;
    assert_eq!(told(), 3);
    // The app can try by itself.
    says(Err(SpeechError::Network)).await;
    assert_eq!(told(), 3);
    world.types("open Notes", true).await;
    assert_eq!(told(), 4);
    // It is written down still, and nobody waits for it any more.
    speech.delay.set(Duration::from_secs(2));
    says(Ok("open Notes".into())).await;
    assert_eq!(told(), 4);
    let nack = json!({"scope": "escape", "cmd_ids": [], "released": []});
    world.say("computer.input.nack", nack).await;
    assert_eq!(told(), 5);
}

/// The one who is at work hears what they do not want any more, also when they
/// say it to nobody.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_refuse_while_a_task_is_at_work_waits_for_a_yes() {
    for (says, spoken, goes) in [
        ("pero no cierres nada", true, false),
        ("no cierres nada", false, false),
        ("muchas gracias", true, true),
        (" ", false, true),
    ] {
        let slow = Reply {
            before_first: Duration::from_secs(2),
            ..Reply::from("press cmd+w\ndone \"tidy\"\n")
        };
        let (world, _) = announcing("background", [slow]);
        world.types("ordena esto", false).await;
        world.types(says, spoken).await;
        sleep(Duration::from_secs(1)).await;
        assert_eq!(world.waits().unwrap().1, goes, "{says}");
    }
}

/// It had moved by the end of the count, so the model writes it once more. Only
/// just that, and only at once.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_let_go_is_not_announced_again_when_its_place_had_changed() {
    let send = "click 10 10\n";
    for (fails, says, again, announced) in [
        (None, None, send, 1),
        // The app found another one there.
        (Some("stale_target"), None, send, 1),
        (None, Some("mira esto"), send, 2),
        (None, None, "click 12 10\n", 2),
        (None, None, "press cmd+w\n", 2),
        (None, None, "press tab\nclick 10 10\n", 2),
    ] {
        let terms = json!({"mode": "background", "confirmations": false, "capabilities": ["countdown", "ax.at"]});
        let again = Reply {
            before_first: Duration::from_secs(2),
            ..Reply::from(again)
        };
        let world = World::with(terms, ScriptedModel::new([send.into(), again]), judged_by_words());
        world.app.there.replace(Some(named("AXButton", "Send")));
        world.types("ordena esto", false).await;
        world.app.fails.borrow_mut().extend(fails);
        sleep(Duration::from_secs(2)).await;
        if fails.is_none() {
            let mut moved = named("AXButton", "Send");
            moved["x"] = json!(4);
            world.app.there.replace(Some(moved));
            world.app.show_screen();
        }
        let id = &world.app.values("confirm.request", "confirm_id")[0];
        let lets_go = json!({"confirm_id": id, "approved": true});
        world.say("confirm.reply", lets_go).await;
        sleep(Duration::from_secs(1)).await;
        if let Some(says) = says {
            world.session.planning.overhears(says);
        }
        sleep(Duration::from_secs(2)).await;
        let told = world.app.values("confirm.request", "summary");
        assert_eq!(told.len(), announced, "{told:?}: {:?}", world.app.lines());
    }
}

/// A session with a button in front, and what the model writes.
fn at_the_till(terms: Value, button: &str, lines: &[&str]) -> World {
    let mut all = json!({"mode": "background", "capabilities": ["countdown", "cancel", "ax.at"]});
    all.as_object_mut().unwrap().extend(terms.as_object().unwrap().clone());
    let model = ScriptedModel::new(lines.iter().copied());
    let world = World::with(all, model, judged_by_words());
    world.app.there.replace(Some(named("AXButton", button)));
    world
}

/// "Vale" can be for somebody else in the room. They hear once what to say, and it goes
/// on waiting.
#[tokio::test(flavor = "local", start_paused = true)]
async fn vale_pays_nothing() {
    for (terms, spoken) in [
        (json!({}), true),
        (json!({}), false),
        (json!({"confirmations": false, "ultra_fast": true}), true),
    ] {
        let world = at_the_till(terms, "Pagar 41,20 €", &["click 10 10\ndone \"pagado\"\n"]);
        let asked = || world.app.values("confirm.request", "summary");
        let first = "¿Pago 41,20 €? Di «sí, paga»";
        world.types("paga la factura", spoken).await;
        assert_eq!(asked(), [first]);
        for words in ["vale", "Sí.", "ok"] {
            world.types(words, spoken).await;
            let again = "Para pagar, di «sí, paga». ¿Pago 41,20 €?";
            assert_eq!(asked(), [first, again], "{words}");
            assert_eq!(world.app.lines(), [""; 0], "{words}");
        }
        world.types("Sí, paga.", spoken).await;
        assert_eq!(world.app.lines(), ["click 10 10", "done \"pagado\""]);
        assert_eq!(world.states(), [ACTIVE, "done"]);
    }
}

/// Whoever lets it pay is told, and a word stops it. "Vale" stops nothing.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_may_pay_stops_at_cancela() {
    for says in ["cancela", "no", "para", "no, espera"] {
        for spoken in [true, false] {
            let world = at_the_till(json!({"pays": true}), "Comprar", &["click 10 10\ndone\n"]);
            world.types("compra el billete", spoken).await;
            let told = Some(("Lo compro".into(), true));
            assert_eq!(world.waits(), told);
            world.types("vale", spoken).await;
            assert_eq!((world.waits(), world.app.lines()), (told, vec![]), "vale");
            world.types(says, spoken).await;
            sleep(Duration::from_secs(9)).await;
            assert_eq!((world.waits(), world.app.lines()), (None, vec![]), "{says}");
        }
    }
}

/// They have just let it go, and it did not run: the app found another button there. Of
/// money they are told once more.
#[tokio::test(flavor = "local", start_paused = true)]
async fn money_is_announced_each_time() {
    let buys = "click 10 10\n";
    let terms = json!({"confirmations": false, "pays": true});
    let world = at_the_till(terms, "Comprar", &[buys, buys]);
    let told = Some(("Lo compro".into(), true));
    world.types("compra el billete", false).await;
    assert_eq!(world.waits(), told);
    world.app.fails.borrow_mut().push_back("stale_target");
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(2)).await;
    assert_eq!(world.app.lines(), ["click 10 10"]);
    assert_eq!(world.waits(), told);
    assert_eq!(world.app.heard("confirm.request").len(), 2);
}

/// The app counts down, and is gone.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_stopped_what_nobody_answered() {
    let (world, _) = announcing("background", [""]);
    let ran = world.acts(&["press cmd+q"]).await;
    assert!(ran[0].contains("nobody answered"), "{ran:?}");
}
