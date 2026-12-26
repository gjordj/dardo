//! What a button looks like.

use dardo_stage::lettering::Weight;
use objc2::rc::Retained;
use objc2_app_kit::NSBezierPath;
use objc2_foundation::{NSEdgeInsets, NSRect, NSSize};

use super::look::{CHOSEN, DISABLED, INK, KNOB, LENS, ON_INK, PALE, PRESSED, SHADOW, Shade, Theme, lit};
use super::plates::edged;
use super::shapes::{area, blend, capsule, fill, glowing, plate, within};
use super::symbols::{put, symbol};
use super::words::Setting;
use super::{keys, marks, phrase, signs, tile};
use crate::page::{Mark, Phrase, Sign, Style, ToPress};

pub const HEIGHT: f64 = 28.0;
/// Of the corners of what lies under a row when it is lit.
const LIT: f64 = 14.0;
const SWITCH: NSSize = NSSize::new(40.0, 24.0);
/// The sign that there are others.
const OTHERS: f64 = 7.0;
/// Between words and what stands next to them.
pub const GAP: f64 = 10.0;
/// Around the lens of a way that holds: at its sides, and over and under it. Its shadow
/// falls there.
const AROUND: [f64; 2] = [2.0, 5.0];
/// The sign of a way, and from there to its words.
const SIGN: f64 = 16.0;
const NEAR: f64 = 7.0;
/// Where the tile of a page is in its row, and where the words begin.
const TILE: [f64; 2] = [8.0, 5.0];
const NAMED: f64 = 40.0;
/// Of the corners of what lies under it.
const PAGE: f64 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Words in a capsule.
    Plain,
    /// The one thing to do on a page.
    Primary,
    /// Words in a capsule, and a sign that there are others.
    Choice,
    /// The same with keys to press in place of the words. It lies on nothing
    /// until the pointer is there.
    Keys,
    Switch,
    /// All of a row: its words, and small ones at the right with a mark before
    /// them. It lies on nothing until the pointer or the keyboard is there.
    Row,
    /// The same in small words, for what is seldom wanted.
    Quiet,
    /// A page in the list of them, at this place in it.
    Page(usize),
    /// One of a few side by side. The one that holds lies in a lens.
    Way,
    /// All of a row about something that one can say. One sees its button only
    /// while the pointer or the keyboard is there.
    Phrase,
}

/// What is on it.
#[derive(Default)]
pub struct On {
    pub words: String,
    /// The width of their row, where they go on in the next line. `None`: they are cut.
    pub row: Option<f64>,
    /// Before the words.
    pub sign: Option<Sign>,
    /// In place of the words.
    pub keys: Option<ToPress>,
    pub mark: Option<Mark>,
    pub note: String,
    /// In place of all that.
    pub phrase: Option<Phrase>,
}

/// Where all that is on a row stands.
struct Laid {
    /// They have what the others leave.
    words: NSRect,
    mark: Option<(Mark, NSRect)>,
    note: NSRect,
}

impl On {
    /// What its words have of a row that is so wide.
    fn room(&self, row: f64) -> f64 {
        self.lay(area(0.0, 0.0, row, HEIGHT)).words.size.width
    }

    fn lay(&self, room: NSRect) -> Laid {
        let mut words = room;
        let mut take = |width: f64, gap: f64| {
            words.size.width -= width;
            let taken = area(words.max().x, room.origin.y, width, room.size.height);
            words.size.width -= gap;
            taken
        };
        let width = small().text(&self.note, room.size.width, Theme::default()).size().width;
        let note = match self.mark {
            _ if self.note.is_empty() => take(0.0, 0.0),
            Some(_) => take(width, marks::NEAR),
            None => take(width, GAP),
        };
        let mark = self.mark.map(|mark| (mark, take(marks::SIDE, GAP)));
        Laid { words, mark, note }
    }
}

/// How it is now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    pub is_on: bool,
    /// The pointer is over it, or it is what Return presses.
    pub is_near: bool,
    pub is_down: bool,
    pub is_enabled: bool,
    pub theme: Theme,
}

impl State {
    /// What is under it, unless it rests.
    fn ground(self) -> Option<Shade> {
        match self {
            State { is_down: true, .. } => Some(PRESSED[2]),
            State { is_near: true, .. } => Some(PRESSED[1]),
            _ => None,
        }
    }
}

