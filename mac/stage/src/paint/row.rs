//! Some words on a line of their own, from where one begins to read.

use objc2::rc::Retained;
use objc2_quartz_core::CALayer;

use super::canvas::Canvas;
use super::place::rect;
use super::words::Words;
use crate::geometry::{Size, side};

/// So wide. What does not fit there ends in dots.
pub(crate) fn row(canvas: Canvas, words: &Words, wide: f64, is_from_right: bool) -> (Retained<CALayer>, Size) {
    let line = words.line(wide);
    let size = Size::new(wide, line.h);
    let layer = canvas.group();
    layer.setFrame(rect(size.at(0.0, 0.0)));
    let place = side(line.at(0.0, 0.0), wide, is_from_right);
    layer.addSublayer(&canvas.line(words, canvas.sharp(place)));
    (layer, size)
}
