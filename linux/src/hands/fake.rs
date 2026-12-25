//! An X server and a desk that are none. Whoever is in front reads what is
//! typed a moment later, as an app does, and by the keyboard of that moment.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::time::Duration;

use dardo_console::privacy::TargetBinding;

use super::keyboard::{Keyboard, free_on_all};
use super::{Locks, Owners, Place, Server};

const LAG: Duration = Duration::from_millis(40);
pub const SHIFT: u8 = 50;
pub const CONTROL: u8 = 51;
const RETURN: u8 = 52;

/// As pairs, alone and with Shift: the keys from number 10 on.
pub const US: &str = "aAbBcCdDeEfFgGhHiIlLmMnNoOpPqQrRsStTuUyYzZ1!2@3#/?,<.>  ";
pub const ES: &str = "aAbBcCdDeEfFgGhHiIlLmMnNoOpPqQrRsStTuUyYzZ1!2\"3·ñÑ,;.:  ";
pub const RU: &str = "фФиИсСвВуУаАпПрРшШдДьЬтТщЩзЗйЙкКыЫеЕгГнНяЯ1!2\"3№.,бБюЮ  ";

/// Of one or two layouts, and three keys that type nothing.
pub fn keyboard(layouts: [&str; 2]) -> Keyboard {
    const NUM_LOCK: u32 = 0xff7f;
    let mut keyboard = Keyboard {
        first: 10,
        width: 4,
        symbols: vec![NUM_LOCK; 43 * 4],
    };
    keyboard.symbols.extend([0; 3 * 4]);
    let mut set = |key: u8, column: usize, symbol: u32| {
        keyboard.symbols[usize::from(key - 10) * 4 + column] = symbol;
    };
    (10..=RETURN).for_each(|key| (1..4).for_each(|column| set(key, column, 0)));
    for (nth, layout) in layouts.into_iter().enumerate() {
        for (at, c) in layout.chars().enumerate() {
            set(
                10 + (at / 2) as u8,
                nth * 2 + at % 2,
                crate::keysyms::char_keysym(c).unwrap(),
            );
        }
    }
    set(SHIFT, 0, 0xffe1);
    set(CONTROL, 0, 0xffe3);
    set(RETURN, 0, 0xff0d);
    keyboard
}

pub struct Window {
    pub area: [i16; 4],
    pub pid: u32,
    pub is_a_terminal: bool,
    pub read: String,
}

#[derive(Default)]
pub struct State {
    pub keyboard: Keyboard,
    pub locks: Locks,
    pub down: Vec<u8>,
    pub buttons: Vec<u8>,
    pub pointer: Place,
    /// Where the pointer has been, and the buttons that went down there.
    pub path: Vec<Place>,
    pub clicks: Vec<(u8, Place)>,
    pub front: u32,
    pub windows: BTreeMap<u32, Window>,
    /// How long after a click its window is in front.
    pub comes_after: Duration,
    /// Until then the window manager has other things to do.
    pub manager_is_busy: Duration,
    /// When a window comes to the front on its own.
    pub comes: Vec<(Duration, u32)>,
    /// When the user does something.
    pub user: Vec<Duration>,
    pub started_by: Option<Vec<u32>>,
    pub named: Option<u32>,
    pub clock: Duration,
    /// What was typed and nobody has read yet: when, where, which key, with
    /// Shift or without, and on which layout.
    pub unread: VecDeque<(Duration, u32, u8, bool, Locks)>,
}

impl State {
    fn pass(&mut self, time: Duration) {
        let end = self.clock + time;
        while self.clock < end {
            self.clock += Duration::from_millis(1);
            let now = self.clock;
            if let Some(at) = self.comes.iter().position(|(when, _)| *when <= now) {
                self.front = self.comes.remove(at).1;
            }
            while self.unread.front().is_some_and(|(when, ..)| *when + LAG <= now) {
                self.read_one();
            }
        }
    }

    fn read_one(&mut self) {
        let Some((_, window, key, shift, locks)) = self.unread.pop_front() else {
            return;
        };
        let at = usize::from(key - self.keyboard.first) * self.keyboard.width;
        let types = &self.keyboard.symbols[at..at + self.keyboard.width];
        let layout = match types[usize::from(locks.layout) * 2] {
            0 => &types[..2],
            _ => &types[usize::from(locks.layout) * 2..][..2],
        };
        let c = |symbol: u32| match symbol {
            0xff0d => '\n',
            0x20..=0xff => symbol as u8 as char,
            _ => char::from_u32(symbol.wrapping_sub(0x0100_0000)).unwrap_or('�'),
        };
        let upper = shift != (locks.caps && c(layout[0]).is_alphabetic());
        let read = c(layout[usize::from(upper)]);
        self.windows.get_mut(&window).unwrap().read.push(read);
    }
}

