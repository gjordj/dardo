//! A line about keys, with those in it as they are on the keyboard.

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::CALayer;

use super::canvas::Canvas;
use super::place::rect;
use super::words::{Style, Words};
use crate::geometry::Size;
use crate::keys::{IN_TEXT, SMALL};
use crate::layout::WIDEST;
use crate::lettering::BODY;
use crate::list::Talk;

pub(crate) fn keyed(canvas: Canvas, Talk { text, keys }: &Talk) -> (Retained<CALayer>, Size) {
    let [before, _, after] = text;
    let words = format!("{before}{}{after}", keys.in_text());
    let words = Words::new(&words, Style::Body, canvas.look.answer());
    words.make_room(IN_TEXT, SMALL.width(keys));
    let line = words.line(WIDEST);
    let size = Size::new(line.w, SMALL.high);
    let layer = canvas.group();
    layer.setFrame(rect(size.at(0.0, 0.0)));
    let place = canvas.sharp(line.at(0.0, (SMALL.high - BODY.pitch) / 2.0));
    layer.addSublayer(&canvas.line(&words, place));
    if let Some(room) = words.room(IN_TEXT) {
        let place = Rect::new(room.start, 0.0, room.end - room.start, SMALL.high);
        layer.addSublayer(&canvas.keys(keys, place));
    }
    (layer, size)
}
