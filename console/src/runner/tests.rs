//! The whole program with its real brain, on a screen that is none.

use std::cell::RefCell;

use super::*;
use crate::backend::{Capture, Deed, Frame};
use crate::fakes::FakeHandles;
use crate::places::Place;
use crate::privacy::{AxNode, CapturePlan, WindowInfo};
use crate::safety::{UserEvent, UserEventKind};
use crate::testing::{Computer, Script, env};

const APP: TargetBinding = TargetBinding { pid: 42, start_time: 7 };

thread_local! {
    /// The screen the program opened, if it did.
    static SCREEN: RefCell<Option<FakeHandles>> = const { RefCell::new(None) };
    /// After so many looks at what they do, the user presses Esc twice.
    static PATIENCE: RefCell<Option<u32>> = const { RefCell::new(None) };
}

const SYSTEM: System = System {
    name: "dardo-test",
    platform: Platform::Windows,
    words: |_| Words {
        how_to_stop: "Esc twice, but not while you type a password.",
        ..Words::USUAL
    },
    open,
};

fn open(args: &Args) -> Result<Opened, String> {
    let target = args.private.as_ref().map(|_| APP);
    let (backends, screen) = fakes::backends(target);
    let element = |role: &str, title: &str, rect| AxNode {
        role: role.into(),
        title: Some(title.into()),
        enabled: true,
        owner: target,
        rect,
        ..AxNode::default()
    };
    *screen.tree.borrow_mut() = vec![
        element("button", "Search", [600, 300, 80, 30]),
        element("field", "Message", [540, 340, 200, 40]),
        element("button", "Pay now", [600, 420, 80, 30]),
        element("button", "Delete", [600, 460, 80, 30]),
    ];
    SCREEN.set(Some(screen));
    Ok(Opened {
        backends,
        target,
        user: Box::new(|| {
            let is_enough = PATIENCE.with_borrow_mut(|left| match left {
                Some(0) => left.take().is_some(),
                Some(looks) => {
                    *looks -= 1;
                    false
                }
                None => false,
            });
            let escape = |t| UserEvent {
                kind: UserEventKind::KeyDown { escape: true },
                tag: 0,
                t,
            };
            Ok(match is_enough {
                true => vec![escape(1.0), escape(1.2)],
                false => vec![],
            })
        }),
    })
}

fn screen<T>(look: impl FnOnce(&FakeHandles) -> T) -> Option<T> {
    SCREEN.with_borrow(|screen| screen.as_ref().map(look))
}

#[test]
fn it_does_what_the_user_asks_for_and_ends() {
    let computer = Computer::new(&["say \"On it\"\nclick 640 360\ndone \"All set\""]);
    let mut user = Script::new([]);
    let given = ["--yes", "--mode", "dry-run", "--text", "try it"];
    assert_eq!(computer.run(&SYSTEM, &given, &mut user), Ok(()));
    let told: Vec<&str> = user.told.iter().map(String::as_str).collect();
    assert_eq!(
        told,
        [
            "While it works, Dardo looks at your whole screen. Nothing leaves this computer.",
            "Of several screens it only sees the main one.",
            "Esc twice, but not while you type a password.",
            "This is a dry run: it tells what it would do, and does not click or type.",
            "Thinking…",
            "On it",
            "click 640 360",
            "All set",
        ]
    );
    assert!(user.asked.is_empty());
    assert_eq!(screen(|screen| screen.posted.borrow().len()), Some(0));
}

/// Whoever is not told would pick another window, or leave the mouse out.
#[test]
fn what_their_desktop_is_going_to_ask_is_told_where_it_does() {
    const ASKS: System = System {
        words: |_| Words {
            which_window: Some("Pick the window."),
            to_allow: Some("Allow the mouse."),
            ..Words::USUAL
        },
        ..SYSTEM
    };
    let told = |given: &[&str]| {
        let mut user = Script::new(["n"]);
        assert!(Computer::new(&[]).run(&ASKS, given, &mut user).is_err());
        user.told.split_off(1)
    };
    let (which, stops) = (Words::USUAL.which_screen, Words::USUAL.how_to_stop);
    let uses = "It uses your mouse and keyboard. Leave them to it while it works.";
    assert_eq!(told(&["--text", "try it"]), [which, uses, "Allow the mouse.", stops]);
    let one = ["--private", "Notes", "--text", "try it"];
    assert_eq!(told(&one), ["Pick the window.", uses, "Allow the mouse.", stops]);
    let looks = ["--private", "Notes", "--mode", "dry-run", "--text", "try it"];
    assert_eq!(told(&looks), ["Pick the window.", stops]);
}

