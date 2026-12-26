//! A small picture of the screen, from its file.

use std::fs;

use dardo_stage::upright;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSBitmapImageRep, NSCompositingOperation};
use objc2_foundation::{NSData, NSRect, NSSize, NSString};

use super::drawn::Drawn;
use super::look::{LINE, Theme};
use super::plates::edged;
use super::shapes::{clipped, plate, rim};

/// No larger than this, in points.
const ROOM: NSSize = NSSize::new(320.0, 240.0);
/// So many of its pixels lie on a point, or more: it is never blown up.
const PIXELS: f64 = 2.0;
const ROUND: f64 = 8.0;

/// `heard`: what it is, for who hears it. `None`: it is not there any more.
pub fn photo(path: &str, heard: &str, mtm: MainThreadMarker) -> Option<Retained<Drawn>> {
    let file = fs::read(path).ok()?;
    let picture = NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(&file))?;
    let view = Drawn::new(size(&picture), 0.0, mtm);
    view.setAccessibilityElement(true);
    view.setAccessibilityLabel(Some(&NSString::from_str(heard)));
    view.show(Box::new(move |whole| {
        let shape = |area: NSRect| plate(area, ROUND);
        let draw = || {
            // SAFETY: it needs no hints.
            unsafe {
                picture.drawInRect_fromRect_operation_fraction_respectFlipped_hints(
                    whole,
                    NSRect::ZERO,
                    NSCompositingOperation::SourceOver,
                    1.0,
                    true,
                    None,
                )
            };
        };
        clipped(&shape(whole), || upright(whole, draw));
        // A white page has no edge on a white plate.
        match Theme::now().is_strong {
            true => edged(whole, shape),
            false => rim(whole, shape, &[LINE, LINE], 0.0, 1.0),
        }
    }));
    Some(view)
}

fn size(picture: &NSBitmapImageRep) -> NSSize {
    let [wide, high] = [picture.pixelsWide(), picture.pixelsHigh()].map(|pixels| pixels as f64);
    let share = (ROOM.width / wide).min(ROOM.height / high).min(1.0 / PIXELS);
    NSSize::new((wide * share).round(), (high * share).round())
}
