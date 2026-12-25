//! The user's mouse and keyboard in Drive mode on X11: what goes out for a
//! line, how fast, and what ends it in the middle.
//!
//! X11 knows keys and no characters, and what a key types depends on the
//! layout, on Caps Lock and on what else is down. So a text is typed on the
//! first layout and without Caps Lock, and what has no key there is lent one
//! that types nothing.

mod blind;
#[cfg(test)]
mod fake;
pub mod keyboard;
mod keys;
mod own_terminal;
#[cfg(test)]
mod tests;

use std::time::Duration;

use dardo_console::backend::Input;
use dardo_console::plan::{Held, PlannedEvent};
use dardo_console::privacy::TargetBinding;
use dardo_protocol::{Mode, NotDone};

pub use self::blind::{BlindHands, InTheTerminal, Remote};
use self::keyboard::Keyboard;
use self::keys::Keys;
use self::own_terminal::OwnTerminal;
pub use self::own_terminal::{Owners, Place, is_the_terminal, window_of_the_terminal};
use crate::input::{ElementsOnly, symbols};
use crate::keysyms::{FOR_THE_DESKTOP, MODIFIERS, is_media, keysym, scroll_buttons, x_button};

/// Between two characters. The server loses none, but an input method can mix
/// up what comes all at once.
const BETWEEN_CHARACTERS: Duration = Duration::from_millis(8);
/// A click brings its window to the front and a key can open one, and until
/// then the keys go to the window before it.
const SETTLES: Duration = Duration::from_millis(100);
/// Of a drag.
const STEPS: u8 = 8;
const STEP: Duration = Duration::from_millis(12);
/// What something is dropped on has to say first that it takes it.
const TAKES_THE_DROP: Duration = Duration::from_millis(100);

/// For the model, which can do something about it. The hands on Windows say the
/// same.
const NO_KEYS: &str = "the window in front is the terminal that Dardo runs in, which takes no keys of the agent. \
                       Click the window you mean first, or open its app";
/// Not even to select something: the middle button pastes, line ends and all,
/// and so does what is dropped there.
const NO_CLICKS: &str =
    "that is the terminal that Dardo runs in, which takes no clicks of the agent. Open the app you mean instead";

/// What stays on without a finger on it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Locks {
    /// Which one of those that the user has set up, from 0.
    pub layout: u8,
    pub caps: bool,
}

/// What the mouse and the keyboard of an X server do and tell.
pub trait Server {
    fn key(&mut self, key: u8, down: bool) -> Result<(), String>;
    /// By its number in X.
    fn button(&mut self, button: u8, down: bool) -> Result<(), String>;
    fn point_at(&mut self, place: Place) -> Result<(), String>;
    fn pointer(&mut self) -> Result<Place, String>;
    /// The one that these keys are of.
    fn keyboard(&mut self) -> Result<Keyboard, String>;
    /// The keys that type nothing on any keyboard here.
    fn free_keys(&mut self) -> Result<Vec<u8>, String>;
    /// From now on the key types this and nothing else; 0 is nothing at all.
    fn set_key(&mut self, key: u8, symbol: u32) -> Result<(), String>;
    fn locks(&mut self) -> Result<Locks, String>;
    fn set_locks(&mut self, locks: Locks) -> Result<(), String>;
    /// Keys such as Shift, Ctrl and AltGr that are down, whoever holds them.
    fn modifiers_down(&mut self) -> Result<Vec<u8>, String>;
    /// The user pressed or turned something since this was last asked.
    fn user_did_something(&mut self) -> bool;
    /// Waits that long, once the server has done all of the above.
    fn rest(&mut self, time: Duration) -> Result<(), String>;
    /// Waits until the window manager has let all clicks through. They pass
    /// through its hands before an app gets them, and the keys do not.
    fn manager_is_through(&mut self) -> Result<(), String>;
}

pub struct Hands<S: Server + Owners> {
    server: S,
    own_terminal: OwnTerminal,
    held: Held,
    keys: Keys,
    /// Another window may be on its way to the front since the last line.
    clicked: bool,
    pressed: bool,
}

impl<S: Server + Owners> Hands<S> {
    pub fn new(mut server: S) -> Result<Hands<S>, String> {
        Ok(Hands {
            own_terminal: OwnTerminal::find(&mut server)?,
            server,
            held: Held::default(),
            keys: Keys::default(),
            clicked: false,
            pressed: false,
        })
    }