#[test]
fn as_it_starts_it_uses_their_mouse_and_keyboard_once_they_agreed() {
    let computer = Computer::new(&[]);
    let zoom = ["--text", "zoom in"];
    let mut user = Script::new(["n"]);
    assert!(computer.run(&SYSTEM, &zoom, &mut user).is_err());
    assert_eq!(
        user.told[2],
        "It uses your mouse and keyboard. Leave them to it while it works."
    );
    assert_eq!(user.asked, ["Do you agree? [y/N]"]);
    assert!(screen(|_| ()).is_none());

    assert_eq!(computer.run(&SYSTEM, &zoom, &mut Script::new(["y"])), Ok(()));
    let modes = screen(|screen| screen.posted.borrow().iter().map(|(mode, _)| *mode).collect::<Vec<_>>());
    assert_eq!(modes, Some(vec![Mode::Drive; 4]));
}

/// Without a model, as on the Mac.
#[test]
fn what_they_name_opens_or_they_read_why_not() {
    let mut user = Script::new(["open notes", "abre mail", "open sound settings", "open photoshop"]);
    let done = Computer::new(&[]).run(&SYSTEM, &["--yes"], &mut user);
    assert_eq!(done, Ok(()));
    let name = |place: &Place| match place {
        Place::App(app) | Place::Page(app) => app.name().to_owned(),
        other => format!("{other:?}"),
    };
    let started = screen(|screen| screen.desk.borrow().started.iter().map(name).collect::<Vec<_>>());
    assert_eq!(started.unwrap(), ["Notes", "Mail", "Sound"], "{:?}", user.told);
    let told = |words: &str| user.told.iter().any(|told| told.contains(words));
    assert!(
        told("“open photoshop” did not run: no app, folder or file by that name"),
        "{:?}",
        user.told
    );
    let first = ["Thinking…", "open \"notes\"", "Done"].map(String::from);
    assert!(user.told.windows(3).any(|three| three == first), "{:?}", user.told);
}

#[test]
fn the_screen_stays_closed_until_the_user_agrees() {
    let computer = Computer::new(&["done \"All set\""]);
    let text = ["--mode", "dry-run", "--text", "try it"];
    for answer in [Some("n"), None] {
        let mut user = Script::new(answer);
        assert!(computer.run(&SYSTEM, &text, &mut user).is_err());
        assert_eq!(user.asked, ["Do you agree? [y/N]"]);
        assert!(screen(|_| ()).is_none());
    }
    assert_eq!(computer.run(&SYSTEM, &text, &mut Script::new(["y"])), Ok(()));
    let mut user = Script::new([]);
    assert_eq!(computer.run(&SYSTEM, &text, &mut user), Ok(()));
    assert!(user.asked.is_empty());
}

#[test]
fn whoever_names_no_model_is_asked_about_the_first_that_works() {
    let home = tempfile::tempdir().unwrap();
    let env = env(home.path(), &[("OPENAI_API_KEY", "x")]);
    let args = Args::read(&["--text", "try it"].map(String::from)).unwrap();
    let mut user = Script::new(["n"]);
    assert!(run(&SYSTEM, args, &env, &mut user).is_err());
    assert_eq!(
        user.told[1],
        "While it works, Dardo sends your whole screen and what you ask for to OpenAI. If a password can be read \
         there, it may be sent too."
    );
    assert_eq!(user.asked, ["Do you agree? [y/N]"]);
    assert!(screen(|_| ()).is_none());
}

#[test]
fn a_made_up_screen_needs_no_yes_and_no_system() {
    let computer = Computer::new(&["done \"All set\""]);
    let mut user = Script::new([]);
    assert_eq!(
        computer.run(&SYSTEM, &["--fake", "--text", "try it"], &mut user),
        Ok(())
    );
    assert!(user.asked.is_empty() && screen(|_| ()).is_none());
    assert!(!computer.home.path().join(".dardo/client-consent.json").exists());
}

/// As long as the program runs: it has no settings of its own to keep it in.
#[test]
fn a_word_is_what_they_said_that_it_stands_for() {
    let computer = Computer::new(&["done \"All set\""]);
    let mut user = Script::new(["When I say briefing, read me the news", "briefing"]);
    assert_eq!(computer.run(&SYSTEM, &["--fake"], &mut user), Ok(()));
    let told = ["Got it. Say **“briefing”** any time.", "Done", "Thinking…", "All set"];
    assert!(user.told.ends_with(&told.map(String::from)), "{:?}", user.told);
}

