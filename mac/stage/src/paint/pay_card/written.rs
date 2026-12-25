//! What is written on the card, and where: the sum as the largest thing. Where none is known they read
//! the whole question, as that says what the button is called.

use dardo_protocol::Payment;
use objc2::rc::Retained;
use objc2_core_foundation::CGPoint;
use objc2_quartz_core::CALayer;

use super::SIZE;
use crate::colour::Colour;
use crate::geometry::Size;
use crate::layout::ROUND;
use crate::paint::canvas::Canvas;
use crate::paint::lines::Lines;
use crate::paint::place::{grown, point};
use crate::paint::words::{Style, Words};
use crate::signs::signs;

/// From the edges of the card to what is small, and to what is large: that has a little air of
/// its own at its left.
const SIDE: f64 = 24.0;
const LARGE_SIDE: f64 = 23.0;
const TOP: f64 = 20.0;
/// What the largest thing on it stands on, and the bottom of the small line over that.
const BASE: f64 = 186.5;
const OVER: f64 = SIZE.h - 69.0;
/// As far as words go beside the arrow.
const WIDE: f64 = 192.0;
/// The room for the largest.
const LARGE_WIDE: f64 = SIZE.w - LARGE_SIDE - SIDE;
/// So many lines of a name, over the sum and where that would be, and of what is small. Nearly every
/// name is there as a whole: it says who gets the money.
const NAME_LINES: usize = 3;
const LARGE_LINES: usize = 2;
const SMALL_LINES: usize = 2;

/// So far the largest line on the card goes to the right.
pub(super) type Ends = f64;

/// On its front. `about`: all of it in one sentence.
pub(super) fn front(canvas: Canvas, payment: &Payment, about: &str) -> (Vec<Retained<CALayer>>, Ends) {
    let [ink, pale] = [canvas.look.ink(), super::inks::pale(canvas.look)];
    let known = |words: &Option<String>| {
        let words = words.as_deref().map(str::trim).filter(|words| !words.is_empty());
        words.map(signs)
    };
    let [amount, to, what] = [&payment.amount, &payment.to, &payment.what].map(known);
    let what = what.map(|what| Lines::new(&what, Style::Body, pale, WIDE, SMALL_LINES));
    let high = |lines: &Option<Lines>| lines.as_ref().map_or(0.0, |lines| lines.size.h);
    let put = |lines: Lines, top: f64| lines.paint(canvas, lines.size.at(SIDE, top));
    let (words, large, ends) = match amount {
        Some(amount) => {
            let name = to.map(|to| Lines::new(&to, Style::Heading, ink, WIDE, NAME_LINES));
            let below = TOP + high(&name);
            let words = [name.map(|name| put(name, TOP)), what.map(|what| put(what, below))];
            let (sum, ends) = large(canvas, &amount, ink);
            (words, Some(sum), ends)
        }
        None => {
            let (name, ends) = to.map(|to| name(canvas, &to, ink)).unzip();
            let bottom = if name.is_some() { OVER } else { SIZE.h - ROUND };
            let below = bottom - high(&what);
            let question = whole(&signs(about), ink, below - TOP);
            let words = [Some(put(question, TOP)), what.map(|what| put(what, below))];
            (words, name, ends.unwrap_or_default())
        }
    };
    (words.into_iter().flatten().chain(large).collect(), ends)
}

/// As large as there is room for all of it: nobody may agree to half a sentence.
fn whole(text: &str, ink: Colour, room: f64) -> Lines {
    let set = |style: Style| Lines::new(text, style, ink, WIDE, (room / style.letters().pitch) as usize);
    let mut larger = [Style::Heading, Style::Body].into_iter().map(set);
    larger.find(|lines| lines.is_whole).unwrap_or_else(|| set(Style::Label))
}

/// On its other side: what came of it, and over that what it was.
pub(super) fn back(canvas: Canvas, payment: &Payment, paid: &str) -> Vec<Retained<CALayer>> {
    let white = crate::theme::WHITE;
    let was = payment.amount.as_ref().or(payment.to.as_ref());
    let was = was.map(|was| {
        let was = Words::new(&signs(was.trim()), Style::Body, white);
        let line = was.line(WIDE);
        canvas.line(&was, line.at(SIDE, OVER - line.h))
    });
    was.into_iter().chain([large(canvas, paid, white).0]).collect()
}

/// As large as there is room for all of it: nobody may read half a sum.
fn large(canvas: Canvas, text: &str, ink: Colour) -> (Retained<CALayer>, Ends) {
    let set = |style| Words::new(text, style, ink);
    let words = Some(set(Style::Sum)).filter(|words| words.typeset().width() <= LARGE_WIDE);
    let words = words.unwrap_or_else(|| set(Style::LongSum));
    let line = words.line(f64::MAX);
    let at = line.at(LARGE_SIDE, BASE - words.letters.base());
    let layer = canvas.line(&words, at);
    let fits = (LARGE_WIDE / line.w).min(1.0);
    if fits < 1.0 {
        // It gets smaller towards where it begins, on what it stands on.
        let area = layer.frame();
        let (x, y) = (at.x - area.origin.x, BASE - area.origin.y);
        layer.setAnchorPoint(CGPoint::new(x / area.size.width, y / area.size.height));
        layer.setPosition(point(dardo_system::Point::new(at.x, BASE)));
        layer.setAffineTransform(grown(fits));
    }
    (layer, LARGE_SIDE + line.w * fits)
}