impl Face {
    fn setting(self) -> Setting {
        let body = Setting::of(Style::Body);
        match self {
            // Of a page only the chosen one is as heavy as that.
            Face::Plain | Face::Choice | Face::Keys | Face::Way | Face::Page(_) => body.weighing(Weight::Medium),
            Face::Primary => body.weighing(Weight::Medium).inked(ON_INK),
            Face::Row | Face::Switch | Face::Phrase => body,
            Face::Quiet => small(),
        }
    }

    fn setting_of(self, on: &On) -> Setting {
        self.setting().wrapped(on.row.is_some())
    }

    /// At both sides of what is on it.
    fn pad(self) -> f64 {
        match self {
            Face::Plain | Face::Primary | Face::Choice => 14.0,
            Face::Row | Face::Quiet | Face::Phrase => 10.0,
            Face::Page(_) | Face::Way => 8.0,
            Face::Keys => 6.0,
            Face::Switch => 0.0,
        }
    }

    /// How far it is drawn over the room that it counts with: of what lies on
    /// nothing one sees only what is on it, until the pointer comes.
    pub fn over(self) -> NSEdgeInsets {
        let (high, wide) = match self {
            Face::Row | Face::Quiet => (4.0, self.pad()),
            Face::Phrase => (5.0, self.pad()),
            // The light around a key, and a little air.
            Face::Keys => (6.0, self.pad()),
            _ => (0.0, 0.0),
        };
        NSEdgeInsets {
            top: high,
            left: wide,
            bottom: high,
            right: wide,
        }
    }

    /// As in a menu, one of them at most is lit.
    pub fn is_row(self) -> bool {
        matches!(self, Face::Row | Face::Quiet)
    }

    /// Pressing one is choosing it in place of another.
    pub fn is_one_of_several(self) -> bool {
        matches!(self, Face::Page(_) | Face::Way)
    }

    /// Of the room that it counts with.
    pub fn size(self, on: &On) -> NSSize {
        let beside = match self {
            Face::Switch => return SWITCH,
            // It has all of the line.
            Face::Phrase => return NSSize::new(0.0, phrase::HIGH),
            Face::Choice | Face::Keys => GAP + OTHERS,
            Face::Page(_) => NAMED - self.pad(),
            Face::Way => SIGN + NEAR,
            _ => 0.0,
        };
        let setting = self.setting_of(on);
        let inside = match (&on.keys, on.row) {
            (Some(keys), _) => NSSize::new(keys::size(keys).width, setting.pitch()),
            (None, Some(row)) => setting.size(&on.words, on.room(row)),
            (None, None) => NSSize::new(setting.width(&on.words), setting.pitch()),
        };
        let around = 2.0 * (self.pad() - self.over().left);
        NSSize::new(beside + inside.width + around, HEIGHT + inside.height - setting.pitch())
    }

    /// Whether its words are cut on a row that is so wide.
    pub fn cuts(self, on: &On, row: f64) -> bool {
        self.setting_of(on)
            .text(&on.words, on.room(row), Theme::default())
            .is_cut()
    }

    /// What the keyboard rings while it is there.
    pub fn outline(self, whole: NSRect) -> Retained<NSBezierPath> {
        match self {
            Face::Keys => plate(whole, LIT),
            Face::Page(_) => plate(whole, PAGE),
            Face::Way => capsule(lens(whole)),
            _ => capsule(whole),
        }
    }