#[test]
fn it_asks_time_after_time() {
    let computer = Computer::new(&["done \"All set\""]);
    let mut user = Script::new(["", "one", "two"]);
    assert_eq!(computer.run(&SYSTEM, &["--fake"], &mut user), Ok(()));
    assert_eq!(user.asked.len(), 4);
    let told = ["Thinking…", "All set", "Thinking…", "All set"];
    assert!(user.told.ends_with(&told.map(String::from)), "{:?}", user.told);

    let nobody = computer.run(&SYSTEM, &["--fake"], &mut Script::new([]));
    assert!(nobody.unwrap_err().contains("--text"));
}

/// The agent would look for something on the screen to leave.
#[test]
fn whoever_types_exit_has_left() {
    for leaves in ["exit", "Quit", " salir "] {
        let mut user = Script::new([leaves, "zoom in"]);
        assert_eq!(Computer::new(&[]).run(&SYSTEM, &["--yes"], &mut user), Ok(()));
        assert_eq!(user.asked.len(), 1, "{leaves:?}: {:?}", user.told);
    }
}

#[test]
fn what_was_refused_is_told_and_the_next_one_is_asked_for() {
    let computer = Computer::new(&[]);
    let without_key = ["--fake", "--provider", "openai"];
    let mut user = Script::new(["one", "two"]);
    assert_eq!(computer.run(&SYSTEM, &without_key, &mut user), Ok(()));
    let refused = |words: &&String| words.contains("No key for OpenAI");
    assert_eq!(user.told.iter().filter(refused).count(), 2);

    let alone = [&without_key[..], &["--text", "one"]].concat();
    assert!(
        computer
            .run(&SYSTEM, &alone, &mut user)
            .unwrap_err()
            .contains("No key for OpenAI")
    );
}

#[test]
fn in_the_background_it_acts_in_one_app() {
    let computer = Computer::new(&["type #2 \"hello\"\npress #1\nwait 1", "done \"Searched\""]);
    let mut user = Script::new([]);
    let given = [
        "--yes",
        "--mode",
        "background",
        "--private",
        "Notes",
        "--text",
        "search",
    ];
    // A model that plays a script cannot look whether it is true.
    assert_eq!(
        computer.run(&SYSTEM, &given, &mut user),
        Err("Not verified: Searched".into())
    );
    let acted = screen(|screen| screen.acted.borrow().clone()).unwrap();
    let hello = Deed::Type("hello".into());
    assert_eq!(acted, [("Message".into(), hello), ("Search".into(), Deed::Press)]);
    assert!(
        user.told[0].contains("the windows of Notes and nothing else"),
        "{:?}",
        user.told
    );
    // Which of several screens it is does not matter then.
    assert_eq!(user.told[1], "Esc twice, but not while you type a password.");
    assert!(user.told.contains(&"press #1 (Search)".into()), "{:?}", user.told);
}

/// What was pressed in the app, and what stood in the terminal.
fn pressed(line: &str, user: &mut Script) -> Vec<String> {
    let computer = Computer::new(&[line, "done \"That is all\""]);
    let given = ["--yes", "--mode", "background", "--private", "Notes", "--text", "look"];
    // Whether it is true is another matter.
    let _ = computer.run(&SYSTEM, &given, user);
    let acted = screen(|screen| screen.acted.borrow().clone()).unwrap();
    acted.into_iter().map(|(name, _)| name).collect()
}

#[test]
fn what_needs_a_yes_is_asked_for_in_the_terminal() {
    for (reply, does) in [("yes, pay", &["Pay now"][..]), ("no", &[])] {
        let mut user = Script::new([]).replying([reply]);
        assert_eq!(pressed("press #3", &mut user), does);
        assert_eq!(user.shown, ["Make the payment? Say “yes, pay” or no:"], "{reply}");
        assert!(user.asked.is_empty());
    }
    // Nobody is there: it is not done, and they read why.
    let mut nobody = Script::new([]);
    assert!(pressed("press #3", &mut nobody).is_empty());
    assert!(nobody.told.concat().contains("nobody is here"), "{:?}", nobody.told);
}

#[test]
fn what_they_did_not_ask_for_is_announced_and_stops_with_a_word() {
    for (reply, does) in [("ok", &["Delete"][..]), ("no", &[])] {
        let mut user = Script::new([]).replying([reply]);
        assert_eq!(pressed("press #4", &mut user), does);
        assert_eq!(user.shown, ["Delete it in 5 s. Type no to stop it."]);
    }
}

