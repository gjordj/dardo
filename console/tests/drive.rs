//! The whole program as it starts: with the real brain, with the mouse and the
//! keyboard of the user, on a screen that is none. The model is a Claude Code of the
//! test's own, which writes what a test says.

use std::cell::RefCell;

use dardo_console::args::Args;
use dardo_console::fakes::{self, FAKE_TERMINAL, FakeHandles};
use dardo_console::plan::{Button, PlannedEvent};
use dardo_console::privacy::{AxNode, TargetBinding};
use dardo_console::runner::{Opened, System, Words};
use dardo_console::testing::{Home, Script};
use dardo_protocol::Mode;
use dardo_protocol::brain::Platform;

thread_local! {
    /// The screen the program opened last.
    static SCREEN: RefCell<Option<FakeHandles>> = const { RefCell::new(None) };
}

const SYSTEM: System = System {
    name: "dardo-test",
    platform: Platform::Linux,
    words: |_| Words::USUAL,
    open,
};

/// The app that `--private` names.
const APP: TargetBinding = TargetBinding { pid: 42, start_time: 7 };

/// A mail with four buttons.
fn open(args: &Args) -> Result<Opened, String> {
    let target = args.private.is_some().then_some(APP);
    let (backends, screen) = fakes::backends(target);
    let button = |(top, title): (i64, &str)| AxNode {
        role: "button".into(),
        title: Some(title.into()),
        enabled: true,
        owner: target,
        rect: [600, top, 80, 30],
        ..AxNode::default()
    };
    let buttons = [(300, "Send"), (340, "Delete"), (380, "Pay now"), (420, "Search")];
    *screen.tree.borrow_mut() = buttons.map(button).into();
    SCREEN.set(Some(screen));
    Ok(Opened {
        backends,
        target,
        user: Box::new(|| Ok(vec![])),
    })
}

const SEND: &str = "click 640 315";
const DELETE: &str = "click 640 355";
const PAY: &str = "click 640 395";
const SEARCH: &str = "click 640 435";
/// Where the system knows of nothing.
const SOMEWHERE: &str = "click 100 100";

/// The model writes this line for what the user asked for: how often the mouse was
/// pressed, and what stood in the terminal for them.
fn clicks(asked: &str, line: &str, reply: &str) -> (usize, Vec<String>) {
    let home = Home::new(
        env!("CARGO_BIN_EXE_dardo-console-fixture-claude"),
        &[line, "done \"That is all\""],
    );
    let mut user = Script::new([]).replying([reply]);
    // Whether it is true is another matter.
    let _ = home.does(&SYSTEM, asked, &mut user);
    let is_press = |event: &PlannedEvent| matches!(event, PlannedEvent::MouseDown { .. });
    let presses = SCREEN.with_borrow(|screen| {
        let posted = screen.as_ref().expect("a screen that was opened").posted.borrow();
        posted.iter().filter(|(_, event)| is_press(event)).count()
    });
    (presses, user.shown)
}

/// What goes out to the one app that they share, when the model would write this
/// line.
fn with_one_app(asked: &str, line: &str) -> Vec<PlannedEvent> {
    let home = Home::new(
        env!("CARGO_BIN_EXE_dardo-console-fixture-claude"),
        &[line, "done \"That is all\""],
    );
    let (told, end) = home.run(&SYSTEM, Mode::Drive, &["--private", "Mail", "--text", asked]);
    assert_eq!(end, Ok(()), "{told:?}");
    SCREEN.with_borrow(|screen| {
        let posted = screen.as_ref().expect("a screen that was opened").posted.borrow();
        posted.iter().map(|(_, event)| event.clone()).collect()
    })
}

/// From the words to the click. It goes where a model would click, and no model has
/// a part in it.
#[test]
fn with_one_app_the_name_of_a_button_is_enough() {
    // The brain waits 0.3 s for the list, and a busy computer can take longer.
    let by_its_name = (0..3)
        .map(|_| with_one_app("press Search", "done \"Nobody had to ask me\""))
        .find(|clicks| !clicks.is_empty());
    assert_eq!(by_its_name, Some(with_one_app("look for the mail from Ana", SEARCH)));
}

