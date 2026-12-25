//! The user types what they want.

use std::fs;
use std::rc::Rc;
use std::slice;
use std::sync::Arc;

use dardo::Installed;
use dardo_app::testing::home;
use dardo_app::{Rehearsal, Settings, Wish};
use dardo_hands::{Opening, Place, Takeover, To};
use dardo_http::testing::{Answer, StubServer};
use dardo_kernel::config::SpokenShortcut;
use dardo_kernel::testing::Reply;
use dardo_protocol::Mode;
use dardo_protocol::brain::End;
use dardo_stage::Touch;
use dardo_stage::testing::Read;
use dardo_system::testing::FakeElement;
use dardo_system::{Attribute, Point, Rect};
use serde_json::json;

use super::world::World;
use super::{App, CHAT, EDITOR, SCREEN, TERMINAL, diary, done, now};
use crate::brains::Brains;

const MODEL: &str = "vllm:editor";
const CLAUDE_CODE: &str = "claude-code:m";

/// It is ready, an editor with this button is in front, and a model of theirs answers with `replies`.
async fn world<const N: usize>(settings: Settings, button: &str, replies: [&str; N]) -> World {
    World::new(settings, button, replies.map(Reply::from)).await
}

/// The same with the models as the program has them, and on the clock of this Mac: nobody else can wait for a server.
async fn as_installed(settings: Settings, server: &StubServer) -> App {
    let theirs = home(&[
        ("DARDO_VLLM_BASE_URL", &server.url("/v1")),
        // No test fetches a speech model.
        ("DARDO_STT", "off"),
    ]);
    let brains = Rc::new(Brains::new(theirs.1.clone(), Rc::new(Installed)));
    App::start(settings, "New note", brains, theirs).await
}

/// It works in the editor only, and nobody talks to it.
fn in_editor(mode: Mode, model: &str) -> Settings {
    Settings {
        model: Some(model.into()),
        mode,
        drive: true,
        only_app: Some("Editor".into()),
        live: false,
        ..Settings::default()
    }
}

fn reply(lines: &str) -> Answer {
    let piece = json!({"choices": [{"delta": {"content": lines}}]});
    let body = format!("data: {piece}\n\ndata: [DONE]\n\n");
    Answer::ok(body).header("content-type", "text/event-stream")
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_demo_shows_what_it_would_do_and_does_nothing() {
    let world = world(in_editor(Mode::Drive, "fake:demo"), "New note", []).await;
    world.wishes.send(Wish::Rehearse("show me".into())).unwrap();
    world.until(|view| view.rehearsal == Some(Rehearsal::Done)).await;
    assert_eq!(world.clicks(), [(Point::new(201.0, 101.0), To::Nowhere)]);
}

/// Over a server of theirs. All the others have a model that answers in memory.
#[tokio::test(flavor = "local")]
async fn it_clicks_where_the_model_says() {
    let server = StubServer::start([reply("click 40 20\ndone \"It is there.\"\n")]);
    let app = as_installed(in_editor(Mode::Drive, MODEL), &server).await;
    app.wishes.send(Wish::Ask("I want to write something".into())).unwrap();
    let view = app.until(|view| !view.orders.is_empty()).await;
    assert_eq!(app.clicks(), [(Point::new(81.0, 41.0), To::System)]);
    let order = &view.orders[0];
    assert_eq!(
        (&*order.said, done(order)),
        ("I want to write something", vec!["click 40 20", "done (12 letters)"])
    );
    let no_model_checks_it_here = Some("Not verified: (12 letters)");
    assert_eq!(order.why.as_deref(), no_model_checks_it_here);
}

/// It comes up with the last line, and Claude Code wrote with that line that it is
/// done.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_an_app_asks_at_the_very_end_is_told() {
    let replies = [
        "click 40 20\nDONE It is saved.\n",
        "DONE It asks whether to replace the file.\n",
    ];
    let world = world(in_editor(Mode::Drive, CLAUDE_CODE), "New note", replies).await;
    let desk = world.mac.desk.clone();
    world.mac.sent.after(2, move || {
        let element = |role| FakeElement::new(role).of(EDITOR);
        let sheet = element("AXSheet").around(&[element("AXStaticText").holding("Replace the file?")]);
        let window = Attribute::Element(element("AXWindow").placed(SCREEN).around(&[sheet]));
        desk.describe(EDITOR, element("AXApplication").with("AXFocusedWindow", window));
    });
    world.types("I want to write something");
    let told = |read: &Read| read.bubble.as_deref() == Some("It asks whether to replace the file.");
    world.sees(told).await;
    assert_eq!(world.clicks().len(), 1, "it does nothing twice");
    assert!(world.model.prompt(1).contains("Replace the file?"));
}

