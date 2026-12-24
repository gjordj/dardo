//! The hands on Wayland. Nobody tells there which window is in front, nor what
//! the user does: only the shortcut stops Dardo.

use dardo_console::backend::Input;
use dardo_console::plan::{Held, PlannedEvent};
use dardo_console::privacy::TargetBinding;
use dardo_protocol::{Mode, NotDone};

use super::{BETWEEN_CHARACTERS, STEP, TAKES_THE_DROP, holds_a_button, is_for_the_window, on_the_way};
use crate::input::{ElementsOnly, Op, ops};
use crate::keysyms::{FOR_THE_DESKTOP, keysym};
use crate::monitor::Touched;

/// For the model, which can do something about it.
const NOBODY_TELLS: &str = "on Wayland nobody tells which window is in front, and it can be the terminal that Dardo \
                            runs in. Click the window you mean first";

/// What the user let Dardo use in the dialog of the desktop.
pub trait Remote {
    fn send(&mut self, op: &Op) -> Result<(), String>;
}

/// Whether the terminal that Dardo runs in has the keys, by what the apps say.
/// `None`: none does.
pub type InTheTerminal = Box<dyn FnMut() -> Option<bool>>;

pub struct BlindHands<R: Remote> {
    remote: R,
    held: Held,
    /// Where they went last.
    at: Option<(f64, f64)>,
    /// They clicked something or used a shortcut of the desktop since the user
    /// was in the terminal that Dardo runs in. Until then that is in front.
    led_out: bool,
    in_the_terminal: InTheTerminal,
    /// The user pressed the shortcut.
    stopped: Touched,
}

impl<R: Remote> BlindHands<R> {
    pub fn new(remote: R, stopped: Touched, in_the_terminal: InTheTerminal) -> BlindHands<R> {
        BlindHands {
            remote,
            held: Held::default(),
            at: None,
            led_out: false,
            in_the_terminal,
            stopped,
        }
    }

    fn line(&mut self, events: &[PlannedEvent]) -> Result<(), String> {
        // What nobody can do is refused before any of it goes out.
        ops(events)?;
        if is_for_the_window(events, &self.held) && (self.in_the_terminal)().unwrap_or(!self.led_out) {
            return Err(NotDone::OffTargetWindow.saying(NOBODY_TELLS));
        }
        for event in events {
            self.may_go_on()?;
            match (event, self.at) {
                (PlannedEvent::MouseMove { x, y }, Some(from)) if holds_a_button(&self.held) => {
                    for (x, y) in on_the_way(from, (*x, *y)) {
                        self.may_go_on()?;
                        self.remote.send(&Op::Motion { x, y })?;
                        self.rest(STEP)?;
                    }
                    self.rest(TAKES_THE_DROP)?;
                }
                (PlannedEvent::Unicode { .. }, _) => {
                    for stroke in ops(std::slice::from_ref(event))?.chunks(2) {
                        self.may_go_on()?;
                        stroke.iter().try_for_each(|op| self.remote.send(op))?;
                        self.rest(BETWEEN_CHARACTERS)?;
                    }
                }
                _ => {
                    let ops = ops(std::slice::from_ref(event))?;
                    ops.iter().try_for_each(|op| self.remote.send(op))?;
                }
            }
            self.held.apply(event);
            match event {
                PlannedEvent::MouseMove { x, y } => self.at = Some((*x, *y)),
                PlannedEvent::MouseDown { .. } => self.led_out = true,
                PlannedEvent::KeyDown { .. } => self.led_out |= self.holds_one_for_the_desktop(),
                _ => {}
            }
        }
        Ok(())
    }

    /// Asked before every letter and every step of a drag.
    fn may_go_on(&self) -> Result<(), String> {
        match self.stopped.take() {
            true => Err(NotDone::Interrupted.saying("the user took over")),
            false => Ok(()),
        }
    }

    fn holds_one_for_the_desktop(&self) -> bool {
        let mut held = self.held.keys().iter().flat_map(|key| keysym(key));
        held.any(|symbol| FOR_THE_DESKTOP.contains(&symbol))
    }

