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
use crate::geometry::Size;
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
        let Asks { no, yes, .. } = &question.asks;
        let no = Words::new(no, Style::Strong, look.ink());
        let yes = Words::new(yes, Style::Strong, look.surface());
        let about = Lines::new(&says(&question.asks), Style::Large, look.ink(), WIDEST, MOST_LINES);
        let button = |words: &Words| Size::new((words.line(WIDEST).w + 30.0).max(52.0), HIGH);
        let mut row = Row::new(SIDE, about.size.h + LINE - about.pitch);
        let text = row.put(about.size);
        row.skip(SIDE);
        let on_no = canvas.sharp(row.put(button(&no)));
        row.skip(6.0);
        let on_yes = canvas.sharp(row.put(button(&yes)));
        row.skip((LINE - HIGH) / 2.0);

        let size = row.size();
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

/// "Press Send" is what it would do. Behind a question may stand what to say, and what only
/// they can do is none.
fn says(asks: &Asks) -> String {
    let about = signs(asks.about.trim_end_matches('.'));
    let asks_already = about.ends_with(['?', '!', '？', '！', '؟']) || about.contains("? ");
    match asks.is_theirs || asks_already {
        true => about,
        false => format!("{about}?"),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::theme::{Look, WHITE};

    #[test]
    fn it_ends_with_one_sign() {
        for (about, asks) in [
            ("Press Send", "Press Send?"),
            ("Press Send.", "Press Send?"),
            ("¿Lo envío?", "¿Lo envío?"),
            ("Pay $5? Say “yes, pay”", "Pay $5? Say “yes, pay”"),
            ("Say \"Go!\"", "Say “Go!”?"),
            ("送信しますか？", "送信しますか？"),
        ] {
            assert_eq!(says(&about.into()), asks);
        }
        let theirs = Asks {
            is_theirs: true,
            ..Asks::from("Tick the box \"I'm not a robot\".")
        };
        assert_eq!(says(&theirs), "Tick the box “I’m not a robot”");
    }

    #[test]
    fn nothing_on_it_is_cut_or_touches_the_next_thing() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: None,
        };
        for about in ["Press Send", "Move 214 messages from last year to the bin", "Go"] {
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
}
