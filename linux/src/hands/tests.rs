use dardo_console::plan::{Mapping, plan};
use dardo_lines::testing::line;

use super::fake::{ES, Fake, RU, SHIFT, State, US, Window, keyboard};
use super::*;

/// Of the three windows, by where they are: the editor from 0 on, another app
/// from 100 on, and the terminal that Dardo runs in from 200 on.
const EDITOR: u32 = 1;
const OTHER: u32 = 2;
const TERMINAL: u32 = 3;
const SHELL: u32 = 30;

const MILLISECOND: Duration = Duration::from_millis(1);

fn desk() -> Fake {
    let window = |left, pid| Window {
        area: [left, 0, 100, 100],
        pid,
        is_a_terminal: pid == 13,
        read: String::new(),
    };
    let desk = Fake::default();
    desk.0.replace(State {
        keyboard: keyboard([US, ""]),
        front: EDITOR,
        windows: [
            (EDITOR, window(0, 11)),
            (OTHER, window(100, 12)),
            (TERMINAL, window(200, 13)),
        ]
        .into(),
        started_by: Some(vec![SHELL, 13]),
        comes_after: MILLISECOND,
        ..State::default()
    });
    desk
}

fn hands(desk: &Fake) -> Hands<Fake> {
    Hands::new(desk.clone()).unwrap()
}

fn post_to(hands: &mut Hands<Fake>, target: Option<u32>, text: &str) -> Result<(), String> {
    let picture = Mapping {
        region: [0.0, 0.0, 300.0, 100.0],
        frame: [300, 100],
    };
    let target = target.map(|pid| TargetBinding { pid, start_time: 1 });
    let events = plan(&line(text), Some(&picture), &hands.held()).unwrap();
    hands.post(&events, Mode::Drive, target)
}

fn post(hands: &mut Hands<Fake>, text: &str) -> Result<(), String> {
    post_to(hands, None, text)
}

fn code<T>(done: &Result<T, String>) -> Option<NotDone> {
    done.as_ref().err().and_then(|why| NotDone::of(why))
}

#[test]
fn a_text_arrives_as_it_was_written_whatever_the_keyboard_is() {
    let text = "Hola, tú. ¿Año 2? 13 € @ 😀";
    let ru = Locks { layout: 1, caps: false };
    let caps = Locks { layout: 0, caps: true };
    for (layouts, locks) in [
        ([US, ""], Locks::default()),
        ([ES, ""], caps),
        ([US, RU], ru),
        ([RU, US], Locks { layout: 1, caps: true }),
    ] {
        let desk = desk();
        desk.0.borrow_mut().keyboard = keyboard(layouts);
        desk.0.borrow_mut().locks = locks;
        let mut hands = hands(&desk);
        assert_eq!(post(&mut hands, &format!("type \"{text}\\n\"")), Ok(()));
        assert_eq!(desk.text(EDITOR), format!("{text}\n"), "{layouts:?}");
        // And the keyboard is the user's again, once the task is over.
        assert_eq!(desk.0.borrow().locks, locks);
        assert_eq!(hands.let_go(), Ok(vec![]));
        assert_eq!(desk.0.borrow().keyboard, keyboard(layouts));
        // The next one gets its own keys, of the three that are free.
        assert_eq!(post(&mut hands, "type \"€ñ😀\""), Ok(()));
        assert_eq!(desk.text(EDITOR), format!("{text}\n€ñ😀"), "{layouts:?}");
    }
}

#[test]
fn a_shortcut_does_not_depend_on_the_layout() {
    let desk = desk();
    desk.0.borrow_mut().keyboard = keyboard([US, RU]);
    desk.0.borrow_mut().locks.layout = 1;
    assert_eq!(post(&mut hands(&desk), "press control+a"), Ok(()));
    assert_eq!(desk.text(EDITOR), "a");
}

#[test]
fn what_the_agent_holds_is_not_the_users_and_goes_up_again() {
    let desk = desk();
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "hold control"), Ok(()));
    assert_eq!(post(&mut hands, "press a"), Ok(()));
    assert_eq!(post(&mut hands, "hold mouse"), Ok(()));
    assert_eq!(hands.held(), ["control", "mouse_left"]);
    // The user presses Shift, too: that is for them.
    desk.0.borrow_mut().down.push(SHIFT);
    let why = post(&mut hands, "press b");
    assert_eq!(code(&why), Some(NotDone::BadCommand));
    assert_eq!(desk.0.borrow().down, [SHIFT]);
    assert!(desk.0.borrow().buttons.is_empty() && hands.held().is_empty());
    assert_eq!(desk.text(EDITOR), "a");
}

#[test]
fn shift_stays_down_for_whoever_holds_it() {
    let desk = desk();
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "hold shift"), Ok(()));
    assert_eq!(post(&mut hands, "type \"AB\""), Ok(()));
    assert_eq!(desk.0.borrow().down, [SHIFT]);
    assert_eq!(desk.text(EDITOR), "AB");
}

