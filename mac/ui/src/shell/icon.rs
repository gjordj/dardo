//! The dart in the menu bar, and at its right how much of the user's plan is used.

use std::cell::Cell;

use dardo_app::Status;
use dardo_stage::brand::NAME;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{
    NSAccessibility, NSButton, NSCellImagePosition, NSEventMask, NSFont, NSFontWeightRegular, NSSquareStatusItemLength,
    NSStatusBarButton, NSStatusItem, NSVariableStatusItemLength, NSWindowOcclusionState,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::draw::{Act, Sign, Target, icon};
use crate::own::Todo;
use crate::page::button;
use crate::place::Display;

pub struct Icon {
    /// They are there for as long as somebody holds them.
    item: Retained<NSStatusItem>,
    _target: Retained<Target>,
    button: Retained<NSStatusBarButton>,
    status: Cell<Option<Status>>,
}

impl Icon {
    pub fn new(item: Retained<NSStatusItem>, act: &Act, mtm: MainThreadMarker) -> Option<Icon> {
        let shown = item.button(mtm)?;
        let click = button(NAME, |own| own.todo.push(Todo::Toggle));
        let target = Target::new(click.kind, act.clone(), mtm);
        // SAFETY: the target has that method, and is held next to the button.
        unsafe {
            shown.setTarget(Some(&target));
            shown.setAction(Some(sel!(act:)));
        }
        shown.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
        put_beside(&shown, "");
        Some(Icon {
            item,
            _target: target,
            button: shown,
            status: Cell::new(None),
        })
    }

    /// `how`: the same in words, for who does not see it. `used`: what stands at its
    /// right, and what that means.
    pub fn show(&self, status: Status, how: &str, used: Option<&(String, String)>) {
        if self.status.replace(Some(status)) != Some(status) {
            self.button.setImage(Some(&icon(sign(status))));
        }
        let (number, means) = used.map_or(("", None), |(number, means)| (&**number, Some(&**means)));
        if self.button.title().to_string() != number {
            put_beside(&self.button, number);
            self.item.setLength(match number {
                "" => NSSquareStatusItemLength,
                _ => NSVariableStatusItemLength,
            });
        }
        if self.button.toolTip().map(|tip| tip.to_string()).as_deref() != means {
            self.button.setToolTip(means.map(NSString::from_str).as_deref());
        }
        let how = how.to_lowercase();
        let words: Vec<&str> = [NAME, &how].into_iter().chain(means).collect();
        self.button
            .setAccessibilityLabel(Some(&NSString::from_str(&words.join(", "))));
    }

    /// Of the dart, and the display where the user can see it. `None`: macOS had no
    /// room for it.
    pub fn place(&self, all: &[Display]) -> Option<(NSRect, Display)> {
        let window = self.button.window()?;
        if !window.occlusionState().contains(NSWindowOcclusionState::Visible) {
            return None;
        }
        let on_screen = |area| window.convertRectToScreen(self.button.convertRect_toView(area, None));
        let whole = self.button.bounds();
        let display = all.iter().find(|display| display.shows(on_screen(whole)))?;
        let picture = self.button.cell().map(|cell| cell.imageRectForBounds(whole));
        Some((on_screen(column(whole, picture.unwrap_or(whole))), *display))
    }
}

/// All that one sees of it.
#[cfg(any(test, feature = "testing"))]
pub fn dress(button: &NSButton, status: Status, number: &str) {
    button.setImage(Some(&icon(sign(status))));
    put_beside(button, number);
}

/// Nothing stands beside the dart when `number` is empty. It has the letters of the menu
/// bar, and digits of one width: nothing moves when it goes up.
pub fn put_beside(button: &NSButton, number: &str) {
    button.setImagePosition(match number {
        "" => NSCellImagePosition::ImageOnly,
        _ => NSCellImagePosition::ImageLeading,
    });
    let size = NSFont::menuBarFontOfSize(0.0).pointSize();
    // SAFETY: a constant of AppKit.
    let weight = unsafe { NSFontWeightRegular };
    button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(size, weight)));
    button.setTitle(&NSString::from_str(number));
}

/// What hangs from the icon hangs from its dart, however wide the rest is. `picture`: where
/// that is in it.
fn column(whole: NSRect, picture: NSRect) -> NSRect {
    let is_in = whole.min().x <= picture.min().x && picture.max().x <= whole.max().x;
    if !is_in || picture.size.width <= 0.0 {
        return whole;
    }
    NSRect::new(
        NSPoint::new(picture.min().x, whole.min().y),
        NSSize::new(picture.size.width, whole.size.height),
    )
}

fn sign(status: Status) -> Sign {
    match status {
        Status::Ready => Sign::Ready,
        Status::Listening => Sign::Hears,
        Status::Thinking | Status::Working => Sign::Works,
        Status::NeedsYou | Status::Asking => Sign::Waits,
        Status::Offline => Sign::Offline,
        Status::Starting | Status::Paused => Sign::Off,
    }
}

#[cfg(test)]
mod tests {
    use dardo_app::{Talk, View};
    use dardo_protocol::Label;

    use super::*;

    #[test]
    fn what_hangs_from_it_hangs_from_the_dart() {
        let area = |x: f64, y: f64, wide: f64, high: f64| NSRect::new(NSPoint::new(x, y), NSSize::new(wide, high));
        let whole = area(0.0, 0.0, 62.0, 24.0);
        assert_eq!(column(whole, area(5.0, 3.0, 18.0, 18.0)), area(5.0, 0.0, 18.0, 24.0));
        // AppKit does not say where it is.
        for unknown in [NSRect::ZERO, area(50.0, 3.0, 18.0, 18.0), area(-4.0, 3.0, 18.0, 18.0)] {
            assert_eq!(column(whole, unknown), whole);
        }
    }

    #[test]
    fn it_says_how_things_are() {
        let live = Talk::Live {
            with: "Gemini".into(),
            fps: None,
        };
        let on_a_call = Talk::Waits("Zoom uses the microphone".into());
        for (doing, talk, says) in [
            (Label::Listening, Talk::Off, Sign::Ready),
            (Label::Listening, on_a_call, Sign::Ready),
            (Label::Listening, Talk::Held, Sign::Hears),
            (Label::Paused, live, Sign::Hears),
            (Label::Thinking, Talk::Off, Sign::Works),
            (Label::Working, Talk::Off, Sign::Works),
            (Label::Asking, Talk::Off, Sign::Waits),
            (Label::Paused, Talk::Off, Sign::Off),
        ] {
            let doing = Some(doing);
            let view = View {
                doing,
                talk,
                ..View::default()
            };
            assert_eq!(sign(view.status()), says, "{doing:?}");
        }
        assert_eq!(sign(Status::NeedsYou), Sign::Waits);
        assert_eq!(sign(Status::Offline), Sign::Offline);
        assert_eq!(sign(View::default().status()), Sign::Off, "it starts");
    }
}