#[test]
fn what_they_said_not_to_do_waits_for_their_yes() {
    let asked = "Write to Ana, but do not send it yet";
    for (reply, presses) in [("no", 0), ("yes", 1)] {
        assert_eq!(
            clicks(asked, SEND, reply),
            (presses, vec!["Send it? yes or no:".into()]),
            "{reply}"
        );
    }
}

#[test]
fn what_they_did_not_ask_for_is_announced_and_money_waits() {
    let asked = "look for the mail from Ana";
    let delete = "Delete it in 5 s. Type no to stop it.";
    assert_eq!(clicks(asked, DELETE, "no"), (0, vec![delete.into()]));
    assert_eq!(clicks(asked, DELETE, "ok"), (1, vec![delete.into()]));
    assert_eq!(
        clicks(asked, PAY, "no"),
        (0, vec!["Make the payment? Say “yes, pay” or no:".into()])
    );
    assert_eq!(clicks(asked, SEARCH, "no"), (1, vec![]));
}

/// "Send it" is a yes to Send, and to nothing else.
#[test]
fn what_they_asked_for_goes_without_a_word_and_nothing_with_it() {
    let asked = "send Bob the report";
    assert_eq!(clicks(asked, SEND, "no"), (1, vec![]));
    assert_eq!(
        clicks(asked, DELETE, "no"),
        (0, vec!["Delete it in 5 s. Type no to stop it.".into()])
    );
    // It may be any of them.
    assert_eq!(
        clicks(asked, SOMEWHERE, "no"),
        (
            0,
            vec!["Press something that may send in 5 s. Type no to stop it.".into()]
        )
    );
}

/// Somebody writes in an editor, and the terminal is behind it. A page to read has
/// the same role, and of this one the system says that a text goes into it.
fn open_beside_an_editor(args: &Args) -> Result<Opened, String> {
    const EDITOR: u64 = 7;
    let opened = open(args)?;
    SCREEN.with_borrow(|screen| {
        let screen = screen.as_ref().expect("a screen that was opened");
        *screen.focus.borrow_mut() = Some(AxNode {
            role: "document".into(),
            title: Some("Text Editor".into()),
            enabled: true,
            rect: [0, 0, 500, 700],
            takes_text: Some(true),
            ..AxNode::default()
        });
        let mut desk = screen.desk.borrow_mut();
        desk.terminal = Some(FAKE_TERMINAL);
        desk.shows(EDITOR, "editor", "A note");
        desk.windows.as_mut().expect("windows").front = Some(EDITOR);
    });
    Ok(opened)
}

/// They are asked about the text, and the model writes no line twice.
#[test]
fn what_comes_after_a_text_of_many_lines_is_done_too() {
    let system = System {
        open: open_beside_an_editor,
        platform: Platform::Windows,
        ..SYSTEM
    };
    let lines = format!("type \"One\\nTwo\"\npress ctrl+s\n{SEARCH}");
    let home = Home::new(
        env!("CARGO_BIN_EXE_dardo-console-fixture-claude"),
        &[&lines, "DONE Written."],
    );
    let mut user = Script::new([]).replying(["ok"]);
    let end = home.does(&system, "try it", &mut user);
    assert_eq!((end, user.shown.len()), (Ok(()), 1), "{:?}", user.told);
    let posted = SCREEN.with_borrow(|screen| screen.as_ref().expect("a screen that was opened").posted.take());
    for done in [
        PlannedEvent::Unicode {
            text: "One\nTwo".into(),
        },
        PlannedEvent::KeyDown { key: "s" },
        PlannedEvent::MouseDown { button: Button::Left },
    ] {
        let is_done = posted.iter().any(|(_, event)| *event == done);
        assert!(is_done, "{done:?} is missing: {:?}", home.heard());
    }
}
