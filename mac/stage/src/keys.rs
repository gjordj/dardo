//! Keys as they are on the keyboard of a Mac: one drawing for our windows and
//! for what the companion says.

use std::slice;

use dardo_language::{Texts, Written};
use objc2::rc::Retained;
use objc2_app_kit::NSBezierPath;
use objc2_foundation::{NSPoint, NSRect};

use crate::brand::{KEY, KEY_EDGE, KEY_SHADE};
use crate::lettering::{Letters, Weight, font};
use crate::paint::{Setting, Text};
use crate::shapes::{Ink, area, blend, cast, plate, rim};
use crate::theme::Look;

/// The letter that keys are in a printed text: what Unicode has for things
/// that are none.
pub(crate) const IN_TEXT: char = '\u{FFFC}';

/// With so many keys, those with a sign have no name: a row has one too.
const MANY: usize = 4;

/// What is printed on a key of a Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cap {
    /// Only those that change what the others do have one.
    pub sign: Option<char>,
    pub name: String,
}

/// What to press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Keys {
    Twice(Cap),
    Together(Vec<Cap>),
}

/// How large they are.
#[derive(Debug, Clone, Copy)]
pub struct Measures {
    pub high: f64,
    /// How wide one with a sign is at least, and the space bar.
    wide: f64,
    long: f64,
    pub(crate) round: f64,
    /// From the edges of a key to what is printed on it.
    pad: f64,
    /// Between two keys.
    apart: f64,
    /// What is printed on a key: a name, and what has the key for itself.
    name: f64,
    alone: f64,
}

/// In a row of our windows.
pub const LARGE: Measures = Measures {
    high: 26.0,
    wide: 48.0,
    long: 68.0,
    round: 5.5,
    pad: 5.0,
    apart: 4.0,
    name: 11.0,
    alone: 13.0,
};

/// In a line of what the companion says: as high as that is. It gets no higher
/// for them.
pub(crate) const SMALL: Measures = Measures {
    high: 24.0,
    wide: 44.0,
    long: 60.0,
    round: 5.5,
    pad: 4.5,
    apart: 3.0,
    name: 10.0,
    alone: 12.0,
};

impl Keys {
    /// What a printed text has in their place. How often to press one stays with
    /// it.
    pub(crate) fn in_text(&self) -> &'static str {
        match self {
            Keys::Twice(_) => "\u{FFFC}\u{A0}×2",
            Keys::Together(_) => "\u{FFFC}",
        }
    }

    /// For who hears them: "shift, command and T".
    pub fn words(&self, texts: &Texts) -> String {
        match self {
            Keys::Twice(cap) => texts.keys.twice(&cap.name),
            Keys::Together(caps) => {
                let names: Vec<String> = caps.iter().map(|cap| cap.name.clone()).collect();
                texts.writing.and(&names)
            }
        }
    }

    fn caps(&self) -> &[Cap] {
        match self {
            Keys::Twice(cap) => slice::from_ref(cap),
            Keys::Together(caps) => caps,
        }
    }

    fn have_names(&self) -> bool {
        self.caps().len() < MANY
    }
}

impl Measures {
    /// Of all of them, side by side.
    pub fn width(&self, keys: &Keys) -> f64 {
        let caps = keys.caps();
        let between = caps.len().saturating_sub(1) as f64 * self.apart;
        let wide = caps.iter().map(|cap| self.width_of(cap, keys.have_names()));
        wide.sum::<f64>() + between
    }

    fn width_of(&self, cap: &Cap, has_name: bool) -> f64 {
        let name = || printed(&cap.name, self.name, Look::default()).size().width.ceil() + 2.0 * self.pad;
        match cap.sign {
            Some(_) if has_name => name().max(self.wide),
            Some(_) => self.high,
            None if is_the_space_bar(&cap.name) => self.long,
            None if is_alone(&cap.name) => self.high,
            None => name().max(self.high),
        }
    }

    /// In a view that counts from its top. `at`: the top left corner of the
    /// first one.
    pub fn draw(&self, keys: &Keys, at: NSPoint, is_dark: bool, is_strong: bool) {
        let look = Look {
            is_dark,
            is_strong,
            ..Look::default()
        };
        self.each(keys, at, |cap, key| {
            self.draw_key(key, look);
            self.print(cap, key, keys.have_names(), look);
        });
    }