/// The app reads no key.
#[tokio::test(flavor = "local")]
async fn a_model_that_needs_a_key_is_said_with_what_to_do() {
    let server = StubServer::start([]);
    let app = as_installed(in_editor(Mode::Drive, "openai:gpt-6-luna"), &server).await;
    let view = app.until(|view| view.problem.is_some()).await;
    let notice = view.problem.unwrap().notice;
    assert_eq!(notice.short, "OpenAI is not ready");
    let what = "OpenAI needs an API key, and this app uses none: name another model in ~/.config/dardo/config.toml.";
    assert_eq!(notice.full, what);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_that_matters_happens_without_their_yes() {
    let in_editor = || Settings {
        ask_first: true,
        ..in_editor(Mode::Drive, MODEL)
    };
    let on_the_screen = || Settings {
        only_app: None,
        ..in_editor()
    };
    for (settings, yes) in [
        (in_editor(), false),
        (in_editor(), true),
        (on_the_screen(), false),
        (on_the_screen(), true),
    ] {
        let replies = ["click 40 20\ndone \"It is gone.\"\n", "done \"Nothing was done.\"\n"];
        let world = world(settings, "Delete account", replies).await;
        world.types("I do not want this any more");
        world.is_asked().await;
        assert_eq!(world.clicks(), []);
        world.touches.send(if yes { Touch::Yes } else { Touch::No }).unwrap();
        world.ends(1).await;
        assert_eq!(world.clicks().len(), usize::from(yes));
    }
}

/// Theirs, or of the model, or of the screen.
#[tokio::test(flavor = "local", start_paused = true)]
async fn no_word_of_it_all_is_in_the_diary() {
    let settings = Settings {
        ask_first: true,
        ..in_editor(Mode::Drive, MODEL)
    };
    let replies = ["click 40 20\ntype \"aubergine\"\ndone \"Your bassoon arrives tomorrow.\"\n"];
    let world = world(settings, "Delete cinnamon", replies).await;
    world.types("Buy dulcimer strings online");
    world.is_asked().await;
    world.touches.send(Touch::Yes).unwrap();
    world.ends(1).await;
    let diary = fs::read_to_string(diary(&world.home)).unwrap().to_lowercase();
    let happened = [
        "version 1.2.3 starts",
        "thinks",
        "asks before it goes on",
        "it may go on",
        "works",
        "error: unverified",
    ];
    for told in happened {
        assert!(diary.contains(told), "{told}: {diary}");
    }
    let said = "aubergine your bassoon arrives tomorrow delete cinnamon buy dulcimer strings online editor";
    for word in said.split(' ') {
        assert!(!diary.contains(word), "{word}: {diary}");
    }
}

/// And without `ask_first` they see it coming, and have a moment to stop it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_did_not_ask_for_happens_unless_they_stop_it() {
    for stops in [false, true] {
        let settings = Settings {
            countdown: 1,
            ..in_editor(Mode::Drive, MODEL)
        };
        let replies = ["click 40 20\ndone \"It is gone.\"\n", "done \"Nothing was done.\"\n"];
        let world = world(settings, "Delete account", replies).await;
        world.types("I do not want this any more");
        world.is_told().await;
        assert_eq!(world.clicks(), []);
        if stops {
            world.mac.touch(Takeover::Escape);
        }
        world.ends(1).await;
        assert_eq!(world.clicks().len(), usize::from(!stops));
    }
}

/// What they sent waits in Claude Code, which compacts its conversation: no
/// key hurries that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_text_that_waits_in_a_terminal_is_never_said_to_be_sent() {
    let line = "─".repeat(40);
    let shown = format!(
        "❯ Does it build?\n  ⎿  Queued · ctrl+x ctrl+s to send now\n✽ Compacting conversation… (4s)\n{line}\n❯ \n{line}"
    );
    for words in ["y envía", "envíalo", "send it"] {
        let settings = Settings {
            only_app: None,
            countdown: 1,
            ..in_editor(Mode::Drive, MODEL)
        };
        let replies = [
            "press ctrl+x\npress ctrl+s\ndone \"Enviado.\"\n",
            "done \"Está en la cola.\"\n",
        ];
        let world = world(settings, "New note", replies).await;
        let field = FakeElement::new("AXTextArea").of(TERMINAL);
        let field = field.with("AXValue", Attribute::Text(shown.clone()));
        let terminal = FakeElement::new("AXApplication").of(TERMINAL);
        let terminal = terminal.with("AXFocusedUIElement", Attribute::Element(field));
        world.mac.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
        world.mac.desk.describe(TERMINAL, terminal);
        world.types(words);
        let view = world.ends(1).await;
        assert_eq!(world.mac.sent.sent(), [], "{words}");
        assert_eq!(done(&view.orders[0]), ["done (16 letters)"], "{words}: it waits");
    }
}

