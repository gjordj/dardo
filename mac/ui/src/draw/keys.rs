//! Keys: those to press, with the light around one to press twice and "×2" after
//! it, and those that were pressed.

use dardo_stage::keys::{Keys, LARGE};
use dardo_stage::lettering::{BODY, Weight};
use dardo_stage::upright;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSAccessibility;
use objc2_foundation::{NSAttributedString, NSRect, NSSize, NSString};

use super::drawn::Drawn;
use super::look::{Theme, lit};
use super::mirror::draw_from;
use super::pictured::pictured;
use super::shapes::{area, rim, within};
use super::words::Setting;
use crate::page::{Style, ToPress};

/// With a mark for the left before it: where one reads from the right it would
/// be "2×".
const TWICE: &str = "\u{200E}×2";

/// Between a word and what is beside it.
pub const GAP: f64 = 7.0;
/// The light goes out from a key two times: how far, and how much of it.
const WAVES: [(f64, f64); 2] = [(LIGHT, 0.40), (3.0, 0.95)];
const LIGHT: f64 = 6.0;
const WAVE: f64 = 1.25;
/// And so far goes the shadow of one without it.
const SHADOW: f64 = 3.0;
/// Beside the words of a row there is no more room than this for the keys.
const ROOM: f64 = 100.0;

/// Where each part is, from the left.
struct Laid {
    keys: [f64; 2],
    twice: Option<f64>,
    width: f64,
}

fn lay(ToPress { keys, has_light, .. }: &ToPress) -> Laid {
    let light = if *has_light { LIGHT } else { 0.0 };
    let to = light + LARGE.width(keys);
    let twice = matches!(keys, Keys::Twice(_)).then_some(to + light + GAP);
    Laid {
        keys: [light, to],
        twice,
        width: twice.map_or(to, |twice| twice + words().width(TWICE)),
    }
}

/// Whether there is room for them in a row.
pub fn fit(press: &ToPress) -> bool {
    LARGE.width(&press.keys) <= ROOM
}

/// With what goes over the edges of a key.
pub fn size(press: &ToPress) -> NSSize {
    let over = if press.has_light { LIGHT } else { SHADOW };
    NSSize::new(lay(press).width, LARGE.high + 2.0 * over)
}

/// From the left of a room, in the middle of its height.
pub fn draw(press: &ToPress, room: NSRect, theme: Theme) {
    let laid = lay(press);
    let at = |from: f64, to: f64, high: f64| {
        let (left, top) = (room.origin.x + from, room.mid().y - high / 2.0);
        area(left, top, to - from, high)
    };
    let [from, to] = laid.keys;
    let keys = at(from, to, LARGE.high);
    draw_all(&press.keys, keys, theme);
    if press.has_light {
        draw_light(keys);
    }
    if let Some(twice) = laid.twice {
        words().write(TWICE, at(twice, laid.width, room.size.height), theme);
    }
}

/// For one of a list, with the words that say what to do with them: "Press". Its middle
/// is that of capitals beside it.
pub fn picture(press: &ToPress, is_from_right: bool) -> Retained<NSAttributedString> {
    let [before, after] = press.how.map(str::trim);
    let beside = |said: &str| {
        if said.is_empty() {
            0.0
        } else {
            words().width(said) + GAP
        }
    };
    let NSSize { width, height } = size(press);
    let (from, more) = (beside(before), beside(after));
    let to = from + width;
    let down = (height - BODY.capitals()) / 2.0;
    let press = press.clone();
    pictured(NSSize::new(to + more, height), down, move |whole| {
        let theme = Theme::now();
        let room = |left: f64, wide: f64| area(whole.origin.x + left, whole.origin.y, wide, height);
        draw_from(is_from_right, whole, || {
            words().write(before, room(0.0, from), theme);
            draw(&press, room(from, width), theme);
            if more > 0.0 {
                words().write(after, room(to + GAP, more - GAP), theme);
            }
        });
    })
}

/// In a row, among its words. `heard`: what one hears of them.
pub fn among(keys: &Keys, heard: &str, mtm: MainThreadMarker) -> Retained<Drawn> {
    let view = Drawn::new(NSSize::new(LARGE.width(keys), LARGE.high), SHADOW, mtm);
    view.setAccessibilityElement(true);
    view.setAccessibilityLabel(Some(&NSString::from_str(heard)));
    let keys = keys.clone();
    view.show(Box::new(move |whole| {
        draw_all(&keys, within(whole, SHADOW), Theme::now())
    }));
    view
}

/// In the order that they have on a keyboard, from whichever side one reads.
fn draw_all(keys: &Keys, room: NSRect, Theme { is_dark, is_strong }: Theme) {
    upright(room, || LARGE.draw(keys, room.origin, is_dark, is_strong));
}

fn draw_light(key: NSRect) {
    for (far, share) in WAVES {
        let colours = lit().map(|colour| colour.faded(share));
        rim(within(key, -far), |area| LARGE.around(area), &colours, 45.0, WAVE);
    }
}

/// As large as the name of their row.
fn words() -> Setting {
    Setting::of(Style::Body).weighing(Weight::Medium)
}
