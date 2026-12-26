//! The dart, in its light.

use dardo_stage::{dart, upright};
use objc2::rc::Retained;
use objc2_app_kit::{NSAffineTransformNSAppKitAdditions, NSBezierPath};
use objc2_foundation::{NSAffineTransform, NSRect};

use super::look::{self, KNOB, RIM, SOLID, Shade, WRONG};
use super::shapes::{self, blend, capsule, fill, glowing, rim};
use super::symbols::{put, symbol};
use crate::page::Light;

/// From the tip to the tail.
const DOWN: f64 = 45.0;
/// The small round sign beside a dart that is 1 large: how far it is from the
/// left and from the top of that, how large it is, and what is in it.
const BESIDE: (f64, f64) = (0.55, -0.3);
const ROUND: f64 = 0.65;
const NO_INTERNET: (&str, f64) = ("wifi.slash", 0.35);

/// In the middle of an area, so large. It points up to the left from whichever side one reads.
pub fn draw(area: NSRect, side: f64, light: Light) {
    let place = square(area, side);
    let [dart, needle] = [dart::dart(), dart::needle()].map(|path| NSBezierPath::bezierPathWithCGPath(&path));
    upright(place, || {
        lit(
            &placed(&dart, place, dart::SIDE),
            &placed(&needle, place, dart::SIDE),
            light,
            0.3 * side,
        );
        if light == Light::Offline {
            no_internet(place, side);
        }
    });
}

/// As the companion has it over the screen.
fn no_internet(dart: NSRect, side: f64) {
    let (across, down) = BESIDE;
    let (left, top) = (dart.origin.x + across * side, dart.origin.y + down * side);
    let round = shapes::area(left, top, ROUND * side, ROUND * side);
    fill(&capsule(round), SOLID);
    rim(round, capsule, &RIM, 90.0, 0.5);
    let (name, points) = NO_INTERNET;
    if let Some(sign) = symbol(name, points * side) {
        put(&sign, WRONG, round);
    }
}

/// `glow`: how far its light reaches.
fn lit(dart: &NSBezierPath, needle: &NSBezierPath, light: Light, glow: f64) {
    let colours = look::light(light);
    let share = match light {
        Light::Usual | Light::Waits | Light::Offline => 0.45,
        Light::Bright => 0.9,
        Light::Off => 0.0,
    };
    if glow > 0.0 && share > 0.0 {
        glowing(colours[2].faded(share), glow, 0.0, || fill(dart, colours[2]));
    }
    blend(dart, &colours, DOWN);
    let ray: [Shade; 5] = [KNOB, KNOB, KNOB, colours[1], colours[3].faded(0.3)];
    blend(needle, &ray, DOWN);
}

fn square(area: NSRect, side: f64) -> NSRect {
    let middle = area.mid();
    shapes::area(middle.x - side / 2.0, middle.y - side / 2.0, side, side)
}

/// `high`: how high the room is that the path was drawn in.
fn placed(path: &NSBezierPath, area: NSRect, high: f64) -> Retained<NSBezierPath> {
    let place = NSAffineTransform::transform();
    place.translateXBy_yBy(area.origin.x, area.origin.y);
    place.scaleBy(area.size.height / high);
    place.transformBezierPath(path)
}

#[cfg(test)]
mod tests {
    use block2::RcBlock;
    use objc2_app_kit::{NSBitmapImageRep, NSImage};
    use objc2_foundation::NSSize;

    use super::*;

    /// How much is covered at a place in a square of 40, with a dart of 20 in
    /// its middle.
    fn ink(light: Light, x: isize, y: isize) -> f64 {
        let draw = RcBlock::new(move |area: NSRect| {
            draw(area, 20.0, light);
            true.into()
        });
        let picture = NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(40.0, 40.0), true, &draw);
        let picture = NSBitmapImageRep::imageRepWithData(&picture.TIFFRepresentation().unwrap()).unwrap();
        let pixels = picture.pixelsWide() / 40;
        picture.colorAtX_y(x * pixels, y * pixels).unwrap().alphaComponent()
    }

    #[test]
    fn without_internet_it_has_a_small_sign_beside_it() {
        let above_the_wing = |light| ink(light, 29, 7);
        assert!(above_the_wing(Light::Offline) > 0.9);
        assert!(above_the_wing(Light::Bright) < 0.5);
        assert!(ink(Light::Bright, 17, 17) > 0.9, "that is the dart");
    }
}
