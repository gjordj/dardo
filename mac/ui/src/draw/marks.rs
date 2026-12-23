//! What a row says without words.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSAccessibility;
use objc2_foundation::{NSRect, NSSize, NSString};

use super::dart;
use super::drawn::Drawn;
use super::look::{AMBER, PALE, lit};
use super::make;
use super::shapes::{area, blend, capsule, glowing};
use super::symbols::{put, symbol};
use crate::page::Mark;

pub const SIDE: f64 = 16.0;
/// From a mark to the words that it is about.
pub const NEAR: f64 = 6.0;
/// Of the dart before the words.
const DART: f64 = 18.0;
const GLOW: f64 = 4.0;
/// Of the light of what goes on.
const DOT: f64 = 9.0;

/// `begins`: a row begins with it, where words would have their first letter.
pub fn make(mark: Mark, begins: bool, mtm: MainThreadMarker) -> Retained<Drawn> {
    match mark {
        Mark::Dart(_) => make::dart(NSSize::new(DART, DART), mtm),
        Mark::Runs if begins => Drawn::new(NSSize::new(DOT, SIDE), GLOW, mtm),
        _ => Drawn::new(NSSize::new(SIDE, SIDE), GLOW, mtm),
    }
}

/// What one hears of it. The words beside a dart say what that says.
pub fn spoken(mark: Mark) -> &'static str {
    match mark {
        Mark::Runs => "Goes on",
        Mark::Done => "Done",
        Mark::Failed => "Not done",
        Mark::Dart(_) => "",
    }
}

pub fn show(view: &Drawn, mark: Mark) {
    view.show(Box::new(move |area| draw(mark, area)));
    let says = spoken(mark);
    view.setAccessibilityElement(!says.is_empty());
    view.setAccessibilityLabel(Some(&NSString::from_str(says)));
}

/// In the middle of an area.
pub fn draw(mark: Mark, whole: NSRect) {
    let sign = |name: &str, ink| {
        if let Some(sign) = symbol(name, 11.0) {
            put(&sign, ink, whole);
        }
    };
    match mark {
        Mark::Done => sign("checkmark", PALE),
        Mark::Failed => sign("xmark", AMBER),
        Mark::Dart(light) => dart::draw(whole, DART, light),
        Mark::Runs => {
            let middle = whole.mid();
            let dot = capsule(area(middle.x - DOT / 2.0, middle.y - DOT / 2.0, DOT, DOT));
            glowing(lit()[1].faded(0.8), GLOW, 0.0, || super::shapes::fill(&dot, lit()[1]));
            blend(&dot, &lit()[..3], 45.0);
        }
    }
}