    fn line(&mut self, events: &[PlannedEvent], target: Option<TargetBinding>) -> Result<(), String> {
        // Of what they did until now the session has heard.
        self.server.user_did_something();
        let modifiers = self.server.modifiers_down()?;
        if modifiers.into_iter().any(|key| !self.keys.is_down(key)) {
            return Err(NotDone::BadCommand.saying("release Shift, Ctrl, Alt and Super before Dardo types"));
        }
        let front = match events.iter().any(is_typed) {
            true => Some(self.front(events.iter().any(is_a_text))?),
            false => None,
        };
        self.may_reach(events, front, target)?;
        match events.iter().any(is_a_character) {
            true => self.unlocked(|hands| hands.perform(events, front)),
            false => self.perform(events, front),
        }
    }

    /// The window that gets the keys, once the one that may be on its way there
    /// has come. A text waits for what a key opened, too; a key that follows
    /// another one goes where that one went.
    fn front(&mut self, is_a_text: bool) -> Result<u32, String> {
        if self.clicked || (self.pressed && is_a_text) {
            self.server.manager_is_through()?;
            self.server.rest(SETTLES)?;
        }
        (self.clicked, self.pressed) = (false, false);
        self.keys.read(&mut self.server)?;
        self.server.window_in_front()
    }

    /// Asked before any of the line goes out: it reaches no window that is not
    /// for it.
    fn may_reach(
        &mut self,
        events: &[PlannedEvent],
        front: Option<u32>,
        target: Option<TargetBinding>,
    ) -> Result<(), String> {
        let (mut clicked, mut scrolled) = (vec![], vec![]);
        let mut place = self.server.pointer()?;
        for event in events {
            match event {
                PlannedEvent::MouseMove { x, y } => place = pixel((*x, *y)),
                PlannedEvent::MouseDown { .. } | PlannedEvent::MouseUp { .. } => {
                    clicked.push(self.server.window_at(place)?);
                }
                PlannedEvent::Scroll { .. } => scrolled.push(self.server.window_at(place)?),
                _ => {}
            }
        }
        let mut is_ours = |window: u32| self.own_terminal.is(window, &mut self.server);
        if front.is_some_and(&mut is_ours) && is_for_the_window(events, &self.held) {
            return Err(NotDone::OffTargetWindow.saying(NO_KEYS));
        }
        if clicked.iter().copied().any(is_ours) {
            return Err(NotDone::OffTargetWindow.saying(NO_CLICKS));
        }
        let Some(target) = target else {
            return Ok(());
        };
        let mut is_there = |window: u32| self.server.owner(window) == Some(target);
        if !front.is_none_or(&mut is_there) {
            return Err(NotDone::OffTargetWindow.saying("the target app is not in front"));
        }
        match clicked.into_iter().chain(scrolled).all(is_there) {
            true => Ok(()),
            false => Err(NotDone::OffTargetWindow.as_str().into()),
        }
    }

    /// On the first layout and without Caps Lock. Then both are again as the
    /// user had them.
    fn unlocked(&mut self, work: impl FnOnce(&mut Self) -> Result<(), String>) -> Result<(), String> {
        let theirs = self.server.locks()?;
        if theirs == Locks::default() {
            return work(self);
        }
        self.server.set_locks(Locks::default())?;
        let done = work(self);
        self.server.set_locks(theirs)?;
        done
    }

    fn perform(&mut self, events: &[PlannedEvent], front: Option<u32>) -> Result<(), String> {
        for event in events {
            match event {
                PlannedEvent::MouseMove { x, y } => self.go_to((*x, *y))?,
                PlannedEvent::MouseDown { button } => self.server.button(x_button(*button), true)?,
                PlannedEvent::MouseUp { button } => {
                    self.server.button(x_button(*button), false)?;
                    self.clicked = true;
                }
                PlannedEvent::Scroll { dx, dy } => {
                    for (button, notches) in scroll_buttons(*dx, *dy) {
                        for _ in 0..notches {
                            self.server.button(button, true)?;
                            self.server.button(button, false)?;
                        }
                    }
                }
                PlannedEvent::KeyDown { key } => self.keys.press(keysym(key)?, &mut self.server)?,
                PlannedEvent::KeyUp { key } => {
                    self.keys.let_up(keysym(key)?, &mut self.server)?;
                    self.pressed = true;
                }
                PlannedEvent::Unicode { text } => self.write(text, front)?,
                PlannedEvent::Sleep { ms } => self.server.rest(Duration::from_millis(*ms))?,
            }
            self.held.apply(event);
        }
        self.server.rest(Duration::ZERO)
    }

    fn go_to(&mut self, there: (f64, f64)) -> Result<(), String> {
        if !holds_a_button(&self.held) {
            return self.server.point_at(pixel(there));
        }
        let (x, y) = self.server.pointer()?;
        for step in on_the_way((x.into(), y.into()), there) {
            self.server.point_at(pixel(step))?;
            self.server.rest(STEP)?;
            self.may_go_on(None)?;
        }
        self.server.rest(TAKES_THE_DROP)
    }

