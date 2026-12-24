//! On a real Windows desktop: the screen, the elements, the hands and the
//! hooks against a small window of our own, and then the whole program.
//!
//! It injects input and looks at the screen, so it only runs with
//! DARDO_WINDOWS_E2E=1, on a desktop you can give to it.

use std::thread::{self, sleep};
use std::time::Duration;

use dardo_console::backend::{Backends, Frame};
use dardo_console::plan::{Button, Mapping, PlannedEvent};
use dardo_console::privacy::{CaptureScope, element_table, plan_capture};
use dardo_console::safety::{Decision, InputArbiter};
use dardo_console::testing::{Computer, Script};
use dardo_picture::Picture;
use dardo_protocol::Mode;
use dardo_windows::keys::{EXTRA_INFO, MODIFIER_VKS};
use dardo_windows::{WINDOWS, win};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_ESCAPE,
};

use crate::home;
use crate::opened::{Fixture, NAME, Notepad, wait_for};
use crate::started::console;

/// What is in the password field of the window.
pub const SECRET: &str = "fixture-secret-7f3a";

pub fn enabled() -> bool {
    let enabled = std::env::var("DARDO_WINDOWS_E2E").as_deref() == Ok("1");
    if !enabled {
        eprintln!("skipped: set DARDO_WINDOWS_E2E=1 on a Windows desktop you can give to the test");
    }
    enabled
}

#[test]
fn the_whole_program_fills_in_a_form_without_the_pointer() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let fixture = Fixture::open();
    let target = fixture.target;

    // What it will see, and by which numbers.
    let mut screen = win::backends(Some(target)).unwrap();
    let scope = CaptureScope::Private {
        display: 1,
        binding: target,
        name: NAME.into(),
    };
    let bounds = screen.capture.displays()[0];
    let plan = plan_capture(&scope, bounds, &screen.capture.windows()).expect("a window to show");
    let Frame { picture, owner } = screen.capture.grab(1, &plan).unwrap().unwrap();
    assert_eq!(owner, Some(target));
    let size = [picture.width as u32, picture.height as u32];
    let mapping = Mapping {
        region: plan.region,
        frame: size,
    };
    let tree = screen.ax.tree(target, &mapping).unwrap();
    assert!(!format!("{tree:?}").contains(SECRET), "{tree:?}");
    let (elements, _) = element_table(&tree, target, size);
    let fields: Vec<_> = elements.iter().filter(|element| element.role == "field").collect();
    let [name] = fields[..] else {
        panic!("the password too? {elements:?}")
    };
    let button = elements
        .iter()
        .find(|element| element.title.as_deref() == Some("Press me"))
        .unwrap();
    drop(screen);

    let fill = format!(
        "type #{} \"hello from dardo\"\npress #{}",
        name.n.unwrap(),
        button.n.unwrap()
    );
    let computer = Computer::new(&[&fill, "done \"Typed and pressed\""]);
    let given = [
        "--yes",
        "--mode",
        "background",
        "--private",
        NAME,
        "--text",
        "fill in the form",
    ];
    let mut user = Script::new([]);
    let end = computer.run(&WINDOWS, &given, &mut user);
    let pressed = fixture.said.recv_timeout(Duration::from_secs(5));
    assert_eq!(
        pressed.as_deref(),
        Ok("pressed name=hello from dardo"),
        "{end:?} {:?}",
        user.told
    );
}

/// More than once, and each time in a thread that ends: that is when the capture
/// lost its code under its feet, about every second time.
#[test]
fn the_whole_screen_is_the_main_display() {
    if !enabled() {
        return;
    }
    for _ in 0..8 {
        thread::spawn(sees_the_main_display).join().unwrap();
    }
}