    fn rest(&mut self, time: std::time::Duration) -> Result<(), String> {
        self.remote.send(&Op::Sleep {
            ms: time.as_millis() as u64,
        })
    }

    fn release(&mut self, events: Vec<PlannedEvent>) -> Result<Vec<String>, String> {
        for op in ops(&events)? {
            self.remote.send(&op)?;
        }
        let names = self.held.names();
        self.held.clear();
        Ok(names)
    }
}

impl<R: Remote> Input for BlindHands<R> {
    fn post(&mut self, events: &[PlannedEvent], mode: Mode, target: Option<TargetBinding>) -> Result<(), String> {
        if mode != Mode::Drive {
            return ElementsOnly.post(events, mode, target);
        }
        let done = self.line(events);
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

    fn let_go(&mut self) -> Result<Vec<String>, String> {
        // The session has heard of it.
        self.stopped.take();
        self.release(self.held.let_go_events())
    }

    fn terminal_is_in_front(&mut self) {
        self.led_out = false;
        // One of before is not for what they want now.
        self.stopped.take();
    }
}

#[cfg(test)]
mod tests {
    use dardo_console::plan::{Mapping, plan};
    use dardo_lines::testing::line;

    use super::*;
    use crate::monitor::{STOP_SHORTCUT_ID, shortcut_activated};

    /// What went out, and after how many of them the desktop is gone or the user
    /// presses the shortcut.
    struct Portal {
        sent: Vec<Op>,
        lasts: usize,
        stops: Option<(usize, Touched)>,
    }

    impl Remote for &mut Portal {
        fn send(&mut self, op: &Op) -> Result<(), String> {
            if self.sent.len() == self.lasts {
                self.lasts = usize::MAX;
                return Err("portal: gone".into());
            }
            self.sent.push(op.clone());
            if let Some((_, stopped)) = self.stops.take_if(|(after, _)| self.sent.len() == *after) {
                shortcut_activated(STOP_SHORTCUT_ID, &stopped);
            }
            Ok(())
        }
    }

    fn portal() -> Portal {
        Portal {
            sent: vec![],
            lasts: usize::MAX,
            stops: None,
        }
    }

    /// No app says who has the keys.
    fn blind(portal: &mut Portal) -> BlindHands<&mut Portal> {
        BlindHands::new(portal, Touched::default(), Box::new(|| None))
    }

    fn post(hands: &mut BlindHands<&mut Portal>, text: &str) -> Result<(), String> {
        let picture = Mapping {
            region: [0.0, 0.0, 100.0, 100.0],
            frame: [100, 100],
        };
        let events = plan(&line(text), Some(&picture), &hands.held()).unwrap();
        hands.post(&events, Mode::Drive, None)
    }

    fn keys(portal: &Portal) -> Vec<(u32, bool)> {
        let key = |op: &Op| match op {
            Op::Key { keysym, press } => Some((*keysym, *press)),
            _ => None,
        };
        portal.sent.iter().filter_map(key).collect()
    }

    #[test]
    fn no_key_goes_out_before_the_agent_has_left_the_terminal() {
        for (leaves, line) in [
            (true, "click 10 10"),
            (true, "press cmd"),
            (true, "press option+tab"),
            (false, "press shift"),
            (false, "press volumeup"),
            (false, "move 10 10"),
            (false, "scroll 10 10 down"),
        ] {
            let mut portal = portal();
            let mut hands = blind(&mut portal);
            // And so again whenever the user was there.
            for _ in 0..2 {
                for text in ["type \"yes\"", "press return"] {
                    let refused = NotDone::OffTargetWindow.saying(NOBODY_TELLS);
                    assert_eq!(post(&mut hands, text), Err(refused));
                }
                assert_eq!(post(&mut hands, line), Ok(()), "{line}");
                assert_eq!(post(&mut hands, "press return").is_ok(), leaves, "{line}");
                hands.terminal_is_in_front();
            }
        }
    }