    fn write(&mut self, text: &str, front: Option<u32>) -> Result<(), String> {
        for (nth, symbol) in symbols(text)?.into_iter().enumerate() {
            if nth > 0 {
                self.server.rest(BETWEEN_CHARACTERS)?;
                self.may_go_on(front)?;
            }
            self.keys.press(symbol, &mut self.server)?;
            self.keys.let_up(symbol, &mut self.server)?;
        }
        Ok(())
    }

    /// In the middle of a line: neither has the user taken over, nor would the
    /// rest of a text go to another window than its beginning.
    fn may_go_on(&mut self, front: Option<u32>) -> Result<(), String> {
        if self.server.user_did_something() {
            return Err(NotDone::Interrupted.saying("the user took over"));
        }
        match front {
            Some(front) if self.server.window_in_front()? != front => {
                Err(NotDone::OffTargetWindow.saying("another window came to the front while typing"))
            }
            _ => Ok(()),
        }
    }

    fn release(&mut self, events: Vec<PlannedEvent>) -> Result<Vec<String>, String> {
        for event in &events {
            match event {
                PlannedEvent::MouseMove { x, y } => self.server.point_at(pixel((*x, *y)))?,
                PlannedEvent::MouseUp { button } => self.server.button(x_button(*button), false)?,
                // The keys know more: also of one that is halfway.
                _ => {}
            }
        }
        self.keys.let_up_all(&mut self.server)?;
        self.server.rest(Duration::ZERO)?;
        let names = self.held.names();
        self.held.clear();
        Ok(names)
    }
}

impl<S: Server + Owners> Input for Hands<S> {
    fn post(&mut self, events: &[PlannedEvent], mode: Mode, target: Option<TargetBinding>) -> Result<(), String> {
        if mode != Mode::Drive {
            return ElementsOnly.post(events, mode, target);
        }
        let done = self.line(events, target);
        if done.is_err() {
            // The first error says more.
            let _ = self.let_go();
        }
        done
    }

    fn held(&self) -> Vec<String> {
        self.held.names()
    }

    fn release_all(&mut self) -> Result<Vec<String>, String> {
        self.release(self.held.release_events())
    }

    /// The keys that were lent go back, too, and not only at the end: Ctrl+C
    /// ends Dardo before anything is dropped.
    fn let_go(&mut self) -> Result<Vec<String>, String> {
        let names = self.release(self.held.let_go_events())?;
        self.keys.give_back(&mut self.server)?;
        Ok(names)
    }
}

impl<S: Server + Owners> Drop for Hands<S> {
    fn drop(&mut self) {
        // Nobody is left to tell.
        let _ = self.let_go();
    }
}

fn pixel((x, y): (f64, f64)) -> Place {
    (x.floor() as i16, y.floor() as i16)
}

/// A drag goes in steps: an app takes one jump for no drag at all.
fn on_the_way(from: (f64, f64), to: (f64, f64)) -> impl Iterator<Item = (f64, f64)> {
    (1..=STEPS).map(move |step| {
        let part = f64::from(step) / f64::from(STEPS);
        (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part)
    })
}

fn holds_a_button(held: &Held) -> bool {
    let up = |event: &PlannedEvent| matches!(event, PlannedEvent::MouseUp { .. });
    held.release_events().iter().any(up)
}

fn is_a_text(event: &PlannedEvent) -> bool {
    matches!(event, PlannedEvent::Unicode { .. })
}

fn is_typed(event: &PlannedEvent) -> bool {
    is_a_text(event) || matches!(event, PlannedEvent::KeyDown { .. })
}

/// Whether the window in front gets any of it. A shortcut with Super or Alt and
/// a key such as the one for the volume are for the desktop, and the way to
/// another window; Shift alone types nothing.
fn is_for_the_window(events: &[PlannedEvent], held: &Held) -> bool {
    let mut down: Vec<u32> = held.keys().iter().flat_map(|key| keysym(key)).collect();
    events.iter().any(|event| match event {
        PlannedEvent::Unicode { .. } => true,
        PlannedEvent::KeyDown { key } => match keysym(key) {
            Ok(symbol) if MODIFIERS.contains(&symbol) => {
                down.push(symbol);
                false
            }
            Ok(symbol) => !is_media(symbol) && !down.iter().any(|held| FOR_THE_DESKTOP.contains(held)),
            Err(_) => true,
        },
        _ => false,
    })
}

/// What it types depends on the layout and on Caps Lock.
fn is_a_character(event: &PlannedEvent) -> bool {
    match event {
        PlannedEvent::KeyDown { key } => key.chars().count() == 1,
        _ => is_a_text(event),
    }
}