/// What is open is known by then, so nobody has to look for it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_tab_comes_up_by_its_name_and_no_model_is_asked() {
    let settings = Settings {
        only_app: None,
        ..in_editor(Mode::Drive, MODEL)
    };
    for words in ["Vete a Dardo", "vale, vete a la tab de dardo", "go to Dardo", "dos"] {
        let world = world(settings.clone(), "New note", []).await;
        let tabs =
            ["◑ audio", "✳ dardo"].map(|name| FakeElement::new("AXRadioButton").titled(name).doing(&["AXPress"]));
        let second = Arc::downgrade(&tabs[1]);
        let shows = move || {
            let tab = second.upgrade().unwrap();
            let is_on = !tab.done().is_empty();
            tab.with("AXValue", Attribute::Flag(is_on));
        };
        let bar = FakeElement::new("AXTabGroup").around(&tabs).meanwhile(shows);
        let window = FakeElement::new("AXWindow")
            .titled("audio")
            .around(&[bar])
            .taking(&["AXMain"])
            .doing(&["AXRaise"]);
        let terminal = FakeElement::new("AXApplication").of(TERMINAL);
        let terminal = terminal.with("AXWindows", Attribute::Elements(vec![window.clone()]));
        world.mac.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
        world
            .mac
            .desk
            .describe(TERMINAL, terminal.with("AXMainWindow", Attribute::Element(window)));
        world.types(words);
        let view = world.ends(1).await;
        let order = &view.orders[0];
        assert_eq!(order.ended, End::Done, "{words}: {order:?}");
        assert_eq!(tabs[1].done(), ["AXPress"], "{words}");
        assert_eq!(world.mac.sent.sent(), [], "no key and no mouse");
    }
}

/// The brain hears it, and the app has it in their settings from then on.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_word_of_theirs_opens_what_they_said_and_no_model_is_asked() {
    let settings = Settings {
        only_app: None,
        ..in_editor(Mode::Drive, MODEL)
    };
    let world = world(settings, "New note", []).await;
    let (desk, workspace) = (world.mac.desk.clone(), &world.mac.workspace);
    let chat = Place::App("/Applications/Chat.app".into());
    workspace.knows("chat", chat.clone());
    workspace.opens_in(CHAT, "Chat");
    workspace.then(move || desk.open_app(CHAT, "Chat", "org.example.chat"));
    world.types("Cuando diga equipo, abre Chat.");
    world.ends(1).await;
    let view = world.until(|view| !view.settings.shortcuts.is_empty()).await;
    let team = SpokenShortcut {
        says: "equipo".into(),
        means: "abre Chat".into(),
    };
    assert_eq!((&*view.settings.shortcuts, workspace.opened()), (&[team][..], vec![]));
    world.types("Equipo.");
    let view = world.until(|view| view.orders.len() == 2).await;
    let order = view.orders.iter().find(|order| order.said == "Equipo.").unwrap();
    assert_eq!(
        (order.ended, done(order)),
        (End::Done, vec!["open \"Chat\""]),
        "{order:?}"
    );
    assert_eq!(workspace.opened(), [(Opening::Place(chat), true)]);
    assert_eq!(world.model.turns(), 0);
}

/// The app has it in their settings, and with those the program begins again.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_have_to_do_is_there_the_next_day() {
    let replies = ["task \"Buy milk\"\nDONE It is on your list."];
    let today = world(in_editor(Mode::Drive, CLAUDE_CODE), "New note", replies).await;
    today.types("I have to buy milk");
    let view = today.until(|view| !view.settings.to_do.is_empty()).await;
    assert_eq!(view.settings.to_do, ["Buy milk"]);
    let kept = Settings {
        to_do: view.settings.to_do.clone(),
        ..in_editor(Mode::Drive, CLAUDE_CODE)
    };
    let tomorrow = world(kept, "New note", ["tasks", "untask \"milk\"\nDONE"]).await;
    tomorrow.types("what do I have to do? I have the milk");
    let view = tomorrow.until(|view| view.settings.to_do.is_empty()).await;
    assert!(tomorrow.model.prompt(1).contains("On their list:\n1. Buy milk"));
    assert_eq!(view.orders.len(), 1);
}

