//! A question with its two answers, and a light around them that runs out.

use std::time::Instant;

use dardo_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::CALayer;

use super::canvas::Canvas;
use super::fuse::Fuse;
use super::lines::Lines;
use super::outline::Outline;
use super::place::rect;
use super::spot::{Button, Spot};
use super::words::{Style, Words};
use crate::geometry::{Size, side};
use crate::layout::{LINE, Row, SIDE};
use crate::mood::Mood;
use crate::question::{Asks, Question};
use crate::signs::signs;

/// The answers take some of the room.
const WIDEST: f64 = 340.0;
/// Of a button, which is as far from the end of the glass as from its sides.
const HIGH: f64 = 30.0;
/// More lines than that end in dots.
const MOST_LINES: usize = 3;

/// Its places are from its own top left corner.
pub(crate) struct Asking {
    pub layer: Retained<CALayer>,
    /// The words and the answers, which end where the glass does.
    inside: Retained<CALayer>,
    pub size: Size,
    pub buttons: [Spot; 2],
    fuse: Fuse,
}

impl Asking {
    pub fn new(canvas: Canvas, question: &Question, is_right: bool) -> Asking {
        let look = canvas.look;
        let Asks { about, no, yes, .. } = &question.asks;
        let no = Words::new(no, Style::Strong, look.ink());
        let yes = Words::new(yes, Style::Strong, look.surface());
        let about = Lines::new(&signs(about), Style::Large, look.ink(), WIDEST, MOST_LINES);
        let button = |words: &Words| Size::new((words.line(WIDEST).w + 30.0).max(52.0), HIGH);
        let mut row = Row::new(SIDE, about.size.h + LINE - about.pitch);
        let text = row.put(about.size);
        row.skip(SIDE);
        let on_no = row.put(button(&no));
        row.skip(6.0);
        let on_yes = row.put(button(&yes));
        row.skip((LINE - HIGH) / 2.0);

        let size = row.size();
        // The answers come after the question, wherever one begins to read. What it is about can be a few words of a page
        // in another language: then the answers say where that is.
        let is_from_right = about.are_from_right() || no.stand_right() || yes.stand_right();
        let place = |area: Rect| canvas.sharp(side(area, size.w, is_from_right));
        let [text, on_no, on_yes] = [text, on_no, on_yes].map(place);
        let inside = canvas.group();
        inside.setMasksToBounds(true);
        inside.addSublayer(&about.paint(canvas, text));
        let face = |area: Rect| Outline::new().rounded(area, HIGH / 2.0);
        inside.addSublayer(&canvas.fill(face(on_no).path(), look.ink().faded(0.12)));
        inside.addSublayer(&canvas.fill(face(on_yes).path(), look.ink()));
        let buttons = [
            Spot::new(canvas, Button::No, on_no, HIGH / 2.0, look.ink()),
            Spot::new(canvas, Button::Yes, on_yes, HIGH / 2.0, look.surface()),
        ];
        for (words, spot) in [no, yes].iter().zip(&buttons) {
            inside.addSublayer(&canvas.line(words, words.line(WIDEST).around(spot.area.center())));
            inside.addSublayer(&spot.veil);
        }
        let layer = canvas.group();
        let fuse = Fuse::new(canvas, Mood::Asking, is_right);
        layer.addSublayer(&inside);
        layer.addSublayer(&fuse.layer);
        Asking {
            layer,
            inside,
            size,
            buttons,
            fuse,
        }
    }

    pub fn fit(&self, size: Size, round: f64) {
        self.inside.setFrame(rect(size.at(0.0, 0.0)));
        self.inside.setCornerRadius(round);
        self.fuse.fit(size, round);
    }

    pub fn show(&mut self, question: &Question, now: Instant) {
        self.fuse.show(&question.wait, now);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::theme::{Look, WHITE};

    #[test]
    fn it_is_read_from_the_side_of_its_answers_also_about_words_of_another_language() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: None,
        };
        for (about, answers, is_from_right) in [
            ("“I’m not a robot”", ["Leave it", "Done"], false),
            ("«I’m not a robot»", ["اتركه", "تم"], true),
            ("“أنا لست روبوت”", ["Leave it", "Done"], true),
        ] {
            let mut question = Question::new(about, Duration::from_secs(5), Instant::now());
            [question.asks.no, question.asks.yes] = answers.map(Into::into);
            let asking = Asking::new(canvas, &question, true);
            let [no, yes] = asking.buttons.map(|spot| spot.area);
            let to_the_end = if is_from_right {
                yes.x
            } else {
                asking.size.w - yes.right()
            };
            assert_eq!((yes.x < no.x, to_the_end), (is_from_right, 7.0), "{about} {answers:?}");
        }
    }

    #[test]
    fn nothing_on_it_is_cut_or_touches_the_next_thing() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: None,
        };
        for about in ["Press Send?", "Move 214 messages from last year to the bin?", "Go?"] {
            let question = Question::new(about, Duration::from_secs(5), Instant::now());
            let asking = Asking::new(canvas, &question, true);
            let [no, yes] = asking.buttons.map(|spot| spot.area);
            for (says, area) in [("No", no), ("Yes", yes)] {
                let wide = Words::new(says, Style::Strong, WHITE).line(WIDEST).w;
                assert!(area.w - wide >= 24.0, "{says} has room at its sides");
                assert_eq!(
                    [area.x, area.y, area.w, area.h].map(f64::fract),
                    [0.0; 4],
                    "{about}: it is sharp"
                );
            }
            assert!(
                no.right() + 6.0 == yes.x && yes.right() + 7.0 == asking.size.w,
                "{about}"
            );
            assert!(no.x >= SIDE + SIDE);
        }
    }

    #[test]
    fn the_answers_are_at_the_left_of_a_question_that_is_read_from_the_right() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: None,
        };
        let question = Question::new("ללחוץ על Send?", Duration::from_secs(5), Instant::now());
        let asking = Asking::new(canvas, &question, true);
        let [no, yes] = asking.buttons.map(|spot| spot.area);
        assert!(yes.x == 7.0 && yes.right() + 6.0 == no.x, "{yes:?} {no:?}");
        assert!(no.right() + SIDE + SIDE <= asking.size.w);
    }
}
