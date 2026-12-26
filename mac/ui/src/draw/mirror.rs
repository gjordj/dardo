//! Where one reads from the right, a window is as in a mirror. AppKit turns what it places
//! itself, and here is what we place and draw. It does not hand on from a view to those that
//! are in it from which side one reads.

use dardo_stage::mirrored;
use objc2_app_kit::{NSTextField, NSUserInterfaceLayoutDirection, NSView};
use objc2_foundation::{NSPoint, NSRect};

use super::field;
use super::menu::Menu;
use super::ways::Ways;
use super::well::Well;

pub fn is_from_right(view: &NSView) -> bool {
    view.userInterfaceLayoutDirection() == NSUserInterfaceLayoutDirection::RightToLeft
}

/// What the arrow to the right does: 1 goes on, and -1 goes back.
pub fn right(view: &NSView) -> i8 {
    if is_from_right(view) { -1 } else { 1 }
}

/// From now on one reads a view, and all that is in it, from this side.
pub fn turn(view: &NSView, is_from_right: bool) {
    let side = match is_from_right {
        true => NSUserInterfaceLayoutDirection::RightToLeft,
        false => NSUserInterfaceLayoutDirection::LeftToRight,
    };
    // Which side a new one has is up to the language of the Mac.
    let is_other = view.userInterfaceLayoutDirection() != side;
    if is_other {
        view.setUserInterfaceLayoutDirection(side);
        view.setNeedsLayout(true);
        view.setNeedsDisplay(true);
        if let Some(ways) = view.downcast_ref::<Ways>() {
            ways.place();
        } else if let Some(menu) = view.downcast_ref::<Menu>() {
            menu.fill_again();
        } else if let Some(field) = view.downcast_ref::<NSTextField>() {
            field::begin(field);
        }
    }
    view.subviews().iter().for_each(|part| turn(&part, is_from_right));
    // After what is in it.
    if let Some(well) = view.downcast_ref::<Well>().filter(|_| is_other) {
        well.place();
    }
}

/// All that a view draws, as if one read from the left.
pub fn draw_as_read(view: &NSView, draw: impl FnOnce()) {
    draw_from(is_from_right(view), view.bounds(), draw);
}

/// The same for what is in a picture.
pub fn draw_from(is_from_right: bool, room: NSRect, draw: impl FnOnce()) {
    match is_from_right {
        true => mirrored(room, draw),
        false => draw(),
    }
}

/// Where a part of a view is, that is told as if one read from the left. `wide`: the view.
pub fn seen(view: &NSView, wide: f64, part: NSRect) -> NSRect {
    let left = match is_from_right(view) {
        true => wide - part.max().x,
        false => part.min().x,
    };
    NSRect::new(NSPoint::new(left, part.min().y), part.size)
}
