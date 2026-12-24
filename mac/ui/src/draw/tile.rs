//! The small tile that the sign of a page is on, in the list of them.

use objc2_foundation::NSRect;

use super::look::{DOWN, KNOB, Shade, TILE_RIM, TILE_SHADOW};
use super::shapes::{area, blend, cast, plate, rim};
use super::signs;
use crate::page::Sign;

const SIDE: f64 = 24.0;
const ROUND: f64 = 7.0;
const SIGN: f64 = 15.0;

/// So far from the upper left corner of an area. `place`: in the list, down which the
/// light goes from one tile to the next.
pub fn draw(sign: Sign, place: usize, whole: NSRect, [left, top]: [f64; 2]) {
    let tile = area(whole.origin.x + left, whole.origin.y + top, SIDE, SIDE);
    let shape = |area: NSRect| plate(area, ROUND);
    let light: [Shade; 2] = DOWN[place % DOWN.len()];
    cast(tile, shape, TILE_SHADOW, 2.0, 1.0);
    blend(&shape(tile), &light, 90.0);
    rim(tile, shape, &TILE_RIM, 90.0, 0.75);
    signs::draw(sign, tile, SIGN, KNOB);
}