/// Where the sum would be. A long one has two smaller lines.
fn name(canvas: Canvas, name: &str, ink: Colour) -> (Retained<CALayer>, Ends) {
    if Words::new(name, Style::LongSum, ink).typeset().width() <= LARGE_WIDE {
        return large(canvas, name, ink);
    }
    let lines = Lines::new(name, Style::Heading, ink, LARGE_WIDE, LARGE_LINES);
    let Size { w, h } = lines.size;
    let bottom = SIZE.h - ROUND;
    (lines.paint(canvas, lines.size.at(SIDE, bottom - h)), SIDE + w)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::paint::covered;
    use crate::payment::tests::coffee;
    use crate::theme::Look;

    fn canvas() -> Canvas {
        Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: Some(Duration::ZERO),
        }
    }

    /// The first and the last column and row with ink of all that is written there.
    fn inked(layers: &[Retained<CALayer>]) -> [usize; 4] {
        let all = canvas().group();
        for layer in layers {
            all.addSublayer(layer);
        }
        let (ink, wide) = covered(&all, SIZE, 1.0);
        let there = ink.iter().enumerate().filter(|(_, ink)| **ink > 40);
        let places: Vec<(usize, usize)> = there.map(|(at, _)| (at % wide, at / wide)).collect();
        let (x, y) = (places.iter().map(|at| at.0), places.iter().map(|at| at.1));
        [x.clone().min(), x.max(), y.clone().min(), y.max()].map(|at| at.expect("nothing is written"))
    }

    /// About as long as the names of a button and of its dialog can be.
    const LONGEST: &str = "Claude Code: Press “Start the plan for the whole family at $9.99 a month, billed yearly” \
        in “7 days free, then $9.99 a month or $99.00 a year. Cancel whenever you like”?";

    fn payment(amount: Option<&str>, to: Option<&str>, what: Option<&str>) -> Payment {
        let [amount, to, what] = [amount, to, what].map(|part| part.map(str::to_owned));
        Payment { amount, to, what }
    }

    #[test]
    fn no_word_is_cut_or_touches_the_edge() {
        let long = "The very small shop for coffee and tea by the station of trains";
        for payment in [
            coffee(),
            payment(Some("1.234.567,89 €"), Some(long), Some(long)),
            payment(Some("₩1,250,000"), Some("일리 커피"), None),
            payment(Some("Rp 123.456.789.012.345,00"), None, None),
            payment(None, Some("Tostado"), Some("2 bags of coffee")),
            payment(None, Some(long), None),
            payment(
                None,
                None,
                Some("Before: $18.40. The very long name of a program asks for this"),
            ),
            payment(None, None, None),
        ] {
            for question in ["Pay for what is in the basket?", LONGEST] {
                let (words, ends) = front(canvas(), &payment, question);
                let [left, right, top, bottom] = inked(&words);
                assert!(left >= 22 && right <= 316, "{payment:?}: {left} to {right}");
                assert!(top >= 20 && bottom <= 194, "{payment:?}: {top} to {bottom}");
                assert!(ends <= 316.5);
            }
        }
    }

    /// "Tostado" alone does not say that nobody knows how much it is.
    #[test]
    fn where_no_sum_is_known_the_question_is_there_and_all_of_it() {
        let question = "Press “Pagar 3 plazos de 20 €”?";
        for payment in [
            payment(None, Some("Tostado"), None),
            payment(None, None, Some("Before: $18.40")),
            payment(None, None, None),
        ] {
            let [_, _, top, _] = inked(&front(canvas(), &payment, question).0);
            assert!(top < 40, "{payment:?}: {top}");
        }
        let two = SMALL_LINES as f64 * Style::Body.letters().pitch;
        for room in [OVER - TOP - two, OVER - TOP, SIZE.h - ROUND - TOP] {
            assert_eq!(whole(question, crate::theme::WHITE, room).pitch, 24.0);
        }
        let longest = whole(LONGEST, crate::theme::WHITE, OVER - TOP);
        assert!(longest.is_whole && longest.size.h <= OVER - TOP, "{:?}", longest.size);
    }

    #[test]
    fn all_of_a_sum_is_there_however_long_it_is() {
        let ends = |sum: &str| large(canvas(), sum, crate::theme::WHITE).1;
        assert!(ends("18,40 €") > 150.0 && ends("₩1,250,000") > 250.0);
        let long = ends("1.234.567,89 €");
        assert!((200.0..316.0).contains(&long), "{long}");
        assert!(
            (ends("Rp 123.456.789.012.345.678,00") - 316.0).abs() < 0.5,
            "it gets smaller"
        );
    }

    #[test]
    fn who_gets_it_is_the_largest_when_no_sum_is_known() {
        let written = |payment: &Payment| inked(&front(canvas(), payment, "").0);
        let [_, _, top, bottom] = written(&payment(None, Some("Tostado"), None));
        assert!(top > 145 && bottom < 190, "{top} to {bottom}");
        let [_, _, top, bottom] = written(&payment(None, Some("Tostado"), Some("2 bags of coffee")));
        assert!((124..135).contains(&top) && bottom < 190, "{top} to {bottom}");
    }
}
