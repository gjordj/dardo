//! Modifiers that nothing else comes with: one pressed twice in a row, or some
//! of them together. No app does anything with those, so they can mean the same
//! in all of them. macOS has no shortcut without another key: whoever wants to
//! hear these has to hear all that is pressed.

use crate::takeover::Touch;

const CONTROL: u64 = 0x4_0000;
/// It stays on for hours, and says nothing of what is pressed.
const CAPS_LOCK: u64 = 0x1_0000;

/// From when it goes down until it does so again, in seconds: as for a double
/// click.
const WITHIN: f64 = 0.5;

/// What became of the second time, or of those that are pressed together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Twice {
    Down,
    Up,
    /// Something else came with it: it was the beginning of a shortcut.
    Lost,
}

/// Control is easy to find, and nobody presses it alone.
#[derive(Default)]
pub(crate) struct ControlTwice {
    /// The modifiers that are down.
    down: u64,
    /// When it went down, and nothing else has happened since.
    first: Option<f64>,
    /// It is down for the second time.
    is_held: bool,
}

impl ControlTwice {
    /// `at`: in seconds.
    pub fn observe(&mut self, touch: Touch, at: f64) -> Option<Twice> {
        match touch {
            // A hand on its way to the keyboard bumps the mouse.
            Touch::Motion(_) => None,
            Touch::Modifiers(down) => self.modifiers(down & !CAPS_LOCK, at),
            Touch::Escape | Touch::Key | Touch::Ours | Touch::Mouse => self.lost(),
        }
    }

    fn modifiers(&mut self, down: u64, at: f64) -> Option<Twice> {
        match (std::mem::replace(&mut self.down, down), down) {
            // Keyboard remappers say it once more.
            (before, down) if before == down => None,
            (_, 0) => std::mem::take(&mut self.is_held).then_some(Twice::Up),
            (0, CONTROL) => {
                let first = self.first.take();
                self.is_held = first.is_some_and(|first| at - first <= WITHIN);
                if !self.is_held {
                    self.first = Some(at);
                }
                self.is_held.then_some(Twice::Down)
            }
            _ => self.lost(),
        }
    }

    fn lost(&mut self) -> Option<Twice> {
        self.first = None;
        std::mem::take(&mut self.is_held).then_some(Twice::Lost)
    }
}

/// Some modifiers together. Many a shortcut begins like that, so nobody hears of
/// them before they have been down alone for a moment, or are let go alone.
#[derive(Default)]
pub(crate) struct Together {
    /// These, and no others. 0: nobody wants to hear of any.
    wanted: u64,
    /// The modifiers that are down.
    down: u64,
    are: Are,
}

/// What became of them since no modifier was down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Are {
    /// Some of them are down.
    #[default]
    Begun,
    /// All of them were down at once.
    Complete,
    /// Somebody has heard that they are down.
    Held,
    /// It is over, or it was something else. The rest of them go up.
    Over,
}

impl Together {
    pub fn observe(&mut self, touch: Touch, wanted: u64) -> &'static [Twice] {
        self.wanted = wanted;
        match touch {
            // A hand on its way to the keyboard bumps the mouse.
            Touch::Motion(_) => &[],
            Touch::Modifiers(down) => self.modifiers(down & !CAPS_LOCK),
            // Without a modifier it has nothing to do with them.
            Touch::Escape | Touch::Key | Touch::Ours | Touch::Mouse if self.down == 0 => &[],
            Touch::Escape | Touch::Key | Touch::Ours | Touch::Mouse => self.lost(),
        }
    }

    fn modifiers(&mut self, down: u64) -> &'static [Twice] {
        // Keyboard remappers say it once more.
        if std::mem::replace(&mut self.down, down) == down {
            return &[];
        }
        let is_part = down & !self.wanted == 0;
        match self.are {
            are if down == 0 => {
                self.are = Are::Begun;
                match are {
                    Are::Complete => &[Twice::Down, Twice::Up],
                    Are::Held => &[Twice::Up],
                    Are::Begun | Are::Over => &[],
                }
            }
            Are::Begun | Are::Complete if is_part => {
                if down == self.wanted {
                    self.are = Are::Complete;
                }
                &[]
            }
            Are::Held if is_part => {
                self.are = Are::Over;
                &[Twice::Up]
            }
            _ => self.lost(),
        }
    }

    fn lost(&mut self) -> &'static [Twice] {
        match std::mem::replace(&mut self.are, Are::Over) {
            Are::Held => &[Twice::Lost],
            Are::Begun | Are::Complete | Are::Over => &[],
        }
    }

    /// They are down alone, and nobody has heard of it.
    pub fn waits(&self) -> bool {
        self.are == Are::Complete && self.down == self.wanted
    }

    /// They have waited for a moment.
    pub fn waited(&mut self) -> Option<Twice> {
        let is_sure = self.waits();
        if is_sure {
            self.are = Are::Held;
        }
        is_sure.then_some(Twice::Down)
    }
}