/// The app has it in a file of theirs, which it gives to every brain.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_want_remembered_is_in_a_file_of_theirs_and_the_next_request_knows_it() {
    let replies = [
        "remember \"My terminal is Ghostty\"\nDONE Noted: your terminal is Ghostty.",
        "DONE Your terminal is Ghostty.",
    ];
    let world = world(in_editor(Mode::Drive, CLAUDE_CODE), "New note", replies).await;
    world.types("Remember that my terminal is Ghostty");
    let file = world.home.path().join("app/memory.json");
    let is_kept = || fs::read_to_string(&file).is_ok_and(|kept| kept.contains("\"My terminal is Ghostty\""));
    world.comes(is_kept).await;
    world.ends(1).await;
    world.types("What do you remember of me?");
    world.ends(2).await;
    let told = world.model.prompt(1);
    assert!(told.contains("\n- My terminal is Ghostty\n"), "{told}");
}

/// Everything stops, and then the button of the app says no.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_says_cancel_sees_the_question_of_an_app_go() {
    let settings = Settings {
        only_app: None,
        ..in_editor(Mode::Drive, MODEL)
    };
    let world = world(settings, "New note", []).await;
    let [end, no] = ["Terminate", "Cancel"].map(|name| FakeElement::new("AXButton").titled(name).doing(&["AXPress"]));
    let question = FakeElement::new("AXSheet").around(&[end.clone(), no.clone()]);
    let window = FakeElement::new("AXWindow")
        .titled("audio")
        .around(slice::from_ref(&question));
    let goes = move || {
        if !no.done().is_empty() {
            question.forget();
        }
    };
    let terminal = FakeElement::new("AXApplication")
        .of(TERMINAL)
        .with("AXFocusedWindow", Attribute::Element(window))
        .meanwhile(goes);
    world.mac.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
    world.mac.desk.describe(TERMINAL, terminal);
    world.types("Cancela.");
    let view = world.ends(1).await;
    let order = &view.orders[0];
    assert_eq!((order.ended, done(order)), (End::Done, vec!["cancel any"]), "{order:?}");
    assert_eq!(end.done(), [""; 0]);
    assert_eq!(world.mac.sent.sent(), [], "no key and no mouse");
}

/// It was typed into the settings once, and the agent said that it was sent.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_dictate_goes_where_they_write_or_a_model_finds_the_place() {
    let us = std::process::id() as i32;
    let finds_it = ["open \"Terminal\"\ntype \"hello\"\npress return\ndone \"It is sent.\"\n"];
    for (focused, needs_a_model) in [("AXWindow", true), ("AXTextField", false)] {
        let settings = Settings {
            only_app: None,
            ..in_editor(Mode::Drive, MODEL)
        };
        let world = world(settings, "New note", finds_it).await;
        world.brings(TERMINAL, "Terminal", "com.apple.Terminal", "AXTextArea");
        world.brings(us, "Dardo", "org.example.dardo", focused);
        let (desk, sent, workspace) = (world.mac.desk.clone(), world.mac.sent.clone(), &world.mac.workspace);
        workspace.knows(
            "terminal",
            Place::App("/System/Applications/Utilities/Terminal.app".into()),
        );
        workspace.opens_in(TERMINAL, "Terminal");
        workspace.then(move || {
            assert_eq!(sent.sent(), [], "nothing before it is there");
            desk.open_window(9, TERMINAL, SCREEN);
            desk.bring_forward(TERMINAL);
        });
        world.types("Write hello and send it.");
        world.ends(1).await;
        assert_eq!(world.keys(), ["hello", "return"], "{focused}");
        assert_eq!(!world.mac.workspace.opened().is_empty(), needs_a_model, "{focused}");
        assert_eq!(world.model.turns() > 0, needs_a_model, "{focused}");
    }
}

