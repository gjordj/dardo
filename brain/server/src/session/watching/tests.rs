//! What the user hears of a tab that they want watched, and what is typed there.

use dardo_kernel::testing::ScriptedModel;
use dardo_language::Written;
use dardo_language::writing::as_typed;
use dardo_text::tongue::Tongue;
use serde_json::{Value, json};
use tokio::time::sleep;

use super::*;
use crate::session::live::testing as live;
use crate::session::testing::{World, judged_by_words, named};

const RUNS: &str = "Watch the API tab and tell it to run the tests";

/// The user has the terminal in front. Nobody can think: a model that was asked would fail the test.
fn world(mode: &str) -> World {
    let terms = json!({"mode": mode, "capabilities": ["ax.watch", "ax.focus", "countdown"]});
    let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
    let mut field = named("AXTextArea", "Terminal content area");
    field["app"] = json!("com.mitchellh.ghostty");
    world.app.focused.replace(Some(field));
    let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Ghostty"});
    let state = serde_json::from_value(state).unwrap();
    world.place.client.reported.update(0.0, state);
    world
}

impl World {
    async fn is_told(&self, words: &str) {
        self.say("input.text.append", json!({"text": words})).await;
        sleep(Duration::from_millis(100)).await;
    }

    fn stands(&self, stands: Stands) {
        self.app.tab.borrow_mut().stands = stands;
    }

    fn says(&self) -> Vec<String> {
        self.app.values("say", "text")
    }

    /// What they heard since the first of these.
    fn says_after(&self, first: usize) -> Vec<String> {
        self.says().split_off(first)
    }

    fn is_watched(&self) -> bool {
        !self.place.watches.names().is_empty()
    }
}

fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_hear_once_that_it_is_done_and_no_model_and_no_picture_is_asked_for() {
    let world = world("drive");
    world.stands(Stands::Working);
    world.is_told("Tell me when the second tab is done.").await;
    let starts = &world.app.heard("ax.query")[0]["watch"];
    assert_eq!(starts["starts"], "tab 2");
    assert_eq!(world.says(), ["I'm watching “api”, and tell you when it is done."]);
    sleep(seconds(3 * 3600)).await;
    assert_eq!(world.says().len(), 1, "for hours");
    assert!(!world.place.floor.is_busy());
    world.stands(Stands::Done);
    sleep(seconds(30)).await;
    assert_eq!(world.says_after(1), ["“api” is done."]);
    assert!(!world.is_watched());
    assert_eq!(world.app.lines(), [""; 0]);
    let ends = world.app.heard("ax.query").pop().unwrap();
    assert_eq!(ends["watch"], json!({"id": "w_1", "ends": true}));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn as_long_as_something_moves_there_nobody_hears_of_it() {
    for stands in [Stands::Done, Stands::Asks, Stands::Failed] {
        let world = world("drive");
        world.stands(stands);
        world.app.tab.borrow_mut().changed = Some(true);
        world.is_told("Watch this session").await;
        sleep(seconds(600)).await;
        assert_eq!(world.says().len(), 1, "{stands:?}");
        world.app.tab.borrow_mut().changed = None;
        sleep(seconds(6)).await;
        assert_eq!(world.says().len(), 2, "{stands:?}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_question_is_told_once_and_it_goes_on_being_watched() {
    let world = world("background");
    world.stands(Stands::Asks);
    world.is_told(RUNS).await;
    sleep(seconds(60)).await;
    assert_eq!(world.says_after(1), ["“api” asks you something."]);
    assert_eq!(world.app.lines(), [""; 0], "it is theirs to answer");
    // They answer, and the next one comes.
    world.app.tab.borrow_mut().changed = Some(true);
    sleep(seconds(6)).await;
    world.app.tab.borrow_mut().changed = None;
    sleep(seconds(60)).await;
    assert_eq!(world.says_after(2), ["“api” asks you something."]);
    assert!(world.is_watched());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_error_and_a_closed_tab_end_it_and_nothing_is_typed() {
    for (stands, told) in [
        (Stands::Failed, "“api” has stopped with an error."),
        (Stands::Gone, "“api” has closed, or I can't read it any more."),
    ] {
        let world = world("drive");
        world.is_told(RUNS).await;
        world.stands(stands);
        sleep(seconds(60)).await;
        assert_eq!(world.says_after(1), [told]);
        assert!(!world.is_watched() && world.app.lines().is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_app_that_does_not_answer_is_only_busy() {
    let world = world("drive");
    world.is_told("Watch this tab").await;
    world.app.tab.borrow_mut().is_busy = true;
    sleep(seconds(600)).await;
    assert_eq!(world.says().len(), 1);
    world.app.tab.borrow_mut().is_busy = false;
    world.stands(Stands::Done);
    sleep(seconds(10)).await;
    assert_eq!(world.says_after(1), ["“api” is done."]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_said_to_tell_it_is_typed_there_once() {
    for mode in ["drive", "background"] {
        let world = world(mode);
        world.is_told(RUNS).await;
        sleep(seconds(60)).await;
        assert!(world.app.lines().is_empty());
        world.stands(Stands::Done);
        sleep(seconds(600)).await;
        let lines = ["tab \"✳ api\"", "type \"run the tests\"", "press return"];
        assert_eq!(world.app.lines(), lines, "{mode}");
        assert_eq!(world.says_after(1), ["“api” is done, and I told it what you said."]);
        assert!(!world.is_watched() && !world.place.floor.is_busy());
        assert_eq!(
            world.app.heard("confirm.request"),
            [Value::Null; 0],
            "they asked for it"
        );
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_waits_until_nobody_else_acts() {
    let world = world("drive");
    world.is_told(RUNS).await;
    let turn = world.place.floor.take().unwrap();
    world.stands(Stands::Done);
    sleep(seconds(60)).await;
    assert!(world.app.lines().is_empty() && world.says().len() == 1);
    // By then it may ask something.
    world.stands(Stands::Asks);
    drop(turn);
    sleep(seconds(60)).await;
    assert!(world.app.lines().is_empty());
    assert_eq!(world.says_after(1), ["“api” asks you something."]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_is_sent_where_it_was_not_meant_to_go() {
    // Another tab of that name came up, or they had begun to write something there.
    for (has_keys, holds, lines, why) in [
        (false, true, &["tab \"✳ api\""][..], "I could not get to its tab"),
        (
            true,
            false,
            &["tab \"✳ api\"", "type \"run the tests\""],
            "there was something in its box already, so it is typed there and not sent",
        ),
    ] {
        let world = world("drive");
        world.is_told(RUNS).await;
        {
            let mut tab = world.app.tab.borrow_mut();
            (tab.has_keys, tab.holds, tab.stands) = (has_keys, holds, Stands::Done);
        }
        sleep(seconds(60)).await;
        assert_eq!(world.app.lines(), lines);
        let told = format!("“api” is done, but I did not tell it the rest: {why}.");
        assert_eq!(world.says_after(1), [told]);
    }
}

/// Whoever wants to be asked before anything is sent is asked here, too.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_gate_is_the_same_as_for_what_they_say_to_send() {
    let terms = json!({"mode": "drive", "capabilities": ["ax.watch", "countdown"], "sends": false});
    let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
    world.is_told(RUNS).await;
    world.stands(Stands::Done);
    sleep(seconds(20)).await;
    assert_eq!(world.app.heard("confirm.request").len(), 1);
    assert_eq!(world.app.lines(), ["tab \"✳ api\"", "type \"run the tests\""]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_can_ask_what_is_watched_and_end_it() {
    let world = world("drive");
    world.is_told("What are you watching?").await;
    world.is_told("Watch this tab").await;
    world.app.tab.borrow_mut().name = "✳ web".into();
    world.is_told("Watch the second tab").await;
    // The same one again.
    world.app.tab.borrow_mut().id = Some("w_1");
    world.app.tab.borrow_mut().name = "api".into();
    world.is_told("Watch the API tab").await;
    world.is_told("What are you watching?").await;
    world.is_told("Stop watching the web tab").await;
    world.is_told("Stop watching").await;
    let watching = |name: &str| format!("I'm watching {name}, and tell you when it is done.");
    assert_eq!(
        world.says(),
        [
            "I'm not watching anything.".into(),
            watching("“api”"),
            watching("“web”"),
            watching("“api”"),
            "I'm watching “web” and “api”.".into(),
            "I no longer watch “web”.".into(),
            "I no longer watch “api”.".into(),
        ]
    );
    world.stands(Stands::Done);
    sleep(seconds(60)).await;
    assert_eq!(world.says().len(), 7);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_stop_esc_and_mute_end_it_and_their_mouse_does_not() {
    let nack = |scope: &str| json!({"scope": scope, "cmd_ids": [], "released": []});
    for (kind, data, ends) in [
        ("input.text.append", json!({"text": "stop"}), true),
        ("computer.input.nack", nack("escape"), true),
        ("watch.stop", json!({}), true),
        ("computer.input.nack", nack("user_input"), false),
        ("live.stop", json!({}), false),
    ] {
        let world = world("drive");
        world.is_told(RUNS).await;
        world.say(kind, data).await;
        sleep(seconds(1)).await;
        assert_eq!(world.is_watched(), !ends, "{kind}");
        let told = world.says_after(1);
        assert_eq!(told, ["I no longer watch “api”."][usize::from(!ends)..], "{kind}");
        world.stands(Stands::Done);
        sleep(seconds(60)).await;
        assert_eq!(world.app.lines().is_empty(), ends, "{kind}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_hear_why_a_tab_cannot_be_watched() {
    let world = world("drive");
    world.app.tab.borrow_mut().unwatched = Some("no_tab: Ghostty has 2 tabs");
    world.is_told("Watch tab 5").await;
    let told = world.app.values("error", "message");
    assert_eq!(told, ["“Watch tab 5” did not run: there are only 2 tabs"]);
    assert!(!world.is_watched());
}

/// Whoever reads another language can ask for it in English.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_hear_of_it_in_their_language() {
    for (tongue, told) in [
        (
            Tongue::ONLY_SPANISH,
            [
                "Vigilo «api», y te aviso cuando termine.",
                "«api» ha terminado, y le he dicho lo que querías.",
            ],
        ),
        (
            Tongue::reading(Some("de"), &[]),
            [
                "Ich beobachte „api“ und sage dir Bescheid, wenn es fertig ist.",
                "„api“ ist fertig, und ich habe dort weitergegeben, was du gesagt hast.",
            ],
        ),
    ] {
        let config = judged_by_words();
        let app_says = config.tongue.clone();
        let terms = json!({"mode": "drive", "capabilities": ["ax.watch", "countdown"]});
        let world = World::with(terms, ScriptedModel::new([""; 0]), config);
        world.is_told(RUNS).await;
        // What they chose in the settings meanwhile counts, too.
        *app_says.lock() = tongue;
        world.is_told(RUNS).await;
        world.stands(Stands::Done);
        sleep(seconds(60)).await;
        assert!(
            told.iter().all(|told| world.says().contains(&(*told).into())),
            "{:?}",
            world.says()
        );
    }
}

#[test]
fn a_name_and_a_reason_are_in_the_sentence_of_every_language() {
    for texts in Written::all().map(Written::texts) {
        let told = |text: String| as_typed(&text);
        for text in [
            told(texts.watching.begins(&called("✳ api", texts))),
            told(no_longer(&["api".into()], texts)),
            told(list(&["api".into(), "web".into()], texts)),
            told(how_it_stands("api", Stands::Asks, texts)),
            told(told_it("api", Err("no_tab".into()), texts)),
        ] {
            assert!(text.contains(&told(called("api", texts))), "{text}");
        }
        let nobody = told(how_it_stands("✳", Stands::Done, texts));
        assert!(nobody.contains(texts.watching.unnamed), "{nobody}");
        let why = told(told_it("api", Err("no_tab".into()), texts));
        assert!(why.contains(texts.not_done.no_such_tab), "{why}");
    }
}

/// "It" is a download there, and an app that cannot watch has nothing to do with this.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_no_terminal_is_for_a_model() {
    let world = world("drive");
    assert!(Order::read("Tell me when it is done", &world.place).is_some());
    let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Safari"});
    let state = serde_json::from_value(state).unwrap();
    world.place.client.reported.update(1.0, state);
    assert!(Order::read("Tell me when it is done", &world.place).is_none());
    assert!(Order::read("Tell me when the second tab is done", &world.place).is_some());
    for terms in [
        json!({"mode": "drive"}),
        json!({"mode": "guide", "capabilities": ["ax.watch"]}),
    ] {
        let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
        assert!(Order::read("Tell me when the second tab is done", &world.place).is_none());
    }
}

/// While they talk, whoever acts goes on, and nobody has to take the turn for it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_can_say_it_in_a_conversation() {
    let terms = json!({"mode": "drive", "capabilities": ["ax.watch"]});
    let (world, live) = live::world(terms, live::config());
    let desk = live::desk(&world, &live).await;
    let turn = world.place.floor.take().unwrap();
    let order = desk.order("Tell me when the second tab is done.").unwrap();
    assert!(!order.is_harmless && !order.acts, "they may go on: and tell it to ...");
    let came = order.run.await;
    assert!(matches!(came, dardo_live::Ordered::Done(_)), "{came:?}");
    world.stands(Stands::Asks);
    sleep(seconds(10)).await;
    assert_eq!(world.says_after(1), ["“api” asks you something."]);
    drop(turn);
    desk.stop().await;
    sleep(seconds(1)).await;
    assert_eq!(world.says_after(2), ["I no longer watch “api”."]);
}

/// What another program wants sent waits for their yes, whatever it is sent to.
#[tokio::test(flavor = "local", start_paused = true)]
async fn another_program_can_ask_for_it_and_sends_nothing_without_their_yes() {
    let world = world("drive");
    let request = json!({"op": "do", "who": "Codex", "request": RUNS});
    let came = world
        .session
        .call(serde_json::from_value(request).unwrap(), &|_| {})
        .await;
    let came = came.unwrap();
    assert_eq!(came["state"], "done");
    assert!(world.is_watched());
    world.stands(Stands::Done);
    sleep(seconds(30)).await;
    assert_eq!(
        world.app.heard("confirm.request").len(),
        1,
        "{:?} {:?}",
        world.app.lines(),
        world.says()
    );
    assert!(!world.app.lines().contains(&"press return".into()));
    sleep(seconds(200)).await;
    assert!(!world.app.lines().contains(&"press return".into()), "nobody answered");
}