#[derive(Clone, Default)]
pub struct Fake(pub Rc<RefCell<State>>);

impl Fake {
    pub fn text(&self, window: u32) -> String {
        self.0.borrow_mut().pass(LAG);
        self.0.borrow().windows[&window].read.clone()
    }
}

impl Server for Fake {
    fn key(&mut self, key: u8, down: bool) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        assert_ne!(state.down.contains(&key), down, "key {key} is so already");
        match down {
            true => state.down.push(key),
            false => state.down.retain(|held| *held != key),
        }
        if down && ![SHIFT, CONTROL].contains(&key) {
            let press = (state.clock, state.front, key, state.down.contains(&SHIFT), state.locks);
            state.unread.push_back(press);
        }
        Ok(())
    }

    fn button(&mut self, button: u8, down: bool) -> Result<(), String> {
        let place = self.0.borrow().pointer;
        let window = self.window_at(place)?;
        let mut state = self.0.borrow_mut();
        match down {
            true => {
                state.buttons.push(button);
                state.clicks.push((button, place));
                let comes = (state.clock.max(state.manager_is_busy) + state.comes_after, window);
                state.comes.push(comes);
            }
            false => state.buttons.retain(|held| *held != button),
        }
        Ok(())
    }

    fn point_at(&mut self, place: Place) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        state.pointer = place;
        state.path.push(place);
        Ok(())
    }

    fn pointer(&mut self) -> Result<Place, String> {
        Ok(self.0.borrow().pointer)
    }

    fn keyboard(&mut self) -> Result<Keyboard, String> {
        Ok(self.0.borrow().keyboard.clone())
    }

    fn free_keys(&mut self) -> Result<Vec<u8>, String> {
        Ok(free_on_all(&[self.0.borrow().keyboard.clone()]))
    }

    fn set_key(&mut self, key: u8, symbol: u32) -> Result<(), String> {
        self.0.borrow_mut().keyboard.set(key, symbol);
        Ok(())
    }

    fn locks(&mut self) -> Result<Locks, String> {
        Ok(self.0.borrow().locks)
    }

    fn set_locks(&mut self, locks: Locks) -> Result<(), String> {
        self.0.borrow_mut().locks = locks;
        Ok(())
    }

    fn modifiers_down(&mut self) -> Result<Vec<u8>, String> {
        let down = self.0.borrow().down.clone();
        Ok(down.into_iter().filter(|key| [SHIFT, CONTROL].contains(key)).collect())
    }

    fn user_did_something(&mut self) -> bool {
        let mut state = self.0.borrow_mut();
        let now = state.clock;
        let before = state.user.len();
        state.user.retain(|when| *when > now);
        state.user.len() < before
    }

    fn rest(&mut self, time: Duration) -> Result<(), String> {
        self.0.borrow_mut().pass(time);
        Ok(())
    }

    fn manager_is_through(&mut self) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        let busy = state.manager_is_busy.saturating_sub(state.clock);
        state.pass(busy);
        Ok(())
    }
}

impl Owners for Fake {
    fn window_at(&mut self, (x, y): Place) -> Result<u32, String> {
        let state = self.0.borrow();
        let there = |[left, top, w, h]: [i16; 4]| (left..left + w).contains(&x) && (top..top + h).contains(&y);
        let found = state.windows.iter().find(|(_, window)| there(window.area));
        Ok(found.map_or(0, |(id, _)| *id))
    }

    fn window_in_front(&mut self) -> Result<u32, String> {
        Ok(self.0.borrow().front)
    }

    fn owner(&mut self, window: u32) -> Option<TargetBinding> {
        let state = self.0.borrow();
        let pid = state.windows.get(&window)?.pid;
        Some(TargetBinding { pid, start_time: 1 })
    }

    fn has_a_window(&mut self, pid: u32) -> bool {
        self.0.borrow().windows.values().any(|window| window.pid == pid)
    }

    fn may_be_a_terminal(&mut self, window: u32) -> bool {
        self.0.borrow().windows[&window].is_a_terminal
    }

    fn started_by(&mut self) -> Option<Vec<u32>> {
        self.0.borrow().started_by.clone()
    }

    fn named(&mut self) -> Option<u32> {
        self.0.borrow().named
    }
}