    /// The same in the light of the companion, to lie over them.
    pub(crate) fn draw_lit(&self, keys: &Keys, at: NSPoint, look: Look) {
        let (light, _) = look.fill(None);
        self.each(keys, at, |cap, key| {
            blend(&self.around(key), &light, 0.0);
            self.draw_edge(key, look);
            // On light, what is printed on a key is white.
            let print = Look { is_dark: true, ..look };
            self.print(cap, key, keys.have_names(), print);
        });
    }

    fn each(&self, keys: &Keys, at: NSPoint, draw: impl Fn(&Cap, NSRect)) {
        let mut left = at.x;
        for cap in keys.caps() {
            let key = area(left, at.y, self.width_of(cap, keys.have_names()), self.high);
            draw(cap, key);
            left = key.max().x + self.apart;
        }
    }

    fn draw_key(&self, key: NSRect, look: Look) {
        let around = |area: NSRect| self.around(area);
        let [side, shadow] = KEY_SHADE.map(|tint| look.tint(tint));
        cast(key, around, shadow, 2.6, 2.0);
        cast(key, around, side, 0.0, 1.0);
        blend(&around(key), &KEY.map(|tint| look.tint(tint)), 90.0);
        self.draw_edge(key, look);
    }

    fn draw_edge(&self, key: NSRect, look: Look) {
        let edge = match look.is_strong {
            true => [look.ink(); 2],
            false => KEY_EDGE.map(|tint| look.tint(tint)),
        };
        rim(key, |area| self.around(area), &edge, 90.0, 0.5);
    }

    /// As round as a key, however far around it.
    pub fn around(&self, area: NSRect) -> Retained<NSBezierPath> {
        plate(area, self.round + (area.size.height - self.high) / 2.0)
    }

    /// The sign is at the top right, and the name at the bottom left: both
    /// nearer to that edge than to the side, or the sign of "command" would
    /// touch the "d" under it.
    fn print(&self, cap: &Cap, key: NSRect, has_name: bool, look: Look) {
        let (left, right) = (key.min().x + self.pad, key.max().x - self.pad);
        let (top, bottom) = (key.min().y + self.pad - 1.5, key.max().y - self.pad + 0.5);
        let stand = |text: &Text, left: f64, down: f64| text.paint(NSPoint::new(left, down - text.base()));
        let name = || printed(&cap.name, self.name, look);
        let alone = |sign: &str| {
            let text = printed(sign, self.alone, look);
            let wide = text.size().width;
            text.paint_in(area(key.mid().x - wide / 2.0, key.min().y, wide, key.size.height));
        };
        match cap.sign {
            Some(sign) if has_name => {
                let sign = printed(&sign.to_string(), self.name, look);
                stand(&sign, right - sign.size().width, top + letters(self.name).capitals());
                stand(&name(), left, bottom);
            }
            Some(sign) => alone(&sign.to_string()),
            None if is_alone(&cap.name) => alone(&cap.name),
            None => {
                let name = name();
                stand(&name, key.mid().x - name.size().width / 2.0, bottom);
            }
        }
    }
}

fn space_bar(language: Written) -> String {
    let texts = language.texts();
    texts.writing.small(texts.keys.names.space)
}

/// It is long whatever it is called where they read.
fn is_the_space_bar(name: &str) -> bool {
    Written::all().any(|language| space_bar(language) == name)
}

/// One letter, or one sign, is in the middle of its key.
fn is_alone(name: &str) -> bool {
    name.chars().count() == 1
}

fn letters(points: f64) -> Letters {
    Letters {
        points,
        pitch: (1.4 * points).ceil(),
        tracking: 0.0,
    }
}