#[cfg(test)]
mod tests {
    use dardo_system::Point;

    use super::*;

    const SHIFT: u64 = 0x2_0000;
    const DOWN: Touch = Touch::Modifiers(CONTROL);
    const UP: Touch = Touch::Modifiers(0);

    /// What comes of these, a tenth of a second apart.
    fn told(touches: &[Touch]) -> Vec<Twice> {
        let mut control = ControlTwice::default();
        let told = touches.iter().zip(1..);
        told.filter_map(|(touch, nth)| control.observe(*touch, f64::from(nth) / 10.0))
            .collect()
    }

    #[test]
    fn the_second_time_is_told_when_it_goes_down_and_up() {
        assert_eq!(told(&[DOWN, UP]), []);
        assert_eq!(told(&[DOWN, UP, DOWN]), [Twice::Down]);
        assert_eq!(told(&[DOWN, UP, DOWN, UP]), [Twice::Down, Twice::Up]);
        assert_eq!(
            told(&[DOWN, UP, DOWN, UP, DOWN, UP]),
            [Twice::Down, Twice::Up],
            "the third is a first again"
        );
        let again = [DOWN, UP, DOWN, UP, DOWN, UP, DOWN, UP];
        assert_eq!(told(&again), [Twice::Down, Twice::Up, Twice::Down, Twice::Up]);
    }

    #[test]
    fn the_second_comes_soon() {
        let mut control = ControlTwice::default();
        for (touch, at, says) in [
            (DOWN, 1.0, None),
            (UP, 1.1, None),
            (DOWN, 1.6, None),
            (UP, 1.7, None),
            (DOWN, 2.1, Some(Twice::Down)),
            // For as long as they talk.
            (UP, 9.0, Some(Twice::Up)),
        ] {
            assert_eq!(control.observe(touch, at), says, "at {at}");
        }
    }

    #[test]
    fn with_anything_else_it_is_a_shortcut() {
        for other in [Touch::Key, Touch::Ours, Touch::Mouse, Touch::Escape] {
            assert_eq!(told(&[DOWN, other, UP, DOWN, UP]), [], "{other:?}");
            assert_eq!(told(&[DOWN, UP, other, DOWN, UP]), [], "{other:?}");
            let lost = [Twice::Down, Twice::Lost];
            assert_eq!(told(&[DOWN, UP, DOWN, other, UP]), lost, "{other:?}");
        }
        let both = Touch::Modifiers(CONTROL | SHIFT);
        assert_eq!(told(&[DOWN, UP, both, UP]), []);
        assert_eq!(told(&[DOWN, UP, both, DOWN, UP]), [], "it was not alone");
        assert_eq!(told(&[DOWN, UP, DOWN, both, DOWN, UP]), [Twice::Down, Twice::Lost]);
    }

    #[test]
    fn what_says_nothing_of_the_key_does_not_count() {
        let moved = Touch::Motion(Point::new(1.0, 2.0));
        let twice = [Twice::Down, Twice::Up];
        assert_eq!(told(&[DOWN, moved, UP, moved, DOWN, moved, UP]), twice);
        assert_eq!(told(&[DOWN, DOWN, UP, UP, DOWN, DOWN, UP]), twice, "told once more");
        let (down, up) = (Touch::Modifiers(CONTROL | CAPS_LOCK), Touch::Modifiers(CAPS_LOCK));
        assert_eq!(told(&[down, up, down, up]), twice);
    }

    const OPTION: u64 = 0x8_0000;
    const COMMAND: u64 = 0x10_0000;
    const FN: u64 = 0x80_0000;
    const TWO: u64 = OPTION | COMMAND;
    const ALL: u64 = OPTION | SHIFT | COMMAND;
    const TAP: [Twice; 2] = [Twice::Down, Twice::Up];
    const LOST: [Twice; 2] = [Twice::Down, Twice::Lost];

    #[derive(Debug, Clone, Copy)]
    enum Now {
        /// These are down.
        Held(u64),
        Other(Touch),
        /// Nobody touches anything for as long as the tap waits.
        Moment,
    }

    use Now::{Held, Moment, Other};

    const KEY: Now = Other(Touch::Key);