#[test]
fn a_held_key_goes_up_as_it_went_down() {
    let desk = desk();
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "hold a"), Ok(()));
    desk.0.borrow_mut().keyboard = keyboard([RU, ""]);
    assert_eq!(post(&mut hands, "press 1"), Ok(()));
    assert_eq!(hands.release_all(), Ok(vec!["a".into()]));
    assert!(desk.0.borrow().down.is_empty());
}

#[test]
fn a_drag_goes_in_steps_and_back_if_the_user_takes_over() {
    let desk = desk();
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "drag 10 10 90 50"), Ok(()));
    let path = desk.0.borrow_mut().path.split_off(1);
    assert_eq!(path.len(), STEPS as usize);
    assert_eq!((path[0], path[7]), ((20, 15), (90, 50)));

    let soon = desk.0.borrow().clock + STEP * 3;
    desk.0.borrow_mut().user.push(soon);
    assert_eq!(code(&post(&mut hands, "drag 10 10 90 50")), Some(NotDone::Interrupted));
    assert_eq!(desk.0.borrow().pointer, (10, 10), "it drops nothing");
    assert!(desk.0.borrow().buttons.is_empty());
}

#[test]
fn a_text_ends_when_the_user_or_another_window_comes_in_between() {
    let text = "type \"abcdefghilmnopqrstuyz\"";
    for (user, comes, why) in [
        (vec![BETWEEN_CHARACTERS * 4], vec![], NotDone::Interrupted),
        (vec![], vec![(BETWEEN_CHARACTERS * 4, OTHER)], NotDone::OffTargetWindow),
    ] {
        let desk = desk();
        desk.0.borrow_mut().user = user;
        desk.0.borrow_mut().comes = comes;
        let mut hands = hands(&desk);
        assert_eq!(code(&post(&mut hands, text)), Some(why));
        assert_eq!(desk.text(EDITOR), "abcd");
        assert_eq!(desk.text(OTHER), "");
        assert!(desk.0.borrow().down.is_empty());
    }
}

#[test]
fn keys_wait_for_the_window_that_was_clicked() {
    let desk = desk();
    desk.0.borrow_mut().comes_after = SETTLES / 2;
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "click 110 10"), Ok(()));
    assert_eq!(post(&mut hands, "press a"), Ok(()));
    // One key after another goes at once, but a text waits for what they open.
    let before = desk.0.borrow().clock;
    assert_eq!(post(&mut hands, "press b"), Ok(()));
    assert_eq!(desk.0.borrow().clock, before);
    assert_eq!(post(&mut hands, "type \"c\""), Ok(()));
    assert_eq!(desk.0.borrow().clock, before + SETTLES);
    assert_eq!((desk.text(EDITOR), desk.text(OTHER)), ("".into(), "abc".into()));
}

#[test]
fn keys_wait_for_a_window_manager_that_is_busy() {
    let desk = desk();
    desk.0.borrow_mut().manager_is_busy = SETTLES * 3;
    let mut hands = hands(&desk);
    assert_eq!(post(&mut hands, "click 110 10"), Ok(()));
    assert_eq!(post(&mut hands, "press a"), Ok(()));
    assert_eq!((desk.text(EDITOR), desk.text(OTHER)), ("".into(), "a".into()));
}

#[test]
fn in_private_mode_nothing_reaches_another_app() {
    let desk = desk();
    let mut hands = hands(&desk);
    for line in ["click 110 10", "scroll 110 10 down", "drag 10 10 110 10"] {
        assert_eq!(
            post_to(&mut hands, Some(11), line),
            Err("off_target_window".into()),
            "{line}"
        );
    }
    for line in ["click 10 10", "type \"a\"", "press b"] {
        assert_eq!(post_to(&mut hands, Some(11), line), Ok(()), "{line}");
    }
    desk.0.borrow_mut().front = OTHER;
    for line in ["type \"a\"", "press b"] {
        assert_eq!(
            code(&post_to(&mut hands, Some(11), line)),
            Some(NotDone::OffTargetWindow)
        );
    }
    assert_eq!((desk.text(EDITOR), desk.text(OTHER)), ("ab".into(), "".into()));
    assert_eq!(desk.0.borrow().clicks, [(1, (10, 10))]);
}

#[test]
fn a_mode_without_hands_has_none() {
    let desk = desk();
    let events = [PlannedEvent::Unicode { text: "a".into() }];
    let done = hands(&desk).post(&events, Mode::Background, None);
    assert_eq!(code(&done), Some(NotDone::NotInBackground));
}

