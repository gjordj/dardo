//! The hands of Drive mode on a Windows that is none: it does with what `SendInput`
//! would get what Windows does with it. `desktop` does the same on a real one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dardo_console::backend::Input;
use dardo_console::fakes;
use dardo_console::plan::PlannedEvent;
use dardo_console::privacy::TargetBinding;
use dardo_console::runner::{Opened, System, Words};
use dardo_console::safety::{UserEvent, UserEventKind};
use dardo_protocol::Mode;
use dardo_protocol::brain::Platform;
use dardo_windows::keys::{Desktop, Hands, KEYEVENTF_KEYUP, MODIFIER_VKS, Record, VK_RETURN, VirtualScreen};

use crate::home;

const TERMINAL: isize = 1;
const NOTEPAD: isize = 2;
const BUTTON: isize = 3;
/// It runs as administrator.
const TASK_MANAGER: isize = 4;
/// Beside each other, on a screen of 1280 by 800.
const WINDOWS: [(isize, [f64; 4]); 4] = [
    (TERMINAL, [0.0, 0.0, 400.0, 800.0]),
    (NOTEPAD, [400.0, 0.0, 480.0, 800.0]),
    (BUTTON, [880.0, 0.0, 400.0, 600.0]),
    (TASK_MANAGER, [880.0, 600.0, 400.0, 200.0]),
];

#[derive(Default)]
struct Pc {
    front: Cell<isize>,
    pointer: Cell<(f64, f64)>,
    down: RefCell<Vec<u16>>,
    typed: RefCell<Vec<(isize, u16)>>,
    shortcuts: RefCell<Vec<(isize, Vec<u16>)>>,
    clicked: RefCell<Vec<isize>>,
    /// Of the user: after so many characters they press Esc twice.
    patience: Cell<Option<usize>>,
    /// What they pressed, until the program asks for it.
    pressed: RefCell<Vec<UserEvent>>,
    presses: Cell<u64>,
}

impl Pc {
    fn text_in(&self, window: isize) -> String {
        let typed = self.typed.borrow();
        let units = typed.iter().filter(|(to, _)| *to == window).map(|(_, unit)| *unit);
        String::from_utf16(&units.collect::<Vec<_>>()).unwrap()
    }

    fn mouse(&self, dx: i32, dy: i32, flags: u32) {
        // It takes nothing, and nobody is told.
        if self.window_at(self.pointer.get().0, self.pointer.get().1) == TASK_MANAGER {
            return;
        }
        if flags & 0x8000 != 0 {
            // As Windows does it: of 65536 parts of the screen, the pixel they are in.
            let pixel = |part: i32, size: i64| (i64::from(part) * size / 65536) as f64;
            self.pointer.set((pixel(dx, 1280), pixel(dy, 800)));
        }
        if flags & 0x0002 != 0 {
            self.front
                .set(self.window_at(self.pointer.get().0, self.pointer.get().1));
            self.clicked.borrow_mut().push(self.front.get());
        }
    }

    fn key(&self, vk: u16, scan: u16, flags: u32) {
        if flags & KEYEVENTF_KEYUP != 0 {
            self.down.borrow_mut().retain(|key| *key != vk);
            return;
        }
        if self.front.get() == TASK_MANAGER {
            return;
        }
        let unit = match vk {
            0 => scan,
            VK_RETURN => 10,
            _ => {
                self.down.borrow_mut().push(vk);
                if !MODIFIER_VKS.contains(&vk) {
                    let keys = self.down.borrow().clone();
                    self.shortcuts.borrow_mut().push((self.front.get(), keys));
                }
                return;
            }
        };
        self.typed.borrow_mut().push((self.front.get(), unit));
        if self.patience.get() == Some(self.typed.borrow().len()) {
            self.press_escape_twice();
        }
    }

    fn press_escape_twice(&self) {
        let escape = |t| UserEvent {
            kind: UserEventKind::KeyDown { escape: true },
            tag: 0,
            t,
        };
        self.pressed.borrow_mut().extend([escape(1.0), escape(1.2)]);
        self.presses.set(self.presses.get() + 2);
    }

    fn window_at(&self, x: f64, y: f64) -> isize {
        let is_in = |[left, top, width, height]: [f64; 4]| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let found = WINDOWS.iter().find(|(_, area)| is_in(*area));
        found.map_or(0, |(window, _)| *window)
    }
}

/// The one that the hands are at.
struct Seat(Rc<Pc>);