/// The agent may have written it, before it had another window in front.
#[test]
fn what_waited_in_the_terminal_is_no_answer_and_no_request() {
    let mut user = Script::new([]).replying(["no"]);
    user.waiting = ["yes".into(), "yes".into()].into();
    assert!(pressed("press #3", &mut user).is_empty());

    // Nor a command of the shell that Dardo was started from.
    let computer = Computer::new(&[]);
    for given in [&["--yes", "--text", "zoom in"][..], &["--text", "zoom in"]] {
        let mut user = Script::new([]);
        user.waiting = ["rm notes".into()].into();
        let _ = computer.run(&SYSTEM, given, &mut user);
        assert!(user.waiting.is_empty(), "{given:?}");
    }

    let mut user = Script::new(["zoom in"]);
    user.waiting = ["zoom out".into()].into();
    assert_eq!(computer.run(&SYSTEM, &["--yes"], &mut user), Ok(()));
    let told = |line: &str| user.told.iter().any(|words| words == line);
    assert!(told("press control+=") && !told("press control+-"), "{:?}", user.told);
}

#[test]
fn what_did_not_work_comes_with_what_was_tried() {
    let error = |tried: Option<Vec<String>>| ErrorEvent {
        code: "failed".into(),
        message: "It is gone.".into(),
        speech_fallback: None,
        tried,
    };
    let tried = vec!["Open it: no".into(), "Look for it".into()];
    let note = || Some("It is gone.".into());
    assert_eq!(
        what_went_wrong(error(Some(tried)), note()),
        "It is gone.\n  x Open it: no\n  x Look for it"
    );
    assert_eq!(what_went_wrong(error(None), None), "It is gone.");
}

#[test]
fn escape_twice_ends_the_task_and_not_the_program() {
    let computer = Computer::new(&["wait 9000"]);
    PATIENCE.set(Some(10));
    let mut user = Script::new(["one", "zoom in"]);
    assert_eq!(
        computer.run(&SYSTEM, &["--yes", "--mode", "dry-run"], &mut user),
        Ok(())
    );
    let stopped = user.told.iter().position(|words| words == "Stopped");
    // On this system, with Ctrl.
    let zoomed = user.told.iter().position(|words| words == "press control+=");
    assert!(stopped.is_some() && stopped < zoomed, "{:?}", user.told);
}

/// The first Esc may be enough, and then the second is typed into the next
/// request.
#[test]
fn a_key_that_is_no_letter_is_in_no_request() {
    let mut user = Script::new(["\u{1b}zoom in", "\u{1b}"]);
    let computer = Computer::new(&[]);
    assert_eq!(computer.run(&SYSTEM, &["--yes"], &mut user), Ok(()));
    assert!(user.told.contains(&"press control+=".into()), "{:?}", user.told);
}

#[test]
fn an_app_is_shown_where_its_window_is() {
    let args = |line: &[&str]| Args::read(&line.iter().map(|word| word.to_string()).collect::<Vec<_>>()).unwrap();
    let whole = args(&[]);
    let opened = open(&whole).unwrap();
    assert_eq!(scope(&whole, &opened), Ok(CaptureScope::FullScreen { display: 1 }));

    let app = args(&["--private", "Notes"]);
    let mut opened = open(&app).unwrap();
    let on = |display| CaptureScope::Private {
        display,
        binding: APP,
        name: "Notes".into(),
    };
    // The only one, whether it has a window there or not.
    assert_eq!(scope(&app, &opened), Ok(on(1)));

    struct Two(Vec<WindowInfo>);
    impl Capture for Two {
        fn displays(&self) -> Vec<[f64; 4]> {
            vec![[0.0, 0.0, 100.0, 100.0], [100.0, 0.0, 100.0, 100.0]]
        }
        fn windows(&self) -> Vec<WindowInfo> {
            self.0.clone()
        }
        fn grab(&mut self, _: u32, _: &CapturePlan) -> Result<Option<Frame>, String> {
            Err("nobody looks".into())
        }
    }
    let window = WindowInfo {
        owner: APP,
        rect: [150.0, 10.0, 20.0, 20.0],
        on_screen: true,
    };
    opened.backends.capture = Box::new(Two(vec![window]));
    assert_eq!(scope(&app, &opened), Ok(on(2)));
    opened.backends.capture = Box::new(Two(vec![]));
    assert!(scope(&app, &opened).unwrap_err().contains("window of Notes"));
}
