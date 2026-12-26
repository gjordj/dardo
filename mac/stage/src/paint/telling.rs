//! What the agent does by itself in a moment, and under it how to stop that. The
//! word for it is a button, with the time that is left in it.

use std::time::Instant;

use dardo_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::CALayer;

use super::cancel::{Cancel, HIGH};
use super::canvas::Canvas;
use super::entry::is_from_right;
use super::lines::Lines;
use super::place::rect;
use super::spot::Spot;
use super::words::{Style, Words};
use crate::geometry::{Size, moved, side};
use crate::layout::{LINE, Row, SIDE, WIDEST};
use crate::notice::Notice;
use crate::signs::signs;

/// More lines than that end in dots. How to stop it has its own.
const MOST_LINES: usize = 3;
/// Between the two: they are two sentences.
const APART: f64 = 4.0;
/// From the button to the words beside it, and to the end of the glass.
const BESIDE: f64 = 7.0;
const BELOW: f64 = 9.0;

/// Its places are from its own top left corner.
pub(crate) struct Telling {
    /// The words and the button, which end where the glass does.
    pub layer: Retained<CALayer>,
    pub size: Size,
    pub buttons: [Spot; 1],
    cancel: Cancel,
}

impl Telling {
    pub fn new(canvas: Canvas, notice: &Notice) -> Telling {
        let ink = canvas.look.ink();
        let about = signs(notice.about.trim_end_matches('.'));
        let about = Lines::new(&about, Style::Large, ink, WIDEST, MOST_LINES);
        let around = notice.stops.how;
        let is_from_right = is_from_right(&around.concat());
        let [before, after] = around.map(|text| Words::new(text.trim(), Style::Large, ink).read(is_from_right));
        let cancel = Cancel::new(canvas, &notice.stops);

        let above = canvas.pixel((LINE - about.pitch) / 2.0);
        let top = above + about.size.h + APART;
        let mut row = Row::new(SIDE, HIGH);
        let [on_before, on_cancel, on_after] = [before.line(WIDEST), cancel.size, after.line(WIDEST)].map(|size| {
            let area = moved(row.put(size), 0.0, top);
            // In some languages nothing stands before it, or after it.
            row.skip(if size.w > 0.0 { BESIDE } else { 0.0 });
            area
        });
        let wide = about.size.w.max(on_after.right() - SIDE);
        let size = Size::new(wide.ceil() + 2.0 * SIDE, top + HIGH + BELOW);
        let place = |area: Rect| canvas.sharp(side(area, size.w, is_from_right));
        let [on_before, on_cancel, on_after] = [on_before, on_cancel, on_after].map(place);

        let layer = canvas.group();
        layer.setMasksToBounds(true);
        layer.addSublayer(&about.paint(canvas, Rect::new(SIDE, above, wide, about.size.h)));
        layer.addSublayer(&canvas.line(&before, on_before));
        layer.addSublayer(&canvas.line(&after, on_after));
        cancel.layer.setFrame(rect(on_cancel));
        layer.addSublayer(&cancel.layer);
        let spot = cancel.spot(canvas, on_cancel);
        layer.addSublayer(&spot.veil);
        Telling {
            layer,
            size,
            buttons: [spot],
            cancel,
        }
    }

    pub fn fit(&self, size: Size, round: f64) {
        self.layer.setFrame(rect(size.at(0.0, 0.0)));
        self.layer.setCornerRadius(round);
    }

    pub fn show(&mut self, notice: &Notice, now: Instant) {
        self.cancel.show(&notice.wait, now);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::notice::Stops;
    use crate::testing::{SAY_CANCEL, press_esc};
    use crate::theme::Look;
    use crate::wait::Wait;

    fn telling(about: &str) -> Telling {
        stopped(about, SAY_CANCEL)
    }

    fn stopped(about: &str, stops: Stops) -> Telling {
        let canvas = Canvas {
            look: Look::default(),
            scale: 2.0,
            still_at: Some(Duration::ZERO),
        };
        let notice = Notice {
            about: about.into(),
            stops,
            wait: Wait::new(Duration::from_secs(3), Instant::now()),
        };
        Telling::new(canvas, &notice)
    }

    #[test]
    fn it_is_as_high_as_its_lines_and_as_wide_as_the_longest() {
        let one = telling("Send \"Hi\" to Ana");
        assert_eq!(one.size.h, 10.0 + 24.0 + APART + 28.0 + BELOW, "each has its line");
        let same = telling("Send “Hi” to Ana.");
        assert_eq!(one.size, same.size, "with the signs of a printed text");
        let more = telling("Move 214 messages from last year to the bin");
        assert!(more.size.w > one.size.w, "else how to stop it is longer");
        let long = telling(&"Send all of it to Ana and to the others. ".repeat(9));
        assert_eq!(long.size, Size::new(WIDEST + 2.0 * SIDE, one.size.h + 2.0 * 24.0));
    }

    #[test]
    fn a_key_in_place_of_the_word_changes_no_line() {
        let about = "Move 214 messages from last year to the bin";
        let [word, key] = [SAY_CANCEL, press_esc()].map(|stops| stopped(about, stops));
        assert_eq!(key.size, word.size);
        let [[word], [key]] = [word, key].map(|telling| telling.buttons.map(|spot| spot.area));
        assert_eq!(key.center().y, word.center().y);
        assert!(key.h < word.h, "a key is less high than the button: {key:?} {word:?}");
        assert_eq!([key.x, key.right(), key.y].map(|at| (at * 2.0).fract()), [0.0; 3]);
    }

    #[test]
    fn its_button_is_under_what_it_is_about_and_sharp() {
        for about in ["Go", "Send “Hi” to Ana", "Move 214 messages from last year to the bin"] {
            let telling = telling(about);
            let [Spot { area, .. }] = &telling.buttons;
            assert!(area.x > SIDE && area.y == 38.0, "{about}: {area:?}");
            assert!(area.right() + BESIDE < telling.size.w - SIDE);
            assert_eq!([area.x * 2.0, area.right() * 2.0].map(f64::fract), [0.0; 2]);
        }
    }
}