impl Desktop for Seat {
    fn is_down(&self, vk: u16) -> bool {
        self.0.down.borrow().contains(&vk)
    }
    fn front(&self) -> isize {
        self.0.front.get()
    }
    fn is_our_terminal(&self, window: isize) -> bool {
        window == TERMINAL
    }
    fn pointer(&self) -> (f64, f64) {
        self.0.pointer.get()
    }
    fn window_at(&self, x: f64, y: f64) -> isize {
        self.0.window_at(x, y)
    }
    fn is_of(&self, _: isize, _: TargetBinding) -> bool {
        unreachable!("the session is about the whole screen")
    }
    fn above_us(&self, window: isize) -> Option<String> {
        (window == TASK_MANAGER).then(|| "Taskmgr".into())
    }
    fn screen(&self) -> VirtualScreen {
        [0, 0, 1280, 800]
    }
    fn layout(&self, _: isize) -> isize {
        0
    }
    fn key_for(&self, _: char, _: isize) -> Option<i16> {
        None
    }
    fn user_input(&self) -> u64 {
        self.0.presses.get()
    }
    fn send(&self, records: &[Record]) -> usize {
        for record in records {
            match *record {
                Record::Mouse { dx, dy, flags, .. } => self.0.mouse(dx, dy, flags),
                Record::Key { vk, scan, flags } => self.0.key(vk, scan, flags),
                Record::Sleep { .. } => unreachable!("Windows has no such record"),
            }
        }
        records.len()
    }
    fn sleep(&self, _: u64) {}
}

thread_local! {
    static COMPUTER: Rc<Pc> = Rc::default();
}

const SYSTEM: System = System {
    name: "dardo-windows/test",
    platform: Platform::Windows,
    words: |_| Words::USUAL,
    open: |_| {
        let computer = COMPUTER.with(Rc::clone);
        // Whoever starts a task just wrote it there.
        computer.front.set(TERMINAL);
        let (mut backends, screen) = fakes::backends(None);
        backends.input = Box::new(Hands::new(Seat(computer.clone())));
        Ok(Opened {
            backends,
            target: None,
            user: Box::new(move || {
                // Something always moves there, so nobody waits for a change.
                let first = &mut screen.screen.borrow_mut().rgb[0];
                *first = first.wrapping_sub(1);
                Ok(computer.pressed.take())
            }),
        })
    },
};

fn drive(replies: &[&str]) -> (Vec<String>, Result<(), String>) {
    home(replies).run(&SYSTEM, Mode::Drive, &[])
}

#[test]
fn it_writes_a_sentence_and_clicks_a_button() {
    let (told, end) = drive(&[
        "click 600 400\ntype \"A café for two, please 😀\\nThank you\"\npress ctrl+s\nclick 1000 400",
        "done \"Written and pressed\"",
    ]);
    assert_eq!(end, Ok(()), "{told:?}");
    COMPUTER.with(|computer| {
        assert_eq!(
            computer.text_in(NOTEPAD),
            "A café for two, please 😀\nThank you",
            "{told:?}"
        );
        assert_eq!(*computer.shortcuts.borrow(), [(NOTEPAD, vec![0xA2, 0x53])]);
        assert_eq!(*computer.clicked.borrow(), [NOTEPAD, BUTTON]);
        assert_eq!(computer.text_in(TERMINAL), "");
        assert!(computer.down.borrow().is_empty());
    });
}

/// What it wrote there would be the next thing that the user asks for.
#[test]
fn it_keeps_out_of_the_window_where_the_user_is_asked() {
    let (told, end) = drive(&[
        "type \"y\\n\"",
        "press return",
        "click 200 400",
        "click 600 400\ntype \"hello\"",
        "done \"Written\"",
    ]);
    assert_eq!(end, Ok(()), "{told:?}");
    COMPUTER.with(|computer| {
        assert_eq!(computer.text_in(TERMINAL), "");
        assert_eq!(*computer.clicked.borrow(), [NOTEPAD]);
        assert_eq!(computer.text_in(NOTEPAD), "hello", "{told:?}");
    });
}

/// Windows says that all of it went out.
#[test]
fn what_a_program_of_an_administrator_never_gets_is_not_told_as_done() {
    let why = "Taskmgr runs as administrator: Windows lets no other program type or click there";
    let (told, end) = drive(&["click 1000 700", "done \"Seen\""]);
    assert_eq!(end, Ok(()), "{told:?}");
    assert!(told.iter().any(|words| words.contains(why)), "{told:?}");

    let computer = COMPUTER.with(Rc::clone);
    let mut hands = Hands::new(Seat(computer.clone()));
    let mut post = |events: &[PlannedEvent]| hands.post(events, Mode::Drive, None);
    computer.front.set(TASK_MANAGER);
    let text = PlannedEvent::Unicode { text: "hi".into() };
    assert_eq!(post(&[text]), Err(format!("bad_command: {why}")));
    // The user left the pointer there.
    computer.pointer.set((1000.0, 700.0));
    let to = PlannedEvent::MouseMove { x: 600.5, y: 400.5 };
    let stays = post(&[to]).unwrap_err();
    assert!(stays.contains("the pointer did not move"), "{stays}");
}

#[test]
fn escape_twice_ends_a_long_line_at_once() {
    COMPUTER.with(|computer| computer.patience.set(Some(5)));
    let long = format!(
        "hold shift\nclick 600 400\ntype \"{}\"\nclick 1000 400",
        "a".repeat(300)
    );
    let (told, end) = drive(&[&long, "done \"Written\""]);
    assert!(end.is_err(), "{told:?}");
    COMPUTER.with(|computer| {
        let typed = computer.text_in(NOTEPAD);
        assert_eq!(typed, "aaaaa", "{told:?}");
        assert_eq!(*computer.clicked.borrow(), [NOTEPAD]);
        assert!(computer.down.borrow().is_empty(), "it lets go of what it held");
    });
}
