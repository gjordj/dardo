//! What a model may do in a session, and what the app hears of it: on the desk
//! that it gets when Live is on.

mod messages;

use std::future::pending;
use std::mem::take;
use std::sync::atomic::Ordering;
use std::time::Duration;

use dardo_gate::Reply as Says;
use dardo_instant::did_not_run;
use dardo_kernel::Config;
use dardo_kernel::testing::{Reply, ScriptedModel};
use dardo_language::ENGLISH;
use dardo_live::{Delegated, Failure, LOOK_AT_IT, News, Note, Ordered, Plan, Step};
use dardo_protocol::Origin;
use dardo_text::text::len;
use dardo_text::tongue::Tongue;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

use crate::session::asked::MAX_WORDS;
use crate::session::board::Ending;
use crate::session::live::testing::{config, desk, world};
use crate::session::planning::Wanted;
use crate::session::refusal::BUSY;
use crate::session::reported::name;
use crate::session::testing::{World, named};

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_shows_the_conversation() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    desk.begins();
    desk.tell(News::Talking(true));
    desk.tell(News::Heard {
        words: format!("{}the end", "x".repeat(MAX_WORDS)),
        means: None,
        complete: false,
        goes_on: false,
        stops: false,
    });
    desk.tell(News::Says("Done.".into()));
    desk.tell(News::Failed(Failure {
        what: "It is gone.".into(),
        tried: vec!["Look for it".into()],
    }));
    desk.tell(News::Through);
    desk.tell(News::Found((100, 50)));
    let step = |says: &str, is_added, end| Step {
        says: says.into(),
        is_added,
        end,
    };
    let steps = [
        step("Find it", false, Some(dardo_live::End::Done)),
        step("Send it", false, None),
        step("Book it", true, None),
    ];
    let procedure = [
        step("1. Lock up", false, Some(dardo_live::End::Done)),
        step(
            "2. Count the till",
            false,
            Some(dardo_live::End::Failed("it is stuck".into())),
        ),
        step("3. Lights off", false, None),
        step(
            "4. Water the plants",
            false,
            Some(dardo_live::End::Skipped("you said no".into())),
        ),
    ];
    for steps in [&steps[..2], &steps, &procedure] {
        let waits = steps.len() == 4;
        desk.tell(News::Plan(Plan {
            steps: steps.to_vec(),
            waits,
            ..Plan::default()
        }));
    }
    sleep(Duration::from_millis(1)).await;
    let app = &world.app;
    let activity = [("agent", false), ("user", true)].map(|(who, active)| json!({"who": who, "active": active}));
    assert_eq!(app.heard("live.activity"), activity);
    let said = &app.heard("live.transcript")[0];
    assert_eq!((&said["role"], &said["final"]), (&json!("user"), &json!(false)));
    let words = said["text"].as_str().unwrap();
    assert!(len(words) == MAX_WORDS && words.ends_with("the end"));
    assert_eq!(app.heard("say"), [json!({"text": "Done."})]);
    let failed = json!({"code": "failed", "message": "It is gone.", "tried": ["Look for it"]});
    assert_eq!(app.heard("error"), [failed]);
    let through = json!({"role": "agent", "text": "", "final": true});
    assert_eq!(app.heard("live.transcript").last(), Some(&through));
    let circle = json!({"shape": "circle", "x": 86, "y": 36, "w": 28, "h": 28, "ttl_ms": 900});
    assert_eq!(app.heard("ink.draw"), [circle]);
    let plans = [
        json!({"steps": ["Find it", "Send it"], "done": 1}),
        json!({"steps": ["Find it", "Send it", "Book it"], "done": 1, "added": [2]}),
        json!({
            "steps": ["1. Lock up", "2. Count the till", "3. Lights off", "4. Water the plants"],
            "done": 2,
            "skipped": [{"step": 3, "why": "you said no"}],
            "failed": [{"step": 1, "why": "it is stuck"}],
            "waits": true,
        }),
    ];
    assert_eq!(app.heard("plan.updated"), plans);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_plays_the_models_voice() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    for sound in [b"ab", b"cd"] {
        desk.tell(News::Voice(sound.into()));
    }
    for complete in [false, true] {
        let words = "On it.".into();
        desk.tell(News::Answers { words, complete });
    }
    desk.tell(News::Hush);
    desk.tell(News::Problem("no quota".into()));
    sleep(Duration::from_millis(1)).await;
    let app = &world.app;
    assert_eq!(app.heard("VoiceOut"), [json!([1, [97, 98]]), json!([2, [99, 100]])]);
    assert_eq!(
        app.heard("live.transcript"),
        [false, true].map(|last| json!({"role": "agent", "text": "On it.", "final": last}))
    );
    let hush = json!({"who": "agent", "active": false, "interrupted": true});
    assert_eq!(app.heard("live.activity"), [hush]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn its_lines_run_in_one_turn() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    let turn = desk.take_turn().unwrap();
    assert!(desk.take_turn().is_none() && desk.delegate("x").is_err());
    assert_eq!(turn.act("press tab").await.unwrap().to_string(), "press tab (ok)");
    world.app.fails.borrow_mut().push_back("stale_target");
    assert!(!turn.act("press enter").await.unwrap().ran());
    assert!(turn.act("nonsense 12").await.is_err());
    assert_eq!(world.app.labels(), ["Working"]);
    drop(turn);
    sleep(Duration::from_millis(1)).await;
    assert_eq!(world.app.labels(), ["Working", "Listening"]);
    assert_eq!(world.app.lines(), ["press tab", "press return"]);
    world.place.screen.held(Some("a password".into())).unwrap();
    let why = desk.take_turn().unwrap().act("press tab").await.unwrap_err();
    assert!(why.contains("a password"), "{why}");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_hears_that_the_model_thinks_before_its_lines_and_between_two() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    desk.tell(News::Thinks(true));
    for line in ["press tab", "press space"] {
        let turn = desk.take_turn().unwrap();
        assert!(turn.act(line).await.unwrap().ran());
    }
    desk.tell(News::Thinks(false));
    sleep(Duration::from_millis(1)).await;
    let [thinks, works, rests] = [
        json!({"label": "Listening", "thinks": true}),
        json!({"label": "Working"}),
        json!({"label": "Listening"}),
    ];
    let heard = world.app.heard("computer.label.updated");
    assert_eq!(
        heard,
        [&thinks, &works, &thinks, &works, &thinks, &rests].map(Value::clone)
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_order_that_says_it_all_runs_by_itself() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let desk = desk(&world, &live).await;
    let next = desk.order("next song").unwrap();
    assert!(world.app.lines().is_empty(), "the user may go on");
    assert!(next.is_harmless && !desk.order("close the tab").is_some_and(|order| order.is_harmless));
    assert_eq!(next.run.await, Ordered::Done("press nexttrack (ok)".into()));
    assert_eq!(world.app.lines(), ["press nexttrack"]);
    world.app.fails.borrow_mut().push_back("open_not_found");
    let unknown = desk.order("open Cosmonaut").unwrap().run.await;
    assert!(matches!(unknown, Ordered::Unknown { tried: None, .. }), "{unknown:?}");
    let why = "no_tab: Mail: \"Audios\"";
    world.app.fails.borrow_mut().push_back(why);
    let tab = desk.order("Tap de Audio.").unwrap();
    assert!(tab.is_harmless);
    let unknown = Ordered::Unknown {
        why: did_not_run("Tap de Audio.", why, ENGLISH),
        tried: Some(format!("tab \"Audio\" (error: {why})")),
    };
    assert_eq!(tab.run.await, unknown);
    assert!(desk.order("open the letter from Ana and answer it").is_none());
    assert!(desk.is_dictation("Escribe que no puedo ir") && !desk.is_dictation("open the letter from Ana"));
    assert!(desk.is_unfinished("Escribe que no puedo ir a la.") && !desk.is_unfinished("Escribe que no puedo."));
    let _turn = desk.take_turn().unwrap();
    let busy = desk.order("next song").unwrap().run.await;
    assert_eq!(busy, Ordered::Failed(BUSY.into()));
}

/// In German "an" ends a whole order, and in English a name comes after it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_goes_on_is_told_by_the_language_that_they_speak() {
    for (tongue, whole, half) in [
        (Tongue::chosen("de", &[]), "Mach das Licht an.", "Schreib Ana und"),
        (Tongue::ENGLISH, "Schreib Ana und", "Mach das Licht an."),
    ] {
        let config = config();
        *config.tongue.lock() = tongue;
        let (world, live) = world(json!({}), config);
        let desk = desk(&world, &live).await;
        assert!(desk.is_unfinished(half) && !desk.is_unfinished(whole), "{tongue:?}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_cancel_takes_away_what_an_app_asks() {
    let (world, live) = world(json!({"mode": "drive", "capabilities": ["cancel"]}), config());
    let desk = desk(&world, &live).await;
    let mut run = 0;
    for (error, was_busy, line, told) in [
        (
            None,
            false,
            "cancel any",
            "Done(\"cancel what an app asks in front of them (ok)\")",
        ),
        (None, true, "cancel", "Done("),
        // The stop has worked, so they hear of no error.
        (Some("nothing_to_cancel"), false, "cancel any", "Nothing"),
        (Some("app_not_ready"), false, "cancel any", "Nothing"),
        (
            Some("not_closed"),
            false,
            "cancel any",
            "Unknown { why: \"“Cancela.” did not run: it is still open\", tried: Some(\"cancel what an app asks in \
             front of them (error: not_closed",
        ),
    ] {
        world.app.fails.borrow_mut().extend(error);
        let order = desk.cancel("Cancela.", was_busy).unwrap();
        assert_eq!(world.app.lines().len(), run, "everything stops first");
        let came = format!("{:?}", order.run.await);
        run += 1;
        assert!(came.starts_with(told), "{came}");
        assert_eq!(world.app.lines()[run - 1..], [line]);
    }
    // Nobody has to see the screen for it.
    world.place.screen.held(Some("a password".into())).unwrap();
    let order = desk.cancel("cancel", false).unwrap();
    assert!(!order.is_harmless && matches!(order.run.await, Ordered::Done(_)));
    let _turn = desk.take_turn().unwrap();
    assert_eq!(desk.cancel("cancel", false).unwrap().run.await, Ordered::Nothing);
    assert_eq!(world.app.lines().len(), run + 1, "something else acts");
}

/// They had begun to say it when that job was still at work.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_cancel_may_be_for_a_job_that_is_over_by_now() {
    let (world, live) = world(json!({"mode": "drive", "capabilities": ["cancel"]}), config());
    let desk = desk(&world, &live).await;
    for (is_at_work, line) in [(true, "cancel"), (false, "cancel any")] {
        let job = is_at_work.then(|| desk.take_turn().unwrap());
        desk.tell(News::Talking(true));
        drop(job);
        desk.cancel("cancel", false).unwrap().run.await;
        assert_eq!(world.app.lines().last().unwrap(), line);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn only_an_app_that_can_cancel_is_told_to() {
    for asked in [
        json!({"mode": "drive"}),
        // There, nothing is touched.
        json!({"mode": "guide", "capabilities": ["cancel"]}),
    ] {
        let (world, live) = world(asked, config());
        assert!(desk(&world, &live).await.cancel("cancel", false).is_none());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_somebody_dictates_is_never_lost() {
    let asked = json!({"mode": "drive", "capabilities": ["ax.focus", "draw"]});
    let (world, live) = world(asked, judged_by_words());
    let desk = desk(&world, &live).await;
    world.app.focused.replace(Some(named("AXTextArea", "Message")));
    // The app is late with the screen.
    world
        .place
        .screen
        .held(Some("nobody knows what has the keys".into()))
        .unwrap();
    let typed = desk.order("Escribe llego tarde.").unwrap().run.await;
    assert!(matches!(typed, Ordered::Done(_)), "{typed:?}");
    // Something else acts.
    let _turn = desk.take_turn().unwrap();
    let busy = desk.order("Escribe ya voy.").unwrap().run.await;
    assert_eq!(busy, Ordered::Failed(BUSY.into()));
    sleep(Duration::from_millis(1)).await;
    assert_eq!(world.app.lines(), ["type \"llego tarde\"", "answer \"ya voy\""]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_did_not_work_goes_when_they_say_so_however_late() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let desk = desk(&world, &live).await;
    let fails = || desk.tell(News::Failed(Failure::because("No network.")));
    fails();
    sleep(Duration::from_secs(3600)).await;
    let order = desk.order("Cierra eso.").unwrap();
    assert_eq!(order.run.await, Ordered::Done("clear (ok)".into()));
    // They clicked it away, and "that" is something else.
    for by_hand in [
        json!({"kind": "dismissed", "by": "user"}),
        json!({"kind": "cleared", "by": "user"}),
        json!({"kind": "cleared", "ids": ["a"], "by": "user"}),
    ] {
        fails();
        world
            .say("draw.event", json!({"kind": "dismissed", "ids": ["a"], "by": "user"}))
            .await;
        assert!(desk.order("Cierra eso.").is_some(), "that was a drawing");
        world.say("draw.event", by_hand).await;
        assert!(desk.order("Cierra eso.").is_none());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_said_goes_when_they_say_so() {
    for news in [
        News::Says("It is Tuesday.".into()),
        News::Failed(Failure::because("No network.")),
    ] {
        let (world, live) = world(json!({"mode": "drive"}), config());
        let desk = desk(&world, &live).await;
        assert!(desk.order("Cierra eso.").is_none(), "nothing was said");
        desk.tell(news);
        let order = desk.order("Cierra eso.").unwrap();
        assert_eq!(order.run.await, Ordered::Done("clear (ok)".into()));
        assert_eq!(world.app.lines(), ["clear"]);
        assert!(desk.order("Cierra eso.").is_none(), "it has gone");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_somebody_dictates_is_typed_only_where_a_text_has_the_keys() {
    let nowhere = || Ordered::Unknown {
        why: did_not_run("Escribe hola.", "click where the text goes, and say it again", ENGLISH),
        tried: None,
    };
    for (focused, ended) in [
        (
            Some("AXTextArea"),
            Ordered::Done("type \"hola\" on \"Message\" (ok)".into()),
        ),
        (Some("AXButton"), nowhere()),
        (None, nowhere()),
    ] {
        let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
        let (world, live) = world(asked, judged_by_words());
        let desk = desk(&world, &live).await;
        world.app.focused.replace(focused.map(|role| named(role, "Message")));
        let typed = usize::from(matches!(ended, Ordered::Done(_)));
        assert_eq!(desk.order("Escribe hola.").unwrap().run.await, ended, "{focused:?}");
        assert_eq!(world.app.lines().len(), typed, "{focused:?}");
    }
    let (world, live) = world(json!({"mode": "drive"}), judged_by_words());
    let order = desk(&world, &live).await.order("Escribe hola.").unwrap();
    assert_eq!(order.run.await, nowhere(), "nobody can tell");
}

/// On a page that nobody writes in, the letters would be shortcuts.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_text_that_nothing_takes_waits_for_a_click_on_its_field() {
    let asked = json!({"mode": "drive", "capabilities": ["ax.focus", "ax.at"]});
    let (world, live) = world(asked, judged_by_words());
    let mut page = named("AXWebArea", "News");
    page["takes_text"] = json!(false);
    world.app.focused.replace(Some(page));
    world.app.there.replace(Some(named("AXTextField", "Name")));
    let turn = desk(&world, &live).await.take_turn().unwrap();
    let typed = turn.act("type \"Ana\"").await.unwrap();
    assert!(
        !typed.ran() && typed.to_string().contains("click the field first"),
        "{typed}"
    );
    for line in ["click 10 10", "type \"Ana\""] {
        assert!(turn.act(line).await.unwrap().ran(), "{line}");
    }
    assert_eq!(world.app.lines(), ["click 10 10", "type \"Ana\""]);
    assert_eq!(world.app.values("confirm.request", "summary"), [""; 0]);
}

/// What they say next may be about something else.
#[tokio::test(flavor = "local", start_paused = true)]
async fn live_goes_on_from_its_own_lines_until_they_say_more() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    let live = async |line: &str| {
        assert!(desk.take_turn().unwrap().act(line).await.unwrap().ran(), "{line}");
    };
    let order = async |words: &str| {
        let ended = desk.order(words).unwrap().run.await;
        assert!(matches!(ended, Ordered::Done(_)), "{words}");
    };
    // The lines for which the app was told to start afresh.
    let afresh = || {
        let (mut told, mut lines) = (false, vec![]);
        for (kind, data) in world.app.events() {
            match &*kind {
                "live.activity" => told = true,
                "computer.commands" if take(&mut told) => lines.push(data["cmds"][0]["line"].clone()),
                _ => {}
            }
        }
        lines
    };
    live("press cmd+t").await;
    order("undo").await;
    live("type \"hello\"").await;
    assert!(afresh().is_empty());
    desk.begins();
    live("press cmd+v").await;
    order("open Notes").await;
    assert_eq!(afresh(), ["press cmd+v"]);
    assert_eq!(world.app.heard("live.activity").len(), 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_an_app_asks_is_for_whoever_ran_the_last_line() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    let act = async |line: &str| desk.take_turn().unwrap().act(line).await.unwrap();
    let the_app_asks = async |what: Option<&str>| {
        let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "app_asks": what});
        world.say("client.state", state).await;
        desk.app_asks().now_or_never()
    };
    let save = || Some("Save it?".to_owned());
    desk.begins();
    assert_eq!(the_app_asks(Some("Save it?")).await, None, "it did nothing here");
    desk.begins();
    act("press cmd+w").await;
    assert_eq!(the_app_asks(None).await, None);
    assert_eq!(the_app_asks(Some("Save it?")).await, save());
    assert_eq!(the_app_asks(Some("Save it?")).await, None, "it has heard that");
    let shown = world.place.screen.ring.newest().unwrap();
    world
        .say(
            "client.state",
            json!({"held": [], "pointer": {"x": 0, "y": 0}, "app_asks": "Replace it?"}),
        )
        .await;
    desk.note(Note::Asks(None));
    desk.note(Note::Asks(Some(&shown)));
    assert_eq!(the_app_asks(Some("Replace it?")).await, None, "it has seen that");
    let task = world.place.board.begin("tidy up", Origin::Model);
    act("press cmd+w").await;
    assert_eq!(the_app_asks(Some("Move it?")).await, None, "a job is at work");
    world.place.board.end(task, Ending::Done);
    desk.begins();
    act("press cmd+w").await;
    desk.stop().await;
    assert_eq!(the_app_asks(Some("Save it?")).await, None, "they said stop");
    world.app.show_screen();
    desk.begins();
    act("press cmd+w").await;
    assert_eq!(the_app_asks(Some("Save it?")).await, save());
}

/// The conversation goes on, and what they had asked for is over.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_looks_for_a_payment_once_the_answer_is_there() {
    let terms = json!({"mode": "drive", "capabilities": ["payments", "ax.at"]});
    let (world, live) = world(terms, config());
    let desk = desk(&world, &live).await;
    world.app.says_yes.set(true);
    world.app.there.replace(Some(named("AXButton", "Pay $5")));
    let ended = || world.app.values("payment.ended", "ended");
    let pays = async || {
        desk.begins();
        let ended = desk.take_turn().unwrap().act("click 10 10").await.unwrap();
        assert!(ended.ran() && desk.is_paying(), "{ended}");
        assert_eq!(desk.paid(None), Err(LOOK_AT_IT.into()));
        world.app.show_screen();
        let shown = world.place.screen.ring.newest().unwrap();
        desk.note(Note::Asks(Some(&shown)));
        assert!(!desk.is_paying());
    };
    pays().await;
    desk.tell(News::Through);
    sleep(Duration::from_millis(1)).await;
    assert_eq!(ended(), ["unknown"]);
    assert!(desk.paid(None).is_err(), "it is too late to say so");
    desk.tell(heard("buy a ticket to Oslo", false));
    pays().await;
    assert_eq!(desk.paid(None), Ok("ok".into()));
    assert!(desk.paid(None).is_err(), "once is enough");
    desk.tell(News::Through);
    sleep(Duration::from_millis(1)).await;
    assert_eq!(ended(), ["unknown", "paid"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_task_is_not_judged_by_the_app_that_live_worked_in() {
    for (asked, stays) in [
        (json!({"mode": "background"}), false),
        // The keys go to the same place, whoever clicked.
        (json!({"mode": "background", "target_app": "Mail"}), true),
        (json!({"mode": "drive"}), true),
    ] {
        let mut can = json!({"capabilities": ["ax.at"]});
        can.as_object_mut().unwrap().extend(asked.as_object().unwrap().clone());
        let (world, live) = world(can, judged_by_words());
        let desk = desk(&world, &live).await;
        world.app.says_yes.set(true);
        let field = |role: &str| json!({"role": role, "title": "Message", "x": 0, "y": 0, "w": 128, "h": 96});
        let the_app_says = async |role: &str| {
            sleep(Duration::from_secs(2)).await;
            let mut keys = field(role);
            keys["after_cmd"] = json!(name(world.place.client.last_line()));
            let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true, "ax_focus": keys});
            world.say("client.state", state).await;
        };
        let task = async || {
            let reply = "press return\ndone \"did it\"\n";
            world.services.model.replace(ScriptedModel::new([reply]));
            let wanted = Wanted::new("look it up", Origin::User);
            world.session.planning.start(wanted).unwrap().work.await.unwrap();
        };
        world.app.there.replace(Some(field("AXTextArea")));
        assert!(desk.take_turn().unwrap().act("click 10 10").await.unwrap().ran());
        the_app_says("AXTextArea").await;
        task().await;
        the_app_says("AXTextArea").await;
        // Nobody acted since.
        task().await;
        let questions = world.app.values("confirm.request", "summary");
        let about: Vec<_> = questions.iter().filter_map(|asked| asked.split(' ').next()).collect();
        let all = ["Send", "Send"];
        assert_eq!(about, if stays { &all[..] } else { &all[1..] }, "{asked}");
    }
}

/// Only the words of a line and of its task say how risky it is.
fn judged_by_words() -> Config {
    Config {
        decider: "local".into(),
        risk_threshold: Config::default().risk_threshold,
        ..config()
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_systems_search_opens_an_app_without_a_question() {
    let (world, live) = world(json!({"mode": "drive"}), judged_by_words());
    let desk = desk(&world, &live).await;
    let turn = desk.take_turn().unwrap();
    let run = async |lines: &[&str]| {
        for line in lines {
            assert!(turn.act(line).await.unwrap().ran(), "{line}");
        }
    };
    // Before anybody says what has the keys.
    run(&["press cmd+space", "type \"audio midi\"", "press return"]).await;
    run(&["press cmd+space"]).await;
    sleep(Duration::from_secs(2)).await;
    let search = json!({"role": "AXSearchField", "title": "Spotlight Search", "after_cmd": "c_000000000004"});
    let state = json!({
        "held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true,
        "frontmost_app": "Chat", "frontmost_bundle": "com.apple.campo", "ax_focus": search,
    });
    world.say("client.state", state).await;
    run(&["type \"mail\"", "press return"]).await;
    assert_eq!(world.app.lines().len(), 6);
    assert_eq!(world.app.values("confirm.request", "summary"), [""; 0]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_is_in_a_terminal_where_another_app_can_come_in_front() {
    for (asked, others_come) in [
        (json!({"mode": "drive"}), true),
        (json!({"mode": "drive", "target_app": "Ghostty"}), false),
        (json!({"mode": "background"}), false),
    ] {
        let (world, live) = world(asked, config());
        let desk = desk(&world, &live).await;
        assert!(!desk.is_in_a_terminal(), "nobody knows what is in front");
        for (app, is_one) in [("Ghostty", true), ("Safari", false), ("Terminal", true)] {
            let state = json!({
                "held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true, "frontmost_app": app,
            });
            world.say("client.state", state).await;
            assert_eq!(desk.is_in_a_terminal(), is_one && others_come, "{app}");
        }
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_app_in_front_is_one_that_they_come_back_to() {
    for (mode, app, front) in [
        ("drive", "Safari", Some("Safari")),
        ("drive", "SecurityAgent", None),
        ("background", "Safari", None),
    ] {
        let (world, live) = world(json!({"mode": mode}), config());
        let desk = desk(&world, &live).await;
        assert_eq!(desk.front_app(), None, "nobody has said");
        let state = json!({
            "held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true, "frontmost_app": app,
        });
        world.say("client.state", state).await;
        assert_eq!(desk.front_app().as_deref(), front, "{mode}, {app}");
    }
}

fn heard(words: &str, goes_on: bool) -> News {
    News::Heard {
        words: words.into(),
        means: None,
        complete: true,
        goes_on,
        stops: false,
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_message_is_sent_without_a_question_when_they_said_to_send_it() {
    for (says, asks) in [
        (&[("write it down", false)][..], &["Send the message?"][..]),
        (&[("tell Bob that I send it later", false)], &[]),
        (&[("tell Bob", false), ("that I send it later", true)], &[]),
        // Those words were for something else.
        (&[("tell Bob", false), ("write it down", false)], &["Send the message?"]),
    ] {
        let (world, live) = world(json!({"mode": "drive", "capabilities": ["ax.at"]}), judged_by_words());
        let field = json!({"role": "AXTextArea", "title": "Message", "x": 0, "y": 0, "w": 128, "h": 96});
        world.app.there.replace(Some(field));
        world.app.says_yes.set(true);
        let desk = desk(&world, &live).await;
        says.iter()
            .for_each(|&(words, goes_on)| desk.tell(heard(words, goes_on)));
        // The model looks at the screen before it sends.
        for lines in [&["click 10 10", "type \"I send it later\""][..], &["press return"]] {
            let turn = desk.take_turn().unwrap();
            for line in lines {
                assert!(turn.act(line).await.unwrap().ran(), "{line}");
            }
        }
        assert_eq!(world.app.lines().len(), 3);
        assert_eq!(world.app.values("confirm.request", "summary"), asks, "{says:?}");
    }
}

/// "Close the tab", and the page asks whether to leave it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_is_for_what_an_order_without_a_model_brought() {
    for has_begun in [false, true] {
        let (world, live) = world(json!({"mode": "drive", "capabilities": ["ax.at"]}), judged_by_words());
        world.app.there.replace(Some(named("AXButton", "Delete")));
        world.app.says_yes.set(true);
        let desk = desk(&world, &live).await;
        desk.tell(heard("next song", false));
        if has_begun {
            desk.order("next song").unwrap().run.await;
        }
        desk.tell(heard("yes", true));
        assert!(desk.take_turn().unwrap().act("click 10 10").await.unwrap().ran());
        assert_eq!(
            world.app.heard("confirm.request").len(),
            usize::from(!has_begun),
            "{has_begun}"
        );
    }
}

fn who_wants_no_questions() -> Value {
    json!({"mode": "drive", "confirmations": false, "capabilities": ["ax.focus", "countdown"]})
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_somebody_dictates_is_sent_when_they_say_so() {
    let (world, live) = world(who_wants_no_questions(), judged_by_words());
    world.app.focused.replace(Some(named("AXTextArea", "Message")));
    let desk = desk(&world, &live).await;
    let typed = desk.order("Escribe te dejo las llaves.").unwrap().run.await;
    assert!(matches!(typed, Ordered::Done(_)), "{typed:?}");
    let act = async |line: &str| desk.take_turn().unwrap().act(line).await.unwrap().to_string();
    // They went on, and it came as a request of its own.
    desk.tell(heard("El portal está siempre abierto.", false));
    assert!(act("type \" El portal está siempre abierto.\"").await.ends_with("(ok)"));
    let left = act("press return").await;
    assert!(left.contains("not to send it"), "{left}");
    desk.tell(heard("Envíalo.", true));
    assert!(act("press return").await.ends_with("(ok)"));
    assert_eq!(world.app.lines().len(), 3);
    assert_eq!(world.app.values("confirm.request", "summary"), [""; 0]);
}

/// The menu of a message did not open, and the click for it went to the chat of
/// somebody else.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_is_written_to_somebody_whom_nobody_named() {
    let (world, live) = world(who_wants_no_questions(), judged_by_words());
    let desk = desk(&world, &live).await;
    let act = async |line: &str| desk.take_turn().unwrap().act(line).await.unwrap().to_string();
    let opens = async |who: &str| {
        let chat = named("AXTextArea", &format!("Type a message to {who}"));
        world.app.clicked.replace(Some(chat));
        assert!(act("click 10 10").await.contains("(ok"));
    };
    desk.tell(heard("tell Ana that it is at six", false));
    opens("Ana López").await;
    assert!(act("type \"It is at six.\"").await.ends_with("(ok)"), "they named her");
    assert!(act("press return").await.ends_with("(ok)"));

    desk.tell(heard("no, at seven, change it", false));
    opens("Bob").await;
    let refused = act("type \"It is at seven.\"").await;
    assert!(
        refused.contains("(refused: ") && refused.contains("\"Bob\""),
        "{refused}"
    );
    assert_eq!(world.app.lines().len(), 4, "nothing was typed");

    // It has looked, and Bob is right.
    assert!(act("type \"It is at seven.\"").await.ends_with("(ok)"));
    // The model named who that is, in one line or another.
    opens("Carla (work)").await;
    desk.note(Note::Names("click @\"Carla\""));
    assert!(act("type \"Hi\"").await.ends_with("(ok)"));
    opens("Mum").await;
    assert!(act("type \"Hi mum!\"").await.ends_with("(ok)"));
    assert_eq!(world.app.values("confirm.request", "summary"), [""; 0]);
}

/// They open the chats themselves, and say no name.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_message_goes_to_whom_the_model_sees_there() {
    let (world, live) = world(who_wants_no_questions(), judged_by_words());
    let desk = desk(&world, &live).await;
    let opens = async |who: &str| {
        sleep(Duration::from_secs(2)).await;
        let mut keys = named("AXTextArea", &format!("Type a message to {who}"));
        keys["after_cmd"] = json!(name(world.place.client.last_line()));
        let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true, "ax_focus": keys});
        world.say("client.state", state).await;
    };
    for (who, then_opens) in [("Ana", None), ("Bob", None), ("Carla", Some("Dave"))] {
        opens(who).await;
        desk.tell(heard("write that I am late", false));
        desk.note(Note::Asks(None));
        if let Some(who) = then_opens {
            opens(who).await;
        }
        let wrote = desk.take_turn().unwrap().act("type \"I am late.\"").await.unwrap();
        assert_eq!(wrote.ran(), then_opens.is_none(), "{who}: {wrote}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_leaves_what_they_dictated_in_its_field() {
    let sends = "type \"Llego tarde.\"\npress return\ndone \"sent\"\n";
    let lines = ScriptedModel::new([sends, "done \"written, not sent\"\n"]);
    let world = World::with(who_wants_no_questions(), lines, judged_by_words());
    world.app.focused.replace(Some(named("AXTextArea", "Message")));
    let live = world.session.live.clone();
    let desk = desk(&world, &live).await;
    desk.tell(heard("escribe llego tarde", false));
    let job = desk.delegate("put into the chat that he is late").unwrap();
    assert!(job.ended.await.starts_with("done: written, not sent"));
    assert_eq!(
        world.app.lines(),
        ["type \"Llego tarde.\"", "done \"written, not sent\""]
    );
    assert_eq!(world.app.values("confirm.request", "summary"), [""; 0]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_asked_in_their_language_and_about_the_app_in_front() {
    let (world, live) = world(json!({"mode": "drive"}), judged_by_words());
    world.app.says_yes.set(true);
    let pointer = json!({"x": 0, "y": 0});
    let front = json!({"held": [], "pointer": pointer, "drive_consent": true, "frontmost_app": "Safari"});
    world.say("client.state", front).await;
    let desk = desk(&world, &live).await;
    for (says, line, asks) in [
        ("What is the weather in Rome?", "press cmd+w", "Close this tab?"),
        ("Busca un vuelo a Roma.", "press cmd+w", "¿Cierro esta pestaña?"),
        // It is of any language, so they still talk in the one before.
        ("Slack.", "press cmd+q", "¿Cierro Safari?"),
    ] {
        desk.tell(heard(says, false));
        assert!(desk.take_turn().unwrap().act(line).await.unwrap().ran(), "{says}");
        assert_eq!(
            world.app.values("confirm.request", "summary").last().unwrap(),
            asks,
            "{says}"
        );
    }
}

/// By the languages of their computer. What they said was written down wrong.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_reads_only_one_language_is_asked_in_that_one() {
    for (tongue, asks) in [
        (Tongue::ONLY_ENGLISH, "Close this tab?"),
        (Tongue::ONLY_SPANISH, "¿Cierro esta pestaña?"),
    ] {
        let config = judged_by_words();
        *config.tongue.lock() = tongue;
        let (world, live) = world(json!({"mode": "drive"}), config);
        world.app.says_yes.set(true);
        let browser = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Safari"});
        world.say("client.state", browser).await;
        let desk = desk(&world, &live).await;
        for says in ["Notes.", "Busca un vuelo a Roma.", "Look for a flight to Rome."] {
            desk.tell(heard(says, false));
            assert!(
                desk.take_turn().unwrap().act("press cmd+w").await.unwrap().ran(),
                "{says}"
            );
            let asked = world.app.values("confirm.request", "summary");
            assert_eq!(asked.last().unwrap(), asks, "{says}");
        }
    }
}

/// In the settings, while the session goes on. The app writes what it knows again and again, and
/// that takes nothing back of what they say since.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_asked_in_the_language_that_they_choose_meanwhile() {
    let config = judged_by_words();
    let app_says = config.tongue.clone();
    let (world, live) = world(json!({"mode": "drive"}), config);
    world.app.says_yes.set(true);
    let browser = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Safari"});
    world.say("client.state", browser).await;
    let desk = desk(&world, &live).await;
    let chosen = |code: &str| Tongue::reading(Some(code), &["en-US".into()]);
    let (german, spanish) = (chosen("de"), chosen("es"));
    let texts = &german.texts().asks;
    for (says, chosen, asks) in [
        ("What is the weather in Rome?", Tongue::ENGLISH, "Close this tab?"),
        ("", german, &*texts.asked(texts.close_tab)),
        // They asked for it in English, but before they chose this.
        ("", spanish, "¿Cierro esta pestaña?"),
        ("Look for a flight to Rome.", spanish, "Close this tab?"),
        ("", spanish, "Close this tab?"),
        ("Busca un hotel en Roma.", spanish, "¿Cierro esta pestaña?"),
    ] {
        if !says.is_empty() {
            desk.tell(heard(says, false));
        }
        *app_says.lock() = chosen;
        let asked = desk.take_turn().unwrap().act("press cmd+w").await.unwrap();
        assert!(asked.ran(), "{says}: {asked}");
        let asked = world.app.values("confirm.request", "summary");
        assert_eq!(asked.last().unwrap(), asks, "{chosen:?}: {says}");
    }
    assert_eq!(world.services.call.ended.get(), 0, "the conversation is the same");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_click_nobody_can_name_is_judged_by_what_they_said() {
    for (says, asked) in [
        ("pay the invoice", 1),
        ("send Bob the message", 0),
        ("show me the calendar", 0),
    ] {
        let (world, live) = world(json!({"mode": "drive", "capabilities": ["ax.at"]}), judged_by_words());
        world.app.says_yes.set(true);
        let desk = desk(&world, &live).await;
        desk.tell(heard(says, false));
        let turn = desk.take_turn().unwrap();
        assert!(turn.act("click 10 10").await.unwrap().ran(), "{says}");
        assert_eq!(world.app.values("confirm.request", "summary").len(), asked, "{says}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_question_can_be_answered_by_voice() {
    let (world, live) = world(json!({"mode": "drive"}), judged_by_words());
    let desk = desk(&world, &live).await;
    desk.tell(heard("pay the invoice", false));
    let turn = desk.take_turn().unwrap();
    let mut pays = turn.act("click 10 10");
    assert_eq!(desk.question(), None);
    let is_listened_for = |active| {
        desk.tell(News::Talking(active));
        world.place.config.asked.load(Ordering::Relaxed)
    };
    assert!(!is_listened_for(true));
    assert!(timeout(Duration::from_secs(9), &mut pays).await.is_err(), "it waits");
    assert!(!is_listened_for(false), "they began before");
    assert!(is_listened_for(true));
    let answers = |words: &str| {
        desk.answer(words, desk.question().as_ref());
        desk.tell(News::Answered(words.into()));
    };
    answers("yes, pay it");
    assert!(pays.await.unwrap().ran());
    assert_eq!(desk.question(), None);
    let said = &world.app.heard("live.transcript")[1];
    assert_eq!((&said["text"], &said["final"]), (&json!("yes, pay it"), &json!(true)));
    // It was a yes to that, and to nothing else.
    let mut deletes = turn.act("press cmd+delete");
    assert!(timeout(Duration::from_secs(9), &mut deletes).await.is_err());
    answers("no");
    assert!(!deletes.await.unwrap().ran());
}

/// They see where it is, and Dardo does nothing until they have done it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_only_they_can_do_has_a_ring_until_it_is_over() {
    const RING: &str = "circle 214 498 24 @theirs keep";
    for (can, lines) in [(json!(["draw"]), &[RING, "erase @theirs"][..]), (json!([]), &[])] {
        let (world, live) = world(json!({"mode": "drive", "capabilities": can}), judged_by_words());
        let desk = desk(&world, &live).await;
        desk.tell(heard("fill in the form and send it", false));
        let turn = desk.take_turn().unwrap();
        let ticks = Box::pin(sleep(Duration::from_secs(8)));
        let mut waits = turn.leaves_to_them("Tick the box", Some((214, 498)), ticks);
        assert!(timeout(Duration::from_secs(7), &mut waits).await.is_err(), "it waits");
        assert_eq!(world.app.lines(), lines[..lines.len().min(1)]);
        let asked = &world.app.heard("confirm.request")[0];
        assert_eq!(
            (&asked["summary"], &asked["theirs"]),
            (&json!("Tick the box"), &json!(true))
        );
        assert_eq!(world.app.labels().last().unwrap(), "Waiting for you");
        assert_eq!(waits.await, Says::Yes);
        sleep(Duration::from_millis(100)).await;
        assert_eq!(world.app.lines(), lines);
        assert_eq!(world.app.labels().last().unwrap(), "Working", "and the card goes");
        // They stop it, and nothing stays on their screen.
        let mut waits = turn.leaves_to_them("Tick the box", Some((214, 498)), Box::pin(pending()));
        assert!(timeout(Duration::from_secs(7), &mut waits).await.is_err());
        drop(waits);
        sleep(Duration::from_millis(100)).await;
        assert_eq!(world.app.lines(), [lines, lines].concat());
        // Such as a yes on their phone.
        let mut waits = turn.leaves_to_them("Say yes on your phone", None, Box::pin(pending()));
        assert!(timeout(Duration::from_secs(7), &mut waits).await.is_err());
        desk.answer("ya está", desk.question().as_ref());
        assert_eq!(waits.await, Says::Yes);
        assert_eq!(world.app.lines().len(), 2 * lines.len(), "it is nowhere on the screen");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_instead_of_a_yes_holds_the_line_back() {
    let terms = json!({"mode": "drive", "confirmations": false, "pays": true, "capabilities": ["countdown"]});
    let (world, live) = world(terms, judged_by_words());
    let desk = desk(&world, &live).await;
    let turn = desk.take_turn().unwrap();
    for (says, goes_on, asks) in [
        ("pay the water bill", false, "Press something that may pay"),
        ("how much is it?", true, "Press something that may pay? Say “yes, pay”"),
        ("yes", true, "Press something that may pay"),
        (
            "from which account?",
            true,
            "Press something that may pay? Say “yes, pay”",
        ),
        ("pay it", true, "Press something that may pay"),
        ("¿cuánto es?", true, "¿Pulso algo que quizá pague? Di «sí, paga»"),
        // It is of any language.
        ("ok", true, "Pulso algo que quizá pague"),
    ] {
        desk.tell(heard(says, goes_on));
        let pays = turn.act("click 10 10");
        assert!(timeout(Duration::from_secs(1), pays).await.is_err(), "{says}");
        let asked = world.app.heard("confirm.request").pop().unwrap();
        assert_eq!(asked["summary"], asks, "{says}");
        assert_eq!(asked.get("by_itself").is_some(), !asks.contains('?'), "{says}");
        // They begin to talk, and it is no yes.
        desk.tell(News::HeldBack);
    }
}

/// They chose to have no questions. Whatever they say while it works, a "no" that was for
/// something else too, makes the model look twice at the next line, and nobody asks them.
#[tokio::test(flavor = "local", start_paused = true)]
async fn at_once_no_word_of_theirs_makes_it_ask_line_by_line() {
    let at_once = json!({"confirmations": false, "ultra_fast": true, "capabilities": ["countdown", "ax.at"]});
    for button in ["Send", "Delete", "Log in"] {
        let mut terms = at_once.clone();
        terms["mode"] = json!("drive");
        let (world, live) = world(terms, judged_by_words());
        world.app.there.replace(Some(named("AXButton", button)));
        world.app.says_yes.set(true);
        let desk = desk(&world, &live).await;
        for (says, goes_on) in [
            ("change the plan with the steps of that note", false),
            ("bueno, no, espera, no se lo digas a Ana, hazlo tú", true),
            ("cinco", true),
            ("no, wait", true),
            ("pero tienes que hacerlo con la nota", true),
        ] {
            desk.tell(heard(says, goes_on));
            let turn = desk.take_turn().unwrap();
            let first = turn.act("click 10 10").await.unwrap();
            if !first.ran() {
                assert!(first.to_string().contains("second look"), "{says}: {first}");
                assert!(turn.act("click 10 10").await.unwrap().ran(), "{says}, {button}");
            }
        }
        let asked = world.app.heard("confirm.request");
        assert!(asked.iter().all(|asked| asked["by_itself"] == true), "{asked:?}");
    }
}

/// "Sí a todo" is for the rest of it, whatever they chose. A new request asks again.
#[tokio::test(flavor = "local", start_paused = true)]
async fn yes_to_all_is_the_last_answer_to_a_request() {
    let (world, live) = world(json!({"mode": "drive", "capabilities": ["ax.at"]}), judged_by_words());
    world.app.there.replace(Some(named("AXButton", "Delete")));
    let desk = desk(&world, &live).await;
    desk.tell(heard("tidy up", false));
    let turn = desk.take_turn().unwrap();
    for (says, waits) in [(None, false), (Some("show me the calendar"), true)] {
        says.into_iter().for_each(|says| desk.tell(heard(says, false)));
        let mut deletes = turn.act("click 10 10");
        assert!(timeout(Duration::from_secs(9), &mut deletes).await.is_err(), "it waits");
        desk.answer(if waits { "yes" } else { "Sí a todo." }, desk.question().as_ref());
        assert!(deletes.await.unwrap().ran());
        let again = timeout(Duration::from_secs(9), turn.act("click 10 10")).await;
        assert_eq!(again.is_err(), waits, "{says:?}");
    }
    assert_eq!(world.app.heard("confirm.request").len(), 3);
}

/// The switches of the app hold in each of the three ways: "Ask me", "Count down" and
/// "At once".
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_may_do_without_asking_is_the_same_in_every_way() {
    let ways = [
        json!({}),
        json!({"confirmations": false}),
        json!({"confirmations": false, "ultra_fast": true}),
    ];
    let first = Some(("Buy it? Say “yes, pay”", false));
    for way in ways {
        for (switches, says, button, asks) in [
            (json!({}), "send it to Ana", "Send", None),
            (json!({"sends": true}), "send it to Ana", "Send", None),
            (
                json!({"sends": false}),
                "send it to Ana",
                "Send",
                Some(("Send it?", false)),
            ),
            (json!({}), "buy the ticket to Rome", "Buy", first),
            (json!({"pays": false}), "buy the ticket to Rome", "Buy", first),
            (
                json!({"pays": true}),
                "buy the ticket to Rome",
                "Buy",
                Some(("Buy it", true)),
            ),
            // They never spoke of money.
            (json!({"pays": true}), "find a ticket to Rome", "Buy", first),
        ] {
            let what = format!("{says}: {switches}, {way}");
            let mut terms = json!({"mode": "drive", "capabilities": ["countdown", "ax.at"]});
            for more in [&way, &switches] {
                let more = more.as_object().unwrap().clone();
                terms.as_object_mut().unwrap().extend(more);
            }
            let (world, live) = world(terms, judged_by_words());
            world.app.there.replace(Some(named("AXButton", button)));
            let desk = desk(&world, &live).await;
            desk.tell(heard(says, false));
            let turn = desk.take_turn().unwrap();
            let runs = timeout(Duration::from_secs(9), turn.act("click 10 10")).await;
            assert_eq!(runs.is_ok_and(|ran| ran.unwrap().ran()), asks.is_none(), "{what}");
            let asked = world.app.heard("confirm.request").pop();
            let asked = asked.as_ref().map(|asked| {
                let by_itself = asked.get("by_itself").is_some();
                (asked["summary"].as_str().unwrap(), by_itself)
            });
            assert_eq!(asked, asks, "{what}");
        }
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_to_another_question_lifts_no_refusal() {
    let says = |text: &str| News::Says(text.into());
    let answers = |text: &str| News::Answers {
        words: text.into(),
        complete: true,
    };
    for (asks, runs) in [
        (says("¿Lo envío?"), true),
        (says("¿Le pongo un asunto?"), false),
        (answers("¿Lo envío?"), true),
        (answers("¿Le pongo un asunto?"), false),
    ] {
        let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["countdown", "ax.at"]});
        let (world, live) = world(terms, judged_by_words());
        world.app.there.replace(Some(named("AXButton", "Send")));
        let desk = desk(&world, &live).await;
        desk.tell(heard("escribe a Ana, pero no lo envíes todavía", false));
        desk.tell(asks);
        desk.tell(heard("sí", true));
        let turn = desk.take_turn().unwrap();
        let sends = timeout(Duration::from_secs(1), turn.act("click 10 10")).await;
        assert_eq!(sends.is_ok_and(|sent| sent.unwrap().ran()), runs);
        let asked = world.app.heard("confirm.request");
        assert_eq!(asked.len(), usize::from(!runs));
        assert!(asked.iter().all(|asked| asked.get("by_itself").is_none()), "{asked:?}");
    }
}

/// Each reply of the model begins anew, and still it knows what it has pressed. What they ask
/// for next pays as before.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_pays_twice_in_a_conversation() {
    let terms = json!({"mode": "drive", "pays": true, "capabilities": ["countdown", "ax.at"]});
    let (world, live) = world(terms, judged_by_words());
    world.app.there.replace(Some(named("AXButton", "Buy")));
    let desk = desk(&world, &live).await;
    let by_itself = ("Buy it", true);
    let asks = (
        "I have pressed “Buy” already, and I can't tell whether it was paid. Buy it? Say “yes, pay”",
        false,
    );
    for (says, looks_first, summary) in [
        (Some("buy the ticket to Rome"), false, by_itself),
        (None, true, asks),
        (Some("again"), true, asks),
        (Some("buy the ticket to Oslo"), false, by_itself),
    ] {
        says.into_iter().for_each(|says| desk.tell(heard(says, false)));
        let turn = desk.take_turn().unwrap();
        if looks_first {
            let refused = turn.act("click 10 10").await.unwrap();
            assert!(refused.to_string().contains("it may be paid"), "{refused}");
        }
        let mut buys = turn.act("click 10 10");
        assert!(timeout(Duration::from_secs(1), &mut buys).await.is_err());
        let asked = world.app.heard("confirm.request").pop().unwrap();
        let is = (asked["summary"].as_str().unwrap(), asked.get("by_itself").is_some());
        assert_eq!(is, summary, "{says:?}");
        desk.answer("yes, pay", desk.question().as_ref());
        assert!(buys.await.unwrap().ran());
    }
    assert_eq!(world.app.lines().len(), 4);
}

/// They read it, so the voice says nothing of it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_payment_that_is_gone_is_told_once() {
    let terms = json!({"mode": "drive", "capabilities": ["countdown", "ax.at", "ax.kept"]});
    let (world, live) = world(terms, judged_by_words());
    world.app.there.replace(Some(named("AXButton", "Buy")));
    let desk = desk(&world, &live).await;
    desk.tell(heard("buy the ticket to Rome", false));
    let turn = desk.take_turn().unwrap();
    let mut buys = turn.act("click 10 10");
    assert!(timeout(Duration::from_secs(3600), &mut buys).await.is_err(), "it waits");
    world.app.gone.set(true);
    world.app.there.take();
    let why = buys.await.unwrap_err();
    assert!(why.contains("nothing was paid (they have read that"), "{why}");
    sleep(Duration::from_millis(1)).await;
    let told = "I paid nothing: the payment is no longer on the screen.";
    assert_eq!(world.app.values("error", "message"), [told]);
    assert_eq!(world.app.lines(), [""; 0]);
}

/// The model looks twice before it wants that again, and then they can stop it once more.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_no_with_the_button_is_kept() {
    let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["countdown"]});
    let (world, live) = world(terms, judged_by_words());
    let desk = desk(&world, &live).await;
    desk.tell(heard("tidy up", false));
    let turn = desk.take_turn().unwrap();
    for times in 1..3 {
        let mut closes = turn.act("press cmd+q");
        assert!(timeout(Duration::from_secs(1), &mut closes).await.is_err());
        let asked = world.app.heard("confirm.request").pop().unwrap();
        assert_eq!(asked["by_itself"], true);
        let no = json!({"confirm_id": asked["confirm_id"], "approved": false});
        world.say("confirm.reply", no).await;
        assert!(!closes.await.unwrap().ran());
        let again = turn.act("press cmd+q").await.unwrap().to_string();
        assert!(again.contains("second look"), "{again}");
        assert_eq!(world.app.heard("confirm.request").len(), times);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_refuse_while_a_job_runs_counts_for_it() {
    let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["countdown"]});
    let slow = Reply {
        before_first: Duration::from_secs(3),
        ..Reply::from("press cmd+return\ndone \"sent\"\n")
    };
    let world = World::with(terms, ScriptedModel::new([slow]), judged_by_words());
    let live = world.session.live.clone();
    let desk = desk(&world, &live).await;
    desk.tell(heard("write to Ana that I am late", false));
    let _job = desk.delegate("write to Ana that he is late").unwrap();
    desk.tell(heard("but don't send it yet", true));
    sleep(Duration::from_secs(5)).await;
    let asked = world.app.heard("confirm.request").pop();
    assert_eq!(world.app.lines(), Vec::<String>::new(), "{asked:?}");
    assert_eq!(asked.unwrap().get("by_itself"), None);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_asked_for_counts_in_a_job_that_is_handed_over() {
    for (says, asks) in [
        ("clear it all out: delete the drafts", 0),
        ("have a look at the drafts", 1),
    ] {
        let config = Config {
            decider: "local".into(),
            ..judged_by_words()
        };
        let lines = ScriptedModel::new(["press cmd+delete\ndone \"did it\"\n"]);
        let world = World::with(json!({"mode": "drive"}), lines, config);
        let live = world.session.live.clone();
        world.app.says_yes.set(true);
        let desk = desk(&world, &live).await;
        desk.tell(heard(says, false));
        let job = desk.delegate("delete all drafts").unwrap();
        assert!(job.ended.await.starts_with("done: did it"));
        assert_eq!(world.app.values("confirm.request", "summary").len(), asks, "{says}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_line_nobody_waits_for_ends_by_itself() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    world.app.takes.set(Duration::from_secs(9));
    let turn = desk.take_turn().unwrap();
    let line = timeout(Duration::from_millis(50), turn.act("press tab"));
    assert!(line.await.is_err());
    drop(turn);
    assert!(world.place.floor.is_busy(), "it has not let go yet");
    sleep(Duration::from_millis(1)).await;
    assert!(!world.place.floor.is_busy());
    assert_eq!(world.app.lines(), ["press tab"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_in_drive_is_done_as_it_does_things_itself() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let kept = ScriptedModel::new([
        "press tab\npress space\nDONE Tidy.",
        "failed \"It is gone.\" \"Look for it\"",
    ]);
    world.services.kept.replace(Some(kept.clone()));
    let desk = desk(&world, &live).await;
    let job = desk.delegate("tidy up").unwrap();
    assert!(job.ended.await.starts_with("done: Tidy."));
    assert_eq!(world.app.lines(), ["press tab", "press space"]);
    assert!(kept.turns() == 1 && kept.prompt(0).contains("[the user asks] tidy up"));
    // The user has read it, so nobody has to say it again.
    let job = desk.delegate("find the letter from Ana").unwrap();
    assert_eq!(
        job.ended.await,
        "stopped: It is gone. (they have read that: reply SILENT, unless there is more to do for them)"
    );
}

/// It would begin again from nothing if it had to stop for that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_add_goes_to_the_job_that_is_at_work() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let slow = |text: &str| Reply {
        before_first: Duration::from_secs(2),
        ..text.into()
    };
    let kept = ScriptedModel::new([slow("press tab\nDONE Looked."), slow("press space\nDONE Both.")]);
    world.services.kept.replace(Some(kept.clone()));
    let desk = desk(&world, &live).await;
    let Delegated { adds, ended, .. } = desk.delegate("look in the mail").unwrap();
    let adds = adds.expect("Claude Code can be told of more");
    sleep(Duration::from_secs(1)).await;
    assert!(adds("look in the calendar"));
    assert!(ended.await.starts_with("done: Both."));
    assert!(!adds("look in the notes"), "it is over");
    assert_eq!(world.app.lines(), ["press space"]);
    assert_eq!(kept.turns(), 2);
    assert!(kept.prompt(1).contains("[the user asks] look in the calendar"));
    assert_eq!(
        world.app.values("task.updated", "state"),
        ["active", "done"],
        "one task"
    );
    // Nor does it go to another one.
    let next = desk.delegate("tidy up").unwrap();
    assert!(!adds("look in the notes") && next.adds.is_some());
}

/// As if they had said it all at once.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_may_do_what_they_asked_for_since() {
    for (says, asks) in [
        ("and delete the old drafts", 0),
        ("and have a look at the old drafts", 1),
    ] {
        let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), judged_by_words());
        let slow = Reply {
            before_first: Duration::from_secs(9),
            ..Reply::from("DONE")
        };
        let kept = ScriptedModel::new([slow, "press cmd+delete\nDONE Both.".into()]);
        world.services.kept.replace(Some(kept));
        world.app.says_yes.set(true);
        let live = world.session.live.clone();
        let desk = desk(&world, &live).await;
        desk.tell(heard("look in the mail", false));
        let job = desk.delegate("look in the mail").unwrap();
        sleep(Duration::from_secs(1)).await;
        desk.tell(heard(says, false));
        assert!(job.adds.unwrap()("delete the old drafts"));
        assert!(job.ended.await.starts_with("done: Both."));
        assert_eq!(world.app.values("confirm.request", "summary").len(), asks, "{says}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn hands_a_job_to_the_planner() {
    let (world, live) = world(json!({}), config());
    let desk = desk(&world, &live).await;
    let job = desk.delegate("tidy up").unwrap();
    assert!(job.adds.is_none(), "it reads nothing while it works");
    assert_eq!(
        job.ended.await,
        "done: did it (they have read that: reply SILENT, unless there is more to do for them)"
    );
    assert_eq!(world.app.heard("task.updated").last().unwrap()["origin"], "model");
    assert_eq!(world.place.board.ending(job.task), Some(Ending::Done));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_handed_over_ends_with_a_stop_or_with_the_conversation() {
    let reply = Reply {
        before_first: Duration::from_secs(60),
        ..Reply::from("done\n")
    };
    for says_stop in [true, false] {
        let world = World::with(json!({}), ScriptedModel::new([reply.clone()]), config());
        let live = world.session.live.clone();
        let desk = desk(&world, &live).await;
        let job = desk.delegate("wait").unwrap();
        sleep(Duration::from_secs(1)).await;
        match says_stop {
            true => {
                desk.stop().await;
                assert!(job.ended.await.starts_with("stopped"));
            }
            false => drop(job),
        }
        sleep(Duration::from_millis(1)).await;
        assert!(!world.place.floor.is_busy());
        let rests = if says_stop { "Paused" } else { "Listening" };
        assert_eq!(world.app.labels().last().unwrap(), rests);
        assert_eq!(world.app.heard("task.updated").last().unwrap()["state"], "stopped");
    }
}

/// The app drops the line of the job when it hears that nothing acts, and
/// not before.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_makes_room_for_what_they_ask_for_now() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let desk = desk(&world, &live).await;
    world.app.takes.set(Duration::from_secs(9));
    let job = desk.delegate("look in the mail").unwrap();
    sleep(Duration::from_secs(1)).await;
    assert!(desk.take_turn().is_none(), "it is in the middle of a line");
    assert_eq!(desk.make_room().await, None, "the end of the job tells it");
    let turn = desk.take_turn().unwrap();
    assert!(turn.act("press cmd+t").await.unwrap().ran());
    drop(turn);
    assert_eq!(
        job.ended.await,
        "stopped: the user asked for something else. Hand over what is left of it, unless they no longer want it."
    );
    sleep(Duration::from_millis(1)).await;
    let told = |(kind, data): (String, Value)| match &*kind {
        "computer.commands" => Some(data["cmds"][0]["line"].clone()),
        "computer.label.updated" => Some(data["label"].clone()),
        _ => None,
    };
    let told: Vec<_> = world.app.events().into_iter().filter_map(told).collect();
    assert_eq!(
        told,
        [
            "Thinking",
            "Working",
            "press tab",
            "Listening",
            "Working",
            "press cmd+t",
            "Listening"
        ]
    );
    let task = world.app.heard("task.updated").pop().unwrap();
    assert_eq!(
        (&task["state"], &task["notes"]),
        (&json!("stopped"), &json!(["the user asked for something else"]))
    );
}

/// Nobody can hand it over again before that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_that_a_typed_request_stopped_tells_it_when_that_is_done() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let desk = desk(&world, &live).await;
    world.app.takes.set(Duration::from_secs(9));
    let mut job = desk.delegate("look in the mail").unwrap();
    sleep(Duration::from_secs(1)).await;
    world.say("input.text.append", json!({"text": "next tab"})).await;
    // The app has let go of the line of the job by then.
    sleep(Duration::from_secs(9)).await;
    assert_eq!(world.app.lines(), ["press tab", "press control+tab"]);
    assert_eq!((&mut job.ended).now_or_never(), None);
    assert!(job.ended.await.starts_with("stopped: the user asked"));
    assert!(!world.place.floor.is_busy());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_that_waits_for_a_yes_makes_room_too() {
    let lines = ScriptedModel::new(["press cmd+delete\ndone \"did it\"\n"]);
    let world = World::with(json!({"mode": "drive"}), lines, judged_by_words());
    let live = world.session.live.clone();
    let desk = desk(&world, &live).await;
    let job = desk.delegate("look at the drafts").unwrap();
    sleep(Duration::from_secs(1)).await;
    let asked = desk.question();
    assert!(asked.is_some());
    desk.make_room().await;
    assert_eq!(desk.question(), None);
    desk.answer("yes", asked.as_ref());
    assert!(job.ended.await.starts_with("stopped: the user asked"));
    assert!(desk.take_turn().is_some() && world.app.lines().is_empty());
    sleep(Duration::from_millis(1)).await;
    // The app takes its question away when it hears that nothing waits.
    assert_eq!(world.app.labels(), ["Thinking", "Waiting for you", "Listening"]);
}

/// Whoever carried it out has nobody to hand it over again to.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_conversation_hears_of_a_typed_request_that_made_room() {
    let typed = "Their request \"look in the mail\" ended: stopped: the user asked for something else. \
                 Hand over what is left of it, unless they no longer want it.";
    for (origin, told) in [
        (Origin::User, Some(typed)),
        // Another program asks how its task ended.
        (Origin::Model, None),
    ] {
        let (world, live) = world(json!({"mode": "drive"}), config());
        let desk = desk(&world, &live).await;
        world.app.takes.set(Duration::from_secs(9));
        let wanted = Wanted::new("look in the mail", origin);
        world.session.planning.start(wanted).unwrap();
        sleep(Duration::from_secs(1)).await;
        assert_eq!(desk.make_room().await.as_deref(), told);
        assert!(world.place.board.current().is_none());
        assert_eq!(desk.make_room().await, None, "nothing acts any more");
    }
}

/// The user goes on talking, so what was to come next does not.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_works_any_more_when_a_job_stopped_for_nothing() {
    let (world, live) = world(json!({"mode": "drive"}), config());
    let desk = desk(&world, &live).await;
    world.app.takes.set(Duration::from_secs(9));
    let _job = desk.delegate("look in the mail").unwrap();
    sleep(Duration::from_secs(1)).await;
    assert!(desk.make_room().now_or_never().is_none());
    sleep(Duration::from_secs(9)).await;
    assert!(!world.place.floor.is_busy());
    assert_eq!(world.app.labels(), ["Thinking", "Working", "Listening"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn asks_what_is_on_the_screen_only_an_app_that_can_tell() {
    for (asked, asks) in [(json!({}), 0), (json!({"capabilities": ["ax.query"]}), 1)] {
        let (world, live) = world(asked, config());
        let desk = desk(&world, &live).await;
        assert!(desk.elements().await.is_none(), "this app never answers");
        assert_eq!(world.app.heard("ax.query").len(), asks);
    }
}