    pub fn draw(self, whole: NSRect, on: &On, state: State) {
        let setting = self.setting_of(on);
        let write = |words: &str, ink: Shade, room: NSRect| {
            let ink = if state.is_enabled { ink } else { ink.faded(DISABLED) };
            setting.inked(ink).write(words, room, state.theme);
        };
        let pad = self.pad();
        let inside = area(
            whole.origin.x + pad,
            whole.origin.y,
            whole.size.width - 2.0 * pad,
            whole.size.height,
        );
        match self {
            Face::Plain | Face::Choice => {
                pill(whole, state.ground().unwrap_or(PRESSED[0]), state.theme);
                let room = if self == Face::Choice { others(inside) } else { inside };
                write(&on.words, setting.ink, room);
            }
            Face::Keys => {
                if let Some(shade) = state.ground() {
                    // Around what is on it, and no farther: a line of words
                    // may stand under the row.
                    let high = on.keys.as_ref().map_or(HEIGHT, |keys| keys::size(keys).height);
                    let less = (whole.size.height - high) / 2.0 - 1.0;
                    let lit = area(whole.origin.x, whole.origin.y + less, whole.size.width, high + 2.0);
                    fill(&self.outline(lit), shade);
                }
                let room = others(inside);
                match &on.keys {
                    Some(keys) => keys::draw(keys, room, state.theme),
                    None => write(&on.words, setting.ink, room),
                }
            }
            Face::Primary => {
                let share = match state {
                    State { is_down: true, .. } => 0.72,
                    State { is_near: true, .. } => 0.86,
                    _ => 1.0,
                };
                fill(&capsule(whole), INK.faded(share));
                write(&on.words, setting.ink, inside);
            }
            Face::Row | Face::Quiet => {
                if let Some(shade) = state.ground() {
                    fill(&plate(whole, LIT), shade);
                }
                // What lights up can be read at least as well as before.
                let ink = state.ground().map_or(PALE, |_| INK.faded(0.8));
                let Laid { words, mark, note } = on.lay(inside);
                small().inked(ink).write(&on.note, note, state.theme);
                if let Some((mark, place)) = mark {
                    marks::draw(mark, place);
                }
                let ink = if self == Face::Quiet { ink } else { setting.ink };
                write(&on.words, ink, words);
            }
            Face::Page(place) => {
                let (shade, weight) = match state {
                    State { is_on: true, .. } => (Some(CHOSEN), Weight::Medium),
                    State { is_down: true, .. } => (Some(CHOSEN), Weight::Regular),
                    State { is_near: true, .. } => (Some(PRESSED[0]), Weight::Regular),
                    _ => (None, Weight::Regular),
                };
                if let Some(shade) = shade {
                    fill(&self.outline(whole), shade);
                }
                if state.is_on && state.theme.is_strong {
                    edged(whole, |area| self.outline(area));
                }
                if let Some(sign) = on.sign {
                    tile::draw(sign, place, whole, TILE);
                }
                let left = whole.origin.x + NAMED;
                let room = area(left, whole.origin.y, inside.max().x - left, whole.size.height);
                setting.weighing(weight).write(&on.words, room, state.theme);
            }
            Face::Way => {
                if state.is_on {
                    glowing(SHADOW, 3.0, 1.0, || fill(&self.outline(whole), LENS));
                    if state.theme.is_strong {
                        edged(lens(whole), capsule);
                    }
                }
                let is_clear = state.is_on || state.is_near || state.is_down;
                let ink = if is_clear { INK } else { INK.faded(0.78) };
                let wide = setting.width(&on.words).min(inside.size.width - SIGN - NEAR);
                let left = inside.mid().x - (SIGN + NEAR + wide) / 2.0;
                let at = |left: f64, wide: f64| area(left, whole.origin.y, wide, whole.size.height);
                if let Some(sign) = on.sign {
                    signs::draw(sign, at(left, SIGN), SIGN, ink);
                }
                write(&on.words, ink, at(left + SIGN + NEAR, wide));
            }
            Face::Switch => switch(whole, state),
            Face::Phrase => {
                if let Some(phrase) = &on.phrase {
                    phrase::draw(phrase, whole, inside, state);
                }
            }
        }
    }
}

/// What words lie on that one can press.
pub fn pill(whole: NSRect, shade: Shade, theme: Theme) {
    fill(&capsule(whole), shade);
    if theme.is_strong {
        edged(whole, capsule);
    }
}

fn lens(whole: NSRect) -> NSRect {
    let NSRect { origin, size } = whole;
    let [wide, high] = AROUND;
    area(
        origin.x + wide,
        origin.y + high,
        size.width - 2.0 * wide,
        size.height - 2.0 * high,
    )
}

/// The sign that there are others, and what is left of the room before it.
fn others(room: NSRect) -> NSRect {
    let NSRect { origin, size } = room;
    if let Some(others) = symbol("chevron.up.chevron.down", 9.5) {
        put(
            &others,
            PALE,
            area(room.max().x - OTHERS, origin.y, OTHERS, size.height),
        );
    }
    area(origin.x, origin.y, size.width - GAP - OTHERS, size.height)
}

fn small() -> Setting {
    Setting::of(Style::Label)
}

fn switch(whole: NSRect, state: State) {
    let track = within(whole, 1.0);
    match state.is_on {
        true => blend(&capsule(track), &lit()[..3], 0.0),
        false => fill(&capsule(track), PRESSED[1]),
    }
    if state.theme.is_strong {
        edged(track, capsule);
    }
    // It gets longer under the finger.
    let height = track.size.height - 4.0;
    let long = height + if state.is_down { 8.0 } else { 5.0 };
    let left = match state.is_on {
        true => track.max().x - 2.0 - long,
        false => track.origin.x + 2.0,
    };
    let knob = area(left, track.origin.y + 2.0, long, height);
    glowing(SHADOW, 3.0, 1.0, || fill(&capsule(knob), KNOB));
}