/// With this window in front: which of a click there, a text and a key alone do
/// not go out. The words say why.
fn refused(desk: &Fake, hands: &mut Hands<Fake>, window: u32) -> Vec<&'static str> {
    let place = (window - 1) * 100 + 10;
    let there = [
        format!("click {place} 10"),
        "type \"yes\"".into(),
        "press return".into(),
    ];
    desk.0.borrow_mut().front = window;
    let lines = ["click", "type", "press"].into_iter().zip(there);
    let refused = lines.filter(|(_, line)| match post(hands, line) {
        Ok(()) => false,
        Err(why) => {
            let words = if line.starts_with("click") { NO_CLICKS } else { NO_KEYS };
            assert_eq!(why, format!("off_target_window: {words}"));
            true
        }
    });
    refused.map(|(name, _)| name).collect()
}

const ALL: [&str; 3] = ["click", "type", "press"];

#[test]
fn nothing_goes_to_the_terminal_that_dardo_runs_in() {
    let desk = desk();
    let mut hands = hands(&desk);
    assert_eq!(refused(&desk, &mut hands, TERMINAL), ALL);
    assert_eq!(
        code(&post(&mut hands, "drag 10 10 210 10")),
        Some(NotDone::OffTargetWindow)
    );
    assert!(desk.0.borrow().clicks.is_empty() && desk.text(TERMINAL).is_empty());
    // To look further up in it does no harm.
    assert_eq!(post(&mut hands, "scroll 210 10 up"), Ok(()));
    assert_eq!(refused(&desk, &mut hands, EDITOR), [""; 0]);
}

#[test]
fn a_shortcut_of_the_desktop_leads_out_of_the_own_terminal() {
    let desk = desk();
    desk.0.borrow_mut().front = TERMINAL;
    let mut hands = hands(&desk);
    for line in ["press control", "press cmd", "press option+a", "press volumeup"] {
        assert_eq!(post(&mut hands, line), Ok(()), "{line}");
    }
    for line in ["press control+a", "press shift+a", "press escape"] {
        assert_eq!(code(&post(&mut hands, line)), Some(NotDone::OffTargetWindow), "{line}");
    }
    // With one that is held it is a shortcut, too, and without it no more.
    assert_eq!(post(&mut hands, "hold option"), Ok(()));
    assert_eq!(post(&mut hands, "press tab"), Ok(()));
    assert_eq!(post(&mut hands, "release option"), Ok(()));
    assert_eq!(code(&post(&mut hands, "press tab")), Some(NotDone::OffTargetWindow));
}

#[test]
fn another_terminal_is_an_app_like_any_other() {
    let desk = desk();
    desk.0.borrow_mut().windows.get_mut(&OTHER).unwrap().is_a_terminal = true;
    let mut hands = hands(&desk);
    assert_eq!(refused(&desk, &mut hands, OTHER), [""; 0]);
    assert_eq!(refused(&desk, &mut hands, TERMINAL), ALL);
}

#[test]
fn the_panel_that_opened_the_terminal_is_not_it() {
    let desk = desk();
    desk.0.borrow_mut().started_by = Some(vec![SHELL, 13, 12]);
    let mut hands = hands(&desk);
    assert_eq!(refused(&desk, &mut hands, OTHER), [""; 0]);
    assert_eq!(refused(&desk, &mut hands, TERMINAL), ALL);
}

/// Below tmux no program above Dardo has a window.
#[test]
fn the_environment_tells_it_when_no_program_above_does() {
    let desk = desk();
    desk.0.borrow_mut().started_by = Some(vec![SHELL]);
    desk.0.borrow_mut().named = Some(TERMINAL);
    assert_eq!(refused(&desk, &mut hands(&desk), TERMINAL), ALL);
    // It can be an old one, and by now that of another app.
    desk.0.borrow_mut().named = Some(OTHER);
    assert_eq!(refused(&desk, &mut hands(&desk), OTHER), [""; 0]);
}

#[test]
fn when_nobody_tells_it_is_the_terminal_that_was_in_front() {
    let desk = desk();
    desk.0.borrow_mut().started_by = Some(vec![]);
    desk.0.borrow_mut().front = TERMINAL;
    let mut hands = hands(&desk);
    for (window, lines) in [(TERMINAL, &ALL[..]), (EDITOR, &[]), (OTHER, &[]), (TERMINAL, &ALL)] {
        assert_eq!(refused(&desk, &mut hands, window), lines);
    }
    // An app in front is no terminal, so it is usable from the start.
    desk.0.borrow_mut().front = EDITOR;
    assert_eq!(refused(&desk, &mut self::hands(&desk), EDITOR), [""; 0]);
}

#[test]
fn without_a_terminal_there_is_none_to_protect() {
    let desk = desk();
    desk.0.borrow_mut().started_by = None;
    desk.0.borrow_mut().front = TERMINAL;
    assert_eq!(refused(&desk, &mut hands(&desk), TERMINAL), [""; 0]);
}
