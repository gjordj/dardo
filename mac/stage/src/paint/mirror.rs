//! Where one reads from the right, all stands as in a mirror. What never turns, such as
//! letters, keys and the logo, stands upright in it.

use objc2_app_kit::NSGraphicsContext;
use objc2_core_graphics::CGContext;
use objc2_foundation::NSRect;

use super::pixels::Pixels;
use crate::shapes::kept;

/// Paints with AppKit what is in a room, as one sees it in a mirror.
pub fn mirrored(room: NSRect, paint: impl FnOnce()) {
    kept(|| {
        if let Some(here) = NSGraphicsContext::currentContext() {
            let here = here.CGContext();
            CGContext::translate_ctm(Some(&here), room.min().x + room.max().x, 0.0);
            CGContext::scale_ctm(Some(&here), -1.0, 1.0);
        }
        paint();
    });
}

/// In its room, whether that is seen in a mirror or not.
pub fn upright(room: NSRect, paint: impl FnOnce()) {
    match Pixels::here().are_mirrored() {
        true => mirrored(room, paint),
        false => paint(),
    }
}

#[cfg(test)]
mod tests {
    use objc2_app_kit::NSBezierPath;

    use super::super::picture::painted;
    use super::*;
    use crate::geometry::Size;
    use crate::shapes::{area, cast, fill, plate};
    use crate::theme::BLACK;

    fn whole() -> NSRect {
        area(0.0, 0.0, 100.0, 20.0)
    }

    /// The first point that has ink and the last one, along the middle.
    fn ink(paint: impl FnOnce()) -> [usize; 2] {
        let row = painted(Size::new(100.0, 20.0), 1.0, paint).swap_remove(10);
        let has_ink = |ink: &u8| *ink > 90;
        [row.iter().position(has_ink), row.iter().rposition(has_ink)].map(|place| place.expect("it is seen"))
    }

    fn block(x: f64, wide: f64) {
        fill(&NSBezierPath::bezierPathWithRect(area(x, 0.0, wide, 20.0)), BLACK);
    }

    #[test]
    fn what_is_upright_has_the_same_room_in_a_mirror_and_is_not_turned() {
        // At the left end of a room from 10 to 40.
        let sign = || upright(area(10.0, 0.0, 30.0, 20.0), || block(10.0, 5.0));
        assert_eq!(ink(sign), [10, 14]);
        assert_eq!(ink(|| mirrored(whole(), || block(10.0, 5.0))), [85, 89]);
        assert_eq!(
            ink(|| mirrored(whole(), sign)),
            [60, 64],
            "its room is from 60 to 90 there"
        );
    }

    #[test]
    fn a_shadow_falls_under_what_casts_it_in_a_mirror_too() {
        let shadow = || {
            let tile = area(10.0, 2.0, 30.0, 6.0);
            cast(tile, |area| plate(area, 1.0), BLACK, 0.0, 6.0);
        };
        let [from, to] = ink(shadow);
        assert!((9..=11).contains(&from) && (38..=40).contains(&to), "{from} {to}");
        let [from, to] = ink(|| mirrored(whole(), shadow));
        assert!((59..=61).contains(&from) && (88..=90).contains(&to), "{from} {to}");
    }
}