fn printed(words: &str, points: f64, look: Look) -> Text {
    let letters = letters(points);
    let how = Setting {
        letters,
        font: &font(letters, Weight::Strong, false),
        ink: &look.stressed().color(),
        wraps: false,
        is_dark: look.is_dark,
        is_strong: look.is_strong,
    };
    Text::new(words, &how, f64::from(u16::MAX))
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;

    use super::*;
    use crate::geometry::Size;
    use crate::paint::painted;

    fn cap(sign: &str, name: &str) -> Cap {
        Cap {
            sign: sign.chars().next(),
            name: name.into(),
        }
    }

    /// How many points are free between a sign and the letters under it, where
    /// they are nearest.
    fn between(of: Measures, key: &Cap, scale: f64) -> Option<f64> {
        let wide = of.width_of(key, true);
        let ink = |only: Cap| {
            let paint = || of.print(&only, area(0.0, 0.0, wide, of.high), true, Look::default());
            painted(Size::new(wide, of.high), scale, paint)
        };
        let sign = ink(Cap {
            name: String::new(),
            ..key.clone()
        });
        let name = ink(Cap {
            sign: Some(' '),
            ..key.clone()
        });
        let is_ink = |row: &Vec<u8>, x: usize| row[x] > 90;
        let free = |x: usize| {
            let bottom = sign.iter().rposition(|row| is_ink(row, x))?;
            let top = name.iter().position(|row| is_ink(row, x))?;
            Some((top as f64 - bottom as f64 - 1.0) / scale)
        };
        (0..(wide * scale) as usize).filter_map(free).reduce(f64::min)
    }

    #[test]
    fn in_a_line_they_are_as_high_as_it_and_no_higher() {
        let [small, large] = [SMALL, LARGE].map(|of| (of.high, of.name));
        assert!(small.0 <= crate::layout::LINE);
        assert!(small.1 >= 10.0 && small.1 < large.1, "and what is on them can be read");
        for (high, name) in [small, large] {
            assert!(name / high >= 0.4, "from as far as the words beside it");
        }
    }

    #[test]
    fn the_space_bar_is_long_in_every_language() {
        for language in Written::all() {
            let bar = cap("", &space_bar(language));
            assert_eq!(LARGE.width_of(&bar, true), LARGE.long, "{language:?}");
        }
        assert!(LARGE.width_of(&cap("", "tab"), true) < LARGE.long);
    }

    #[test]
    fn a_sign_touches_no_letter_under_it() {
        let caps = [
            cap("⌃", "control"),
            cap("⌥", "option"),
            cap("⇧", "shift"),
            cap("⌘", "command"),
        ];
        for (of, scale) in [(LARGE, 1.0), (LARGE, 2.0), (SMALL, 1.0), (SMALL, 2.0)] {
            for key in &caps {
                let free = between(of, key, scale);
                assert_eq!(free.is_none(), key.name == "shift", "that one is beside them");
                assert!(
                    free.is_none_or(|free| free >= 2.0),
                    "{} in {} at {scale}: {free:?}",
                    key.name,
                    of.high
                );
            }
        }
    }

    #[test]
    fn who_hears_them_hears_their_names() {
        let [shift, command, key] = [cap("⇧", "shift"), cap("⌘", "command"), cap("", "T")];
        for (keys, words) in [
            (Keys::Twice(shift.clone()), "shift twice"),
            (Keys::Together(vec![shift.clone()]), "shift"),
            (Keys::Together(vec![command.clone(), key.clone()]), "command and T"),
            (
                Keys::Together(vec![shift.clone(), command, key]),
                "shift, command and T",
            ),
        ] {
            assert_eq!(keys.words(ENGLISH), words);
        }
        let spanish = Written::of("es").unwrap().texts();
        assert_eq!(Keys::Twice(shift).words(spanish), "shift dos veces");
    }

    #[test]
    fn many_keys_have_no_names_and_take_little_room() {
        let caps = [
            cap("⌃", "control"),
            cap("⌥", "option"),
            cap("⌘", "command"),
            cap("", "K"),
        ];
        for of in [LARGE, SMALL] {
            let three = Keys::Together(caps[1..].to_vec());
            let named: f64 = caps[1..].iter().map(|cap| of.width_of(cap, true)).sum();
            assert_eq!(of.width(&three), named + 2.0 * of.apart);
            assert!(named > 2.0 * of.wide + of.high, "command is longer than most");
            let four = Keys::Together(caps.to_vec());
            assert_eq!(of.width(&four), 4.0 * of.high + 3.0 * of.apart, "each is square");
            let twice = Keys::Twice(caps[0].clone());
            assert_eq!(of.width(&twice), of.wide);
        }
    }
}