fn sees_the_main_display() {
    // Each step is told first: a crash in native code names its call.
    eprintln!("capture: backends");
    win::init().unwrap();
    let mut screen = win::backends(None).unwrap();
    let bounds = screen.capture.displays()[0];
    eprintln!("capture: display 1 is {bounds:?}, grabbing");
    let plan = plan_capture(&CaptureScope::FullScreen { display: 1 }, bounds, &[]).unwrap();
    let Frame { picture, owner } = screen.capture.grab(1, &plan).unwrap().unwrap();
    eprintln!("capture: {}x{}", picture.width, picture.height);
    assert_eq!([picture.width as f64, picture.height as f64], bounds[2..]);
    assert_eq!(owner, None);
}

/// The main display, as somebody sees it who has these eyes.
fn look(eyes: &mut Backends) -> Picture {
    let bounds = eyes.capture.displays()[0];
    let plan = plan_capture(&CaptureScope::FullScreen { display: 1 }, bounds, &[]).unwrap();
    eyes.capture.grab(1, &plan).unwrap().unwrap().picture
}

/// `[left, top, width, height]` of it.
fn part(of: &Picture, [left, top, width, height]: [usize; 4]) -> Vec<u8> {
    let rows = of.rgb.chunks(of.width * 3).skip(top).take(height);
    rows.flat_map(|row| &row[left * 3..(left + width) * 3])
        .copied()
        .collect()
}

/// Something moves all the time between two looks, as in a video.
#[test]
fn a_picture_shows_what_is_there_now() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let fixture = Fixture::open();
    let mut eyes = win::backends(None).unwrap();
    look(&mut eyes);
    for left in (130..=420).step_by(10) {
        fixture.put_at([left, 120]);
        sleep(Duration::from_millis(20));
    }
    // Windows draws it once more.
    sleep(Duration::from_millis(200));
    let seen = look(&mut eyes);
    // Who opens their eyes only now cannot have seen anything before.
    let is_there = look(&mut win::backends(None).unwrap());
    let place = [420, 120, 440, 200];
    assert!(
        part(&seen, place) == part(&is_there, place),
        "it shows what was there before"
    );
}

/// Twice, on the keyboard of this computer. `mark` tells whose it is.
fn press_escape_twice(mark: usize) {
    let escape = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_ESCAPE,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: mark,
            },
        },
    };
    for _ in 0..2 {
        let inputs = [escape(KEYBD_EVENT_FLAGS(0)), escape(KEYEVENTF_KEYUP)];
        // SAFETY: two initialized keyboard records.
        unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
        sleep(Duration::from_millis(50));
    }
}

#[test]
fn the_hooks_tell_the_escape_of_the_user_from_that_of_the_agent() {
    if !enabled() {
        return;
    }
    let monitor = win::monitor::Monitor::start().unwrap();
    let decided = |mark| {
        press_escape_twice(mark);
        sleep(Duration::from_millis(200));
        let mut arbiter = InputArbiter::default();
        let events = monitor.drain().unwrap().into_iter();
        events.map(|event| arbiter.observe(event, true)).collect::<Vec<_>>()
    };
    let agent = decided(EXTRA_INFO);
    assert!(
        !agent.is_empty() && agent.iter().all(|decision| *decision == Decision::Ignore),
        "{agent:?}"
    );
    let user = decided(0);
    assert!(user.contains(&Decision::StopAll), "{user:?}");
}

/// As it is for a user: their Notepad, their pointer and their keyboard. Nobody has to
/// say yes to a text of two lines there, as in an app that may send it.
#[test]
fn the_whole_program_writes_into_notepad_and_clicks_a_button() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let (notepad, fixture) = (Notepad::open(), Fixture::open());
    let lines = format!(
        "click {}\ntype \"A café for two, please\\nThank you\"\npress ctrl+s\nclick {}",
        Notepad::TEXT,
        Fixture::BUTTON
    );
    let home = home(&[&lines, "done \"Written and pressed\""]);
    let (told, end) = home.run(&WINDOWS, Mode::Drive, &["--max-width", "7680"]);
    assert_eq!(end, Ok(()), "{told:?}");
    let heard = home.heard();
    assert_eq!(notepad.saved(), "A café for two, please\r\nThank you", "{heard:?}");
    let pressed = fixture.said.recv_timeout(Duration::from_secs(5));
    assert_eq!(pressed.as_deref(), Ok("pressed name="), "{heard:?}");
    assert!(nothing_is_down());
}

