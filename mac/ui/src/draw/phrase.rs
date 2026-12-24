//! A line about something that one can say: where its parts stand, and what is there
//! only while the pointer is.

use dardo_stage::Text;
use dardo_stage::lettering::Weight;
use objc2_foundation::{NSRect, NSSize};

use super::faces::{Face, On, State};
use super::look::{INK, PALE, Theme};
use super::shapes::{area, fill, plate};
use super::symbols::{put, symbol};
use super::words::Setting;
use crate::page::{Brought, Near, Phrase, Style};

/// Without what lies under it while the pointer is there.
pub const HIGH: f64 = 24.0;
/// So much that is, in light and in dark, and its corners.
const LIT: [f64; 2] = [0.08, 0.13];
const ROUND: f64 = 12.0;
/// From its button to the end of that.
const TO_THE_EDGE: f64 = 6.0;
const SIGN: f64 = 16.0;
const AFTER_THE_SIGN: f64 = 10.0;
/// From what one says to what comes of it.
const BETWEEN: f64 = 16.0;

/// Words, how they are set, and the room that they have.
struct Part<'a> {
    words: &'a str,
    setting: Setting,
    room: NSRect,
}

impl Part<'_> {
    fn text(&self, theme: Theme) -> Text {
        self.setting.text(self.words, self.room.size.width, theme)
    }
}

/// `inside`: `whole` without what is free at both ends.
pub fn draw(phrase: &Phrase, whole: NSRect, inside: NSRect, state: State) {
    let theme = state.theme;
    let button = button(phrase, whole).filter(|_| state.is_near);
    if button.is_some() {
        let share = LIT[usize::from(theme.is_dark)];
        fill(&plate(whole, ROUND), INK.faded(share));
    }
    if let Some((sign, _)) = &phrase.sign {
        draw_sign(*sign, inside);
    }
    let [says, beside] = lay(phrase, inside, state.is_near);
    says.text(theme).paint_in(says.room);
    let text = beside.text(theme);
    // It ends where the row ends, unless it stands for what one says.
    let free = match phrase.says.is_empty() {
        true => 0.0,
        false => beside.room.size.width - text.size().width,
    };
    text.paint_in(after(beside.room, free));
    if let Some((on, place)) = button {
        // All of the row is lit already.
        let state = State {
            is_near: false,
            ..state
        };
        Face::Plain.draw(place, &on, state);
    }
}

/// What one says, and what stands beside it.
fn lay<'a>(phrase: &'a Phrase, inside: NSRect, is_near: bool) -> [Part<'a>; 2] {
    let strong = Setting::of(Style::Body).weighing(Weight::Medium);
    let sign = phrase.sign.as_ref().map_or(0.0, |_| SIGN + AFTER_THE_SIGN);
    let room = after(inside, sign);
    let says = match phrase.says.is_empty() {
        true => 0.0,
        false => strong.width(&phrase.says) + BETWEEN,
    };
    let beside: &str = match &phrase.near {
        Near::Button(..) if is_near => "",
        Near::Words(first) if is_near => first,
        _ => &phrase.does,
    };
    [
        Part {
            words: &phrase.says,
            setting: strong,
            room,
        },
        Part {
            words: beside,
            setting: Setting::of(Style::Pale),
            room: after(room, says),
        },
    ]
}

/// The one that is there while the pointer is: what is on it, and where it stands.
pub fn button(phrase: &Phrase, whole: NSRect) -> Option<(On, NSRect)> {
    let Near::Button(title, _) = &phrase.near else {
        return None;
    };
    let on = On {
        words: title.clone(),
        ..On::default()
    };
    let NSSize { width, height } = Face::Plain.size(&on);
    let left = whole.max().x - TO_THE_EDGE - width;
    let place = area(left, whole.mid().y - height / 2.0, width, height);
    Some((on, place))
}

/// Where the row begins.
fn draw_sign(sign: Brought, inside: NSRect) {
    let (name, points) = match sign {
        Brought::New => ("sparkles", 12.0),
        Brought::Better => ("checkmark", 10.0),
    };
    if let Some(symbol) = symbol(name, points) {
        let NSRect { origin, size } = inside;
        put(&symbol, PALE, area(origin.x, origin.y, SIGN, size.height));
    }
}

/// What is left of it.
fn after(room: NSRect, by: f64) -> NSRect {
    let NSRect { origin, size } = room;
    area(origin.x + by, origin.y, (size.width - by).max(0.0), size.height)
}

#[cfg(test)]
mod tests {
    use dardo_app::View;
    use dardo_language::WRITTEN;

    use super::*;
    use crate::own::Own;
    use crate::page::{Kind, phrase};
    use crate::pages::{news, say};

    /// A row on a card 460 wide, from where it is lit to where it is not.
    fn whole() -> NSRect {
        area(0.0, 0.0, 448.0, 34.0)
    }

    fn inside() -> NSRect {
        area(10.0, 0.0, 428.0, 34.0)
    }

    #[test]
    fn a_button_takes_the_place_of_what_comes_of_it() {
        let line = phrase("“Open Notes”", "Goes to it").tried("Try it", |_| {});
        let beside = |is_near| {
            let [says, beside] = lay(&line, inside(), is_near);
            assert_eq!((says.words, says.room.origin.x), ("“Open Notes”", 10.0));
            beside.words
        };
        assert_eq!([beside(false), beside(true)], ["Goes to it", ""]);
        let (on, place) = button(&line, whole()).unwrap();
        assert_eq!(on.words, "Try it");
        assert_eq!((place.max().x, place.min().y, place.max().y), (442.0, 3.0, 31.0));
    }

    #[test]
    fn what_it_needs_takes_the_place_of_what_comes_of_it() {
        let line = phrase("“Next tab”", "").needing("In a browser");
        let beside = |is_near| lay(&line, inside(), is_near)[1].words;
        assert_eq!([beside(false), beside(true)], ["", "In a browser"]);
        assert!(button(&line, whole()).is_none());
    }

    #[test]
    fn what_nobody_has_to_say_stands_at_the_left_after_its_sign() {
        let line = phrase("", "It listens from the start");
        let left = |line: &Phrase| lay(line, inside(), false)[1].room.origin.x;
        assert_eq!(left(&line), 10.0);
        assert_eq!(left(&line.signed(Brought::Better, "Better")), 36.0);
    }

    /// Whoever writes a line for them does not see it.
    #[test]
    fn nothing_that_one_can_say_is_cut() {
        let theme = Theme::default();
        for (language, _) in WRITTEN {
            let view = View {
                shown_in: Some(language),
                ..View::default()
            };
            let own = Own {
                older: true,
                ..Own::default()
            };
            let rows = [say::page(&view, &own), news::page(&view, &own)].map(|page| page.0);
            for control in rows.iter().flatten().flat_map(|row| &row.controls) {
                let Kind::Phrase(line) = &control.kind else { continue };
                for is_near in [false, true] {
                    let [says, beside] = lay(line, inside(), is_near);
                    for part in [&says, &beside] {
                        assert!(!part.text(theme).is_cut(), "{language:?}: {}", part.words);
                    }
                    if let Some((_, place)) = button(line, whole()).filter(|_| is_near) {
                        let free = place.min().x - says.room.min().x - says.text(theme).size().width;
                        assert!(free >= BETWEEN, "{language:?}: {}", says.words);
                    }
                }
            }
        }
    }
}