    #[test]
    fn what_the_apps_say_of_the_keys_counts_for_more() {
        for in_the_terminal in [true, false] {
            let mut portal = portal();
            let mut hands = BlindHands::new(&mut portal, Touched::default(), Box::new(move || Some(in_the_terminal)));
            for before in ["move 10 10", "click 10 10"] {
                assert_eq!(post(&mut hands, before), Ok(()));
                assert_eq!(post(&mut hands, "type \"yes\"").is_err(), in_the_terminal, "{before}");
            }
        }
    }

    #[test]
    fn the_shortcut_ends_a_text_and_a_drag_where_they_are() {
        let took_over = Err(NotDone::Interrupted.saying("the user took over"));
        // In the second letter, and in the second step. The button goes up again
        // where it went down.
        for (line, after, sent) in [("type \"train\"", 5, 6), ("drag 10 10 90 10", 6, 8)] {
            let mut portal = portal();
            let stopped = Touched::default();
            portal.stops = Some((after, stopped.clone()));
            let mut hands = BlindHands::new(&mut portal, stopped, Box::new(|| Some(false)));
            assert_eq!(post(&mut hands, line), took_over, "{line}");
            assert_eq!((hands.held(), hands.remote.sent.len()), (vec![], sent), "{line}");
            assert_eq!(post(&mut hands, line), Ok(()), "it is over: {line}");
        }
    }

    #[test]
    fn a_stop_between_two_lines_counts_until_somebody_has_heard_of_it() {
        let mut portal = portal();
        let stopped = Touched::default();
        let mut hands = BlindHands::new(&mut portal, stopped.clone(), Box::new(|| Some(false)));
        let press = || shortcut_activated(STOP_SHORTCUT_ID, &stopped);
        press();
        assert!(post(&mut hands, "press return").is_err());
        press();
        assert_eq!(hands.let_go(), Ok(vec![]));
        assert_eq!(post(&mut hands, "press return"), Ok(()));
        press();
        hands.terminal_is_in_front();
        assert_eq!(post(&mut hands, "press return"), Ok(()));
    }

    #[test]
    fn a_text_goes_out_one_character_after_another() {
        let mut portal = portal();
        let mut hands = blind(&mut portal);
        assert_eq!(post(&mut hands, "click 10 10"), Ok(()));
        assert_eq!(post(&mut hands, "type \"a€\""), Ok(()));
        let euro = 0x0100_20ac;
        assert_eq!(
            keys(&portal),
            [(0x61, true), (0x61, false), (euro, true), (euro, false)]
        );
        let rests = portal.sent.iter().filter(|op| matches!(op, Op::Sleep { ms: 8 }));
        assert_eq!(rests.count(), 2);
    }

    #[test]
    fn what_is_held_goes_up_when_the_line_fails() {
        let mut portal = portal();
        let mut hands = blind(&mut portal);
        assert_eq!(post(&mut hands, "hold cmd"), Ok(()));
        assert_eq!(hands.held(), ["cmd"]);
        // The desktop answers no more after the button went down.
        hands.remote.lasts = 4;
        assert_eq!(post(&mut hands, "drag 10 10 90 10"), Err("portal: gone".into()));
        assert!(hands.held().is_empty());
        let left = Op::Button {
            button: dardo_console::plan::Button::Left,
            press: false,
        };
        let back = Op::Motion { x: 10.5, y: 10.5 };
        let cmd = Op::Key {
            keysym: 0xffeb,
            press: false,
        };
        assert_eq!(portal.sent[portal.sent.len() - 3..], [back, left, cmd]);
    }

    #[test]
    fn a_drag_goes_in_steps() {
        let mut portal = portal();
        assert_eq!(post(&mut blind(&mut portal), "drag 10 10 90 10"), Ok(()));
        let moves = portal.sent.iter().filter(|op| matches!(op, Op::Motion { .. }));
        assert_eq!(moves.count(), 9);
        assert!(portal.sent.contains(&Op::Motion { x: 90.5, y: 10.5 }));
    }
}