    /// What comes of these for whoever wants to hear of `wanted`.
    fn comes_of(wanted: u64, all: &[Now]) -> Vec<Twice> {
        let mut together = Together::default();
        let mut told = vec![];
        for now in all {
            match *now {
                Held(down) => told.extend(together.observe(Touch::Modifiers(down), wanted)),
                Other(touch) => told.extend(together.observe(touch, wanted)),
                Moment => told.extend(together.waited()),
            }
        }
        told
    }

    #[test]
    fn together_they_are_told_after_a_moment_or_when_they_are_let_go() {
        for (all, comes) in [
            (&[Held(COMMAND), Held(TWO), Held(ALL)][..], &[][..]),
            (&[Held(COMMAND), Held(TWO), Held(ALL), Held(TWO), Held(OPTION)], &[]),
            (
                &[Held(COMMAND), Held(TWO), Held(ALL), Held(TWO), Held(OPTION), Held(0)],
                &TAP,
            ),
            (&[Held(ALL), Held(0)], &TAP),
            (&[Held(ALL), Held(0), Held(ALL), Held(0)], &[TAP, TAP].concat()),
            (&[Held(TWO), Held(ALL), Moment], &TAP[..1]),
            (&[Held(ALL), Moment, Moment], &TAP[..1]),
            // To talk is over with the first that goes up.
            (&[Held(ALL), Moment, Held(TWO)], &TAP),
            (&[Held(ALL), Moment, Held(TWO), Held(OPTION), Held(0)], &TAP),
            (&[Held(ALL), Moment, Held(TWO), Held(ALL), Moment, Held(0)], &TAP),
            // A finger that slips.
            (&[Held(ALL), Held(TWO), Held(ALL), Moment], &TAP[..1]),
        ] {
            assert_eq!(comes_of(ALL, all), comes, "{all:?}");
        }
    }

    #[test]
    fn whoever_uses_a_shortcut_that_begins_like_them_notices_nothing() {
        for other in [Touch::Key, Touch::Ours, Touch::Mouse, Touch::Escape] {
            let other = Other(other);
            for all in [
                &[Held(COMMAND), Held(TWO), Held(ALL), other, Held(ALL), Held(0)][..],
                &[Held(ALL), other, Moment, Held(TWO), Held(0)],
                &[Held(COMMAND), other, Held(TWO), Held(ALL), Moment, Held(0)],
                &[Held(ALL), Held(TWO), other, Held(0)],
            ] {
                assert_eq!(comes_of(ALL, all), [], "{all:?}");
            }
            assert_eq!(comes_of(ALL, &[Held(ALL), Moment, other, other, Held(0)]), LOST);
            let again = [Held(ALL), other, Held(0), other, Held(ALL), Held(0)];
            assert_eq!(comes_of(ALL, &again), TAP, "it begins anew once all are up");
        }
    }

    #[test]
    fn it_takes_all_of_them_and_no_others() {
        for all in [
            &[Held(COMMAND), Held(TWO), Moment, Held(0)][..],
            &[Held(ALL | CONTROL), Moment, Held(0)],
            &[Held(ALL | FN), Moment, Held(0)],
            &[Held(ALL), Held(ALL | CONTROL), Held(ALL), Moment, Held(0)],
            &[Held(CONTROL), Held(CONTROL | ALL), Held(ALL), Moment, Held(0)],
        ] {
            assert_eq!(comes_of(ALL, all), [], "{all:?}");
        }
        assert_eq!(comes_of(TWO, &[Held(TWO), Held(ALL), Held(TWO), Moment, Held(0)]), []);
        assert_eq!(comes_of(ALL, &[Held(ALL), Moment, Held(ALL | CONTROL), Held(0)]), LOST);
        assert_eq!(comes_of(0, &[Held(ALL), Moment, KEY, Held(0)]), [], "nobody wants them");
    }

    #[test]
    fn what_says_nothing_of_them_does_not_count() {
        let moved = Other(Touch::Motion(Point::new(1.0, 2.0)));
        for all in [
            &[KEY, Held(ALL), moved, Held(TWO), moved, Held(0)][..],
            &[Held(ALL), Held(ALL), Held(0), Held(0)],
            &[Held(CAPS_LOCK), Held(CAPS_LOCK | ALL), Held(CAPS_LOCK)],
            &[Held(ALL), Moment, moved, Held(ALL), Held(CAPS_LOCK | ALL), Held(0)],
        ] {
            assert_eq!(comes_of(ALL, all), TAP, "{all:?}");
        }
    }
}
