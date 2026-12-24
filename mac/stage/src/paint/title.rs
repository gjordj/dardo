//! What a card is about: the small dart, and beside it the name.

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::CALayer;

use super::canvas::Canvas;
use super::entry::{SIGN, WORDS};
use super::parts::sign;
use super::place::rect;
use super::words::{Style, Words};
use crate::geometry::{Size, side};
use crate::lettering::HEADING;
use crate::mood::Mood;

/// On one line, so wide. `is_heard`: whether somebody hears the user. Else the
/// dart is out.
pub(crate) fn title(
    canvas: Canvas,
    text: &str,
    wide: f64,
    is_from_right: bool,
    is_heard: bool,
) -> (Retained<CALayer>, Size) {
    let size = Size::new(wide, HEADING.pitch);
    let layer = canvas.group();
    layer.setFrame(rect(size.at(0.0, 0.0)));
    let place = |area: Rect| canvas.sharp(side(area, wide, is_from_right));
    let look = canvas.look;
    let [_, out @ ..] = look.light(Mood::Paused);
    let pen = if is_heard { look.pen(None) } else { out };
    let at_sign = Rect {
        y: (HEADING.pitch - SIGN.h) / 2.0,
        ..SIGN
    };
    layer.addSublayer(&sign(canvas, place(at_sign), pen));
    let words = Words::new(text, Style::Heading, look.stressed());
    let line = words.line(wide - WORDS).at(WORDS, 0.0);
    layer.addSublayer(&canvas.line(&words, place(line)));
    (layer, size)
}