/// Nobody knows that this app sends nothing, so they read of the text first. The console
/// comes to the front for that, and leaves again before anything is typed.
#[test]
fn a_question_comes_to_the_front_and_what_follows_goes_where_they_work() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let _console = console();
    let fixture = Fixture::open();
    let (field, button) = (Fixture::FIELD, Fixture::BUTTON);
    let lines = format!("click {field}\ntype \"Ana\\nBob\"\nclick {button}");
    let home = home(&[&lines, "done \"Written and pressed\""]);
    let mut user = Script::new([]).replying([]);
    let end = home.does(&WINDOWS, "try it", &mut user);
    assert_eq!(end, Ok(()), "{:?}", user.told);
    let is_announced = |now: &String| now.ends_with("in 5 s. Type no to stop it.");
    assert!(user.shown.iter().any(is_announced), "{:?}", user.shown);
    let pressed = fixture.said.recv_timeout(Duration::from_secs(5));
    assert_eq!(pressed.as_deref(), Ok("pressed name=AnaBob"), "{:?}", home.heard());
    assert!(nothing_is_down());
}

#[test]
fn escape_twice_ends_a_long_line_on_a_real_keyboard() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let fixture = Fixture::open();
    let line = format!("click {}\ntype \"{}\"", Fixture::FIELD, "a".repeat(300));
    let program = thread::spawn(move || drive(&[&line, "done \"Written\""]));
    wait_for("letter", || (!fixture.name().is_empty()).then_some(()));
    press_escape_twice(0);
    let (told, end) = program.join().unwrap();
    let typed = fixture.name();
    assert!(end.is_err() && typed.len() < 300, "{typed}: {told:?}");
    assert!(nothing_is_down());
}

/// In the pixels of this screen, whatever its size.
fn drive(replies: &[&str]) -> (Vec<String>, Result<(), String>) {
    home(replies).run(&WINDOWS, Mode::Drive, &["--max-width", "7680"])
}

fn is_down(vk: u16) -> bool {
    // SAFETY: only reads the state of a key.
    let state = unsafe { GetAsyncKeyState(vk.into()) };
    // Its highest bit.
    state < 0
}

fn nothing_is_down() -> bool {
    !MODIFIER_VKS.iter().any(|vk| is_down(*vk))
}

/// This is its hands alone.
#[test]
fn what_drive_mode_holds_is_let_go_of_and_stays_on_the_app() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let fixture = Fixture::open();
    let mut hands = win::backends(Some(fixture.target)).unwrap().input;
    let shift_is_down = || is_down(0xA0);

    let hold = [PlannedEvent::KeyDown { key: "shift" }];
    hands.post(&hold, Mode::Drive, None).unwrap();
    assert!(shift_is_down());
    assert_eq!(hands.held(), ["shift"]);
    // Its own shift is not one the user holds.
    hands.post(&[PlannedEvent::Sleep { ms: 1 }], Mode::Drive, None).unwrap();
    assert_eq!(hands.release_all().unwrap(), ["shift"]);
    assert!(!shift_is_down() && hands.held().is_empty());

    // Far from the window, which is at 120,120.
    let away = [
        PlannedEvent::MouseMove { x: 5.0, y: 5.0 },
        PlannedEvent::MouseDown { button: Button::Left },
    ];
    let refused = hands.post(&away, Mode::Drive, Some(fixture.target)).unwrap_err();
    assert!(refused.contains("off_target_window"), "{refused}");
    assert!(hands.held().is_empty());
}
