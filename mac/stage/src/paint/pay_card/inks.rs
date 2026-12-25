//! What the card is made of. Its arrow has the light of the brand; where that lies on white it
//! is a little deeper.

use dardo_system::Point;
use objc2::rc::Retained;
use objc2_quartz_core::CAGradientLayer;

use super::{AREA, SIZE};
use crate::colour::Colour;
use crate::geometry::Size;
use crate::paint::canvas::{Canvas, locate};
use crate::theme::Look;

pub(super) const WAITS_ON_LIGHT: [u32; 5] = [0xFFD27A, 0xFFB648, 0xFF9A42, 0xFB7A4C, 0xEA5C94];
pub(super) const OFF_ON_LIGHT: [u32; 5] = [0xC3CAD8, 0xA3ADBF, 0x8A94A8, 0x747E93, 0x626B80];

/// Of its echo while it waits, in dark and in light.
const WARM: [[u32; 4]; 2] = [
    [0xFFE2A8, 0xFFB648, 0xFF8A55, 0xF0689E],
    [0xF0A020, 0xF08A1E, 0xF0693C, 0xE0508C],
];
/// Of the edge of its other side.
const BACK_RIM: [f64; 3] = [0.60, 0.18, 0.35];

fn pick<T: Copy>(look: Look, [dark, light]: [T; 2]) -> T {
    if look.is_dark { dark } else { light }
}

pub(super) fn warm(look: Look) -> [Colour; 4] {
    pick(look, WARM).map(Colour::hex)
}

/// Of the light that goes with the time, and of the echo from then on.
pub(super) fn cold(look: Look) -> [Colour; 4] {
    let [_, light @ ..] = crate::brand::LIGHT;
    pick(look, [light, crate::brand::PEN]).map(Colour::hex)
}

/// Of what matters less on its front, which is darker than glass.
pub(super) fn pale(look: Look) -> Colour {
    match look {
        Look { is_strong: true, .. } => look.ink(),
        Look { is_dark: true, .. } => Colour::hex(0xC2C7D3),
        _ => look.pale(),
    }
}

pub(super) fn back_rim() -> [Colour; 3] {
    BACK_RIM.map(|share| crate::theme::WHITE.faded(share))
}

/// Its edge, five times one behind the other: that is how thick it is.
pub(super) fn plate(canvas: Canvas) -> Retained<CAGradientLayer> {
    let [end, near, middle] = pick(
        canvas.look,
        [[0x9AA4D8, 0x5E6694, 0xC9D0F4], [0xFFFFFF, 0xAAB3D4, 0xFFFFFF]],
    )
    .map(Colour::hex);
    let plate = canvas.gradient(AREA, &[end, near, middle, near, end], (0.0, 0.5), (1.0, 0.5));
    locate(&plate, &[0.0, 0.2, 0.5, 0.8, 1.0]);
    plate
}

/// What its front is made of: a sheet, and light on it from the upper left.
pub(super) fn front(canvas: Canvas) -> [Retained<CAGradientLayer>; 2] {
    let sheet = pick(
        canvas.look,
        [[0x242734, 0x14151D, 0x0C0D13], [0xFBFCFF, 0xECEFF9, 0xD9DEEE]],
    );
    let sheet = slanted(canvas, AREA, 158.0, &sheet.map(Colour::hex));
    locate(&sheet, &[0.0, 0.52, 1.0]);
    let light = pick(canvas.look, [0x343849, 0xFFFFFF]);
    let light = glow(canvas, (0.08, -0.10), (0.90, 1.20), light, &[(0.0, 1.0), (0.6, 0.0)]);
    [sheet, light]
}

/// What its other side is made of: all of Dardo's light. White words can be read anywhere on it.
pub(super) fn back(canvas: Canvas) -> [Retained<CAGradientLayer>; 3] {
    const LIGHT: [u32; 7] = [0x2F62FF, 0x3B5EFF, 0x455BFF, 0x4D57FF, 0x5E56FF, 0x6E55FF, 0x7C54FF];
    [
        slanted(canvas, AREA, 118.0, &LIGHT.map(Colour::hex)),
        glow(
            canvas,
            (1.04, 1.08),
            (0.80, 1.20),
            0xE864CE,
            &[(0.0, 0.88), (0.38, 0.38), (0.70, 0.0)],
        ),
        glow(
            canvas,
            (0.04, 0.0),
            (0.95, 0.90),
            0x40C4FF,
            &[(0.0, 0.92), (0.34, 0.42), (0.66, 0.0)],
        ),
    ]
}

/// The light that goes over it: wider than it is high, a little aslant.
pub(super) fn gleam(canvas: Canvas, is_back: bool) -> Retained<CAGradientLayer> {
    let is_bright = !is_back && !canvas.look.is_dark;
    let area = Size::new(240.0, 1.4 * SIZE.h).at(0.0, -0.2 * SIZE.h);
    let white = |share: f64| crate::theme::WHITE.faded(share);
    let (lit, places): (&[f64], &[f64]) = match is_bright {
        true => (&[0.0, 0.70, 0.0], &[0.10, 0.50, 0.90]),
        false => (&[0.0, 0.10, 0.15, 0.10, 0.0], &[0.10, 0.46, 0.50, 0.54, 0.90]),
    };
    let lit: Vec<Colour> = lit.iter().map(|share| white(*share)).collect();
    let gleam = slanted(canvas, area, 100.0, &lit);
    locate(&gleam, places);
    gleam
}

/// From one end to the other at an angle: clockwise, from straight up.
fn slanted(canvas: Canvas, area: dardo_system::Rect, degrees: f64, colours: &[Colour]) -> Retained<CAGradientLayer> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    // So long that both its ends begin in a corner.
    let half = ((area.w * sin).abs() + (area.h * cos).abs()) / 2.0;
    let (x, y) = (sin * half / area.w, -cos * half / area.h);
    canvas.gradient(area, colours, (0.5 - x, 0.5 - y), (0.5 + x, 0.5 + y))
}

/// Around a place, so far to its sides and up and down: shares of the card. `fades`: how much of
/// it is where.
fn glow(
    canvas: Canvas,
    middle: (f64, f64),
    reach: (f64, f64),
    colour: u32,
    fades: &[(f64, f64)],
) -> Retained<CAGradientLayer> {
    let size = Size::new(2.0 * reach.0 * SIZE.w, 2.0 * reach.1 * SIZE.h);
    let area = size.around(Point::new(middle.0 * SIZE.w, middle.1 * SIZE.h));
    let colours: Vec<Colour> = fades
        .iter()
        .map(|(_, share)| Colour::hex(colour).faded(*share))
        .collect();
    let light = canvas.radial(area, &colours);
    locate(&light, &fades.iter().map(|(place, _)| *place).collect::<Vec<f64>>());
    light
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colour::contrast;
    use crate::theme::WHITE;

    #[test]
    fn what_is_written_on_it_can_be_read() {
        for (is_dark, sheet) in [
            (true, [0x343849, 0x242734, 0x0C0D13]),
            (false, [0xFFFFFF, 0xECEFF9, 0xD9DEEE]),
        ] {
            let look = Look {
                is_dark,
                ..Look::default()
            };
            for ground in sheet.map(Colour::hex) {
                assert!(contrast(look.ink(), ground) >= 10.0);
                assert!(contrast(pale(look), ground) >= 4.5, "{ground:?}");
            }
        }
        // The lightest of it is behind no word.
        assert!(contrast(WHITE, Colour::hex(0x3B5EFF)) >= 4.5);
    }
}