/// A page can tell the agent to turn its checks off. Only the user does that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_in_dardo_changes_unless_they_said_so_or_say_yes() {
    let us = std::process::id() as i32;
    let check = "Ask me before it sends, deletes or closes";
    let says_so = format!("In Dardo, turn off {check}");
    for (words, yes) in [
        ("What is new on this page?", Some(false)),
        ("What is new on this page?", Some(true)),
        (&*says_so, None),
    ] {
        let settings = Settings {
            only_app: None,
            ..in_editor(Mode::Drive, MODEL)
        };
        let replies = ["click 40 20\ndone \"It is off.\"\n", "done \"Nothing was done.\"\n"];
        let world = world(settings, "New note", replies).await;
        world.brings(us, "Dardo", "org.example.dardo", "AXWindow");
        let element = |role| FakeElement::new(role).of(us);
        let switch = element("AXCheckBox")
            .titled(check)
            .placed(Rect::new(40.0, 30.0, 80.0, 20.0));
        let switch = switch.with("AXValue", Attribute::Number(1.0));
        let window = element("AXWindow").titled("Settings").placed(SCREEN).around(&[switch]);
        world
            .mac
            .desk
            .describe(us, element("AXApplication").placed(SCREEN).around(&[window]));
        world.types(words);
        if let Some(yes) = yes {
            world.is_asked().await;
            let asked = world.scene.borrow().read(now()).asks.unwrap();
            assert!(asked.starts_with("Turn off “Ask me before it sends"), "{asked}");
            assert_eq!(world.clicks(), []);
            world.touches.send(if yes { Touch::Yes } else { Touch::No }).unwrap();
        }
        world.ends(1).await;
        assert_eq!(world.clicks().len(), usize::from(yes != Some(false)), "{words}");
    }
}

/// Its history asks whether to delete it all.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_cancel_is_for_what_dardo_itself_asks_while_it_is_in_front() {
    let us = std::process::id() as i32;
    for (in_front, goes) in [(us, true), (EDITOR, false)] {
        let settings = Settings {
            only_app: None,
            ..in_editor(Mode::Drive, MODEL)
        };
        let world = world(settings, "New note", []).await;
        world.brings(us, "Dardo", "org.example.dardo", "AXWindow");
        world.mac.workspace.asks();
        world.mac.desk.bring_forward(in_front);
        world.types("cancel");
        let view = world.ends(1).await;
        assert_eq!(world.mac.workspace.is_asking(), !goes, "{:?}", view.orders);
        assert_eq!(view.orders[0].ended, End::Done, "a stop is all they wanted");
        assert_eq!(world.mac.sent.sent(), []);
        assert_eq!(world.model.turns(), 0);
        assert_eq!(world.scene.borrow().read(now()).asks, None);
    }
}

/// The word was for that alone, and what its history asks stays.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_cancel_is_for_the_companion_while_that_asks_or_counts_down() {
    let us = std::process::id() as i32;
    for ask_first in [true, false] {
        let settings = Settings {
            ask_first,
            only_app: None,
            countdown: *Settings::COUNTDOWN.end(),
            ..in_editor(Mode::Drive, MODEL)
        };
        let replies = ["click 40 20\ndone \"It is gone.\"\n"];
        let world = world(settings, "Delete account", replies).await;
        world.types("I do not want this any more");
        match ask_first {
            true => world.is_asked().await,
            false => world.is_told().await,
        }
        world.brings(us, "Dardo", "org.example.dardo", "AXWindow");
        world.mac.workspace.asks();
        world.types("cancel");
        world.ends(1).await;
        world.types("undo");
        let view = world
            .until(|view| view.orders.iter().any(|order| order.said == "undo"))
            .await;
        assert!(
            view.orders.iter().all(|order| order.said != "cancel"),
            "{:?}",
            view.orders
        );
        assert!(world.mac.workspace.is_asking());
        assert_eq!(world.clicks(), []);
    }
}

/// The first one worked in the editor. Then the user goes on in a chat.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_next_task_begins_in_the_app_in_front() {
    let settings = Settings {
        only_app: None,
        ..in_editor(Mode::Background, MODEL)
    };
    let replies = ["click 40 20\ndone \"It is there.\"\n"];
    let world = world(settings, "New note", replies).await;
    world.types("I want to write something");
    world.ends(1).await;
    world.mac.desk.open_app(CHAT, "Chat", "org.example.chat");
    world.mac.sent.sent();
    world.types("undo");
    world.until(|view| view.orders.len() == 2).await;
    let sent = world.mac.sent.sent();
    assert!(
        !sent.is_empty() && sent.iter().all(|(_, to)| *to == To::Process(CHAT)),
        "{sent:?}"
    );
}
