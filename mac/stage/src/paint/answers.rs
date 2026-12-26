//! What there is to say to a payment, below its card. The words to say are what one presses, too.

use std::time::Instant;

use dardo_system::Rect;
use objc2::rc::Retained;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::CALayer;

use super::cancel::Cancel;
use super::canvas::Canvas;
use super::entry::is_from_right;
use super::outline::Outline;
use super::place::{point, rect};
use super::spot::{Button, Spot};
use super::words::{Style, Words};
use crate::colour::Colour;
use crate::geometry::{Size, moved, side};
use crate::layout::{LINE, Row, SIDE, WIDEST};
use crate::notice::Stops;
use crate::pace::{MOVES, part};
use crate::payment::{Beat, Paying};
use crate::theme::WHITE;
use crate::wait::Wait;

/// Of a word to say: how high it is, and the room at its sides.
const HIGH: f64 = 30.0;
const INSIDE: f64 = 13.0;
/// From one part of the line to the next.
const APART: f64 = 8.0;
/// So far a word goes to each side when it nods.
const NODS: f64 = 6.0;

/// Its places are from its own top left corner.
pub(crate) struct Answers {
    /// It ends where the glass does.
    pub layer: Retained<CALayer>,
    pub size: Size,
    pub buttons: Vec<Spot>,
    say: Say,
}

enum Say {
    /// What pays, and what does not.
    Either([Chip; 2]),
    /// What stops it, with the time that is left in it.
    Cancel(Cancel),
    /// Nothing more: what came of it, in a word.
    Came(Retained<CALayer>),
}

impl Answers {
    pub fn new(canvas: Canvas, paying: &Paying, now: Instant) -> Answers {
        let asks = match &paying.stops {
            Some(stops) => Answers::cancel(canvas, stops, paying.words.no),
            None => Answers::either(canvas, paying),
        };
        match paying.says(now) {
            Some((word, _)) => Answers::word(canvas, word, asks.size),
            None => asks,
        }
    }

    /// In the middle, and as wide as what was there: only the words change.
    fn word(canvas: Canvas, word: &str, was: Size) -> Answers {
        let word = Words::new(word, Style::Said, canvas.look.ink());
        let line = word.line(WIDEST);
        let size = Size::new(was.w.max(line.w + 2.0 * SIDE), LINE);
        let layer = canvas.group();
        layer.setMasksToBounds(true);
        let word = canvas.line(&word, line.around(size.at(0.0, 0.0).center()));
        layer.addSublayer(&word);
        Answers {
            layer,
            size,
            buttons: Vec::new(),
            say: Say::Came(word),
        }
    }

    fn either(canvas: Canvas, paying: &Paying) -> Answers {
        let ink = canvas.look.ink();
        let words = &paying.words;
        let is_from_right = is_from_right(&words.say.concat());
        let say = |text: &str| Words::new(text.trim(), Style::Said, ink).read(is_from_right);
        let [before, between, after] = words.say.map(say);
        let said = [words.yes, words.no];
        let [yes, no] = said.map(|word| {
            let line = Words::new(word, Style::Said, ink).line(WIDEST);
            Size::new(canvas.whole(line.w) + 2.0 * INSIDE, HIGH)
        });
        let [on_before, on_between, on_after] = [&before, &between, &after].map(|words| words.line(WIDEST));
        let parts = [on_before, yes, on_between, no, on_after];
        let (size, [on_before, yes, on_between, no, on_after]) = in_a_row(canvas, parts, is_from_right);

        let layer = canvas.group();
        layer.setMasksToBounds(true);
        for (words, area) in [(&before, on_before), (&between, on_between), (&after, on_after)] {
            layer.addSublayer(&canvas.line(words, area));
        }
        let chips = [
            Chip::new(canvas, said[0], yes, Some(canvas.look.amber())),
            Chip::new(canvas, said[1], no, None),
        ];
        let buttons = vec![
            Spot::new(canvas, Button::Yes, yes, HIGH / 2.0, ink),
            Spot::new(canvas, Button::No, no, HIGH / 2.0, ink),
        ];
        for (chip, spot) in chips.iter().zip(&buttons) {
            layer.addSublayer(&chip.layer);
            layer.addSublayer(&spot.veil);
        }
        Answers {
            layer,
            size,
            buttons,
            say: Say::Either(chips),
        }
    }

    /// `no`: the word that stops it, where that is no key.
    fn cancel(canvas: Canvas, stops: &Stops, no: &'static str) -> Answers {
        let ink = canvas.look.ink();
        let is_from_right = is_from_right(&stops.how.concat());
        let [before, after] = stops
            .how
            .map(|text| Words::new(text.trim(), Style::Said, ink).read(is_from_right));
        let cancel = Cancel::new(
            canvas,
            &Stops {
                by: no.into(),
                ..stops.clone()
            },
        );
        let parts = [before.line(WIDEST), cancel.size, after.line(WIDEST)];
        let (size, [on_before, on_cancel, on_after]) = in_a_row(canvas, parts, is_from_right);
        let layer = canvas.group();
        layer.setMasksToBounds(true);
        layer.addSublayer(&canvas.line(&before, on_before));
        layer.addSublayer(&canvas.line(&after, on_after));
        cancel.layer.setFrame(rect(on_cancel));
        layer.addSublayer(&cancel.layer);
        let spot = cancel.spot(canvas, on_cancel);
        layer.addSublayer(&spot.veil);
        Answers {
            layer,
            size,
            buttons: vec![spot],
            say: Say::Cancel(cancel),
        }
    }

    pub fn fit(&self, size: Size, round: f64) {
        self.layer.setFrame(rect(size.at(0.0, 0.0)));
        self.layer.setCornerRadius(round);
    }

    pub fn show(&mut self, paying: &Paying, wait: Option<&Wait>, now: Instant) {
        match &mut self.say {
            // Not before the words to say have gone: it is where they were.
            Say::Came(word) => {
                let since = paying.beat(now).off.unwrap_or_default();
                word.setOpacity(part(since, 0.09, 0.2) as f32);
            }
            Say::Cancel(cancel) => {
                if let Some(wait) = wait {
                    cancel.show(wait, now);
                }
            }
            Say::Either([yes, no]) => {
                let beat = paying.beat(now);
                yes.hear(beat.yes);
                no.hear(beat.no);
                yes.nod(&beat);
            }
        }
    }
}

/// How large the line is, and where in it its parts stand, one after the other as they are read. Some languages need no
/// words in one of the places.
fn in_a_row<const N: usize>(canvas: Canvas, parts: [Size; N], is_from_right: bool) -> (Size, [Rect; N]) {
    let mut row = Row::new(SIDE, LINE);
    let places = parts.map(|size| {
        let area = row.put(size);
        row.skip(if size.w > 0.0 { APART } else { 0.0 });
        area
    });
    row.skip(SIDE - APART);
    let size = row.size();
    (size, places.map(|area| canvas.sharp(side(area, size.w, is_from_right))))
}

/// A word to say. It fills with light when they say it.
struct Chip {
    layer: Retained<CALayer>,
    area: Rect,
    /// All of it in the light, as far as that has come.
    lit: Retained<CALayer>,
    /// Only of the one that is waited for: it nods.
    full: Option<Full>,
    is_still: bool,
}

/// A word all in its own colour, for when it nods.
struct Full {
    colour: Retained<CALayer>,
    /// As it stands there, and in the ink that can be read on that colour.
    words: [Retained<CALayer>; 2],
}

impl Full {
    /// `full`: from 0 to 1. The ink changes in the middle and at once, for nobody can read a word in two of them.
    fn show(&self, full: f64) {
        let dark = part(full, 0.45, 0.1);
        self.colour.setOpacity(full as f32);
        for (words, share) in self.words.iter().zip([1.0 - dark, dark]) {
            words.setOpacity(share as f32);
        }
    }
}

impl Chip {
    /// `waits`: the colour of the one that is waited for.
    fn new(canvas: Canvas, word: &str, area: Rect, waits: Option<Colour>) -> Chip {
        let look = canvas.look;
        let own = Rect::new(0.0, 0.0, area.w, area.h);
        let words = |ink| {
            let words = Words::new(word, Style::Said, ink);
            canvas.line(&words, words.line(own.w).around(own.center()))
        };
        let shape = |inside: f64| Outline::new().rounded(own.grown(-inside), HIGH / 2.0 - inside);
        let (fill, rim, width) = match waits {
            Some(waits) => (waits.faded(0.20), waits.faded(0.82), 1.25),
            None if look.is_dark => (look.ink().faded(0.14), WHITE.faded(0.20), 1.0),
            None => (look.ink().faded(0.09), look.ink().faded(0.12), 1.0),
        };
        let said = words(look.ink());
        // As bright as the arrow on the card, on light glass too: dark words are on it.
        let full = waits.map(|_| Full {
            colour: canvas
                .fill(shape(0.0).path(), Colour::hex(crate::brand::AMBER[1]))
                .into_super(),
            words: [said.clone(), words(Colour::hex(crate::brand::INK[0]))],
        });

        let lit = canvas.group();
        lit.setAnchorPoint(CGPoint::new(0.0, 0.0));
        lit.setPosition(CGPoint::new(0.0, 0.0));
        lit.setMasksToBounds(true);
        let light = [0x3D5BFF, 0x5D57FF, 0x7C54FF].map(Colour::hex);
        lit.addSublayer(&canvas.gradient(own, &light, (0.0, 0.5), (1.0, 0.5)));
        let above = Rect { h: own.h * 0.24, ..own };
        let shine = [WHITE.faded(0.24), WHITE.faded(0.0)];
        lit.addSublayer(&canvas.gradient(above, &shine, (0.5, 0.0), (0.5, 1.0)));
        lit.addSublayer(&words(WHITE));
        // It is as round as the word that it fills.
        let round = canvas.group();
        round.setFrame(rect(own));
        round.setCornerRadius(HIGH / 2.0);
        round.setMasksToBounds(true);
        round.addSublayer(&lit);

        let layer = canvas.group();
        layer.setFrame(rect(area));
        layer.addSublayer(&canvas.fill(shape(0.0).path(), fill));
        layer.addSublayer(&canvas.stroke(shape(width / 2.0).path(), rim, width));
        if let Some(full) = &full {
            layer.addSublayer(&full.colour);
        }
        layer.addSublayer(&said);
        if let Some(full) = &full {
            layer.addSublayer(&full.words[1]);
            full.show(0.0);
        }
        layer.addSublayer(&round);
        let chip = Chip {
            layer,
            area,
            lit,
            full,
            is_still: look.is_still,
        };
        chip.hear(None);
        chip
    }

    /// `since`: how many seconds ago they said it.
    fn hear(&self, since: Option<f64>) {
        let filled = since.map_or(0.0, |since| {
            if self.is_still {
                1.0
            } else {
                MOVES.at(part(since, 0.0, 0.5))
            }
        });
        self.lit.setHidden(filled == 0.0);
        let size = CGSize::new(self.area.w * filled, self.area.h);
        self.lit.setCornerRadius(size.width.min(HIGH) / 2.0);
        self.lit.setBounds(CGRect::new(CGPoint::new(0.0, 0.0), size));
    }

    /// Three times to and fro: this is what to say.
    fn nod(&self, beat: &Beat) {
        const LASTS: f64 = 0.40;
        let (aside, full) = beat.nods.map_or((0.0, 0.0), |nods| {
            let way = part(nods, 0.0, LASTS);
            let aside = NODS * (3.0 * std::f64::consts::TAU * way).sin();
            (aside, part(nods, 0.0, 0.06) * (1.0 - part(nods, 0.7, 0.25)))
        });
        let aside = if self.is_still { 0.0 } else { aside };
        self.layer.setPosition(point(moved(self.area, aside, 0.0).center()));
        if let Some(own) = &self.full {
            own.show(full);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::payment::PayWords;
    use crate::payment::tests::{WORDS, coffee};
    use crate::testing::SAY_CANCEL;
    use crate::theme::Look;

    fn canvas() -> Canvas {
        Canvas {
            look: Look::default(),
            scale: 2.0,
            still_at: None,
        }
    }

    fn paying(words: PayWords, stops: Option<Stops>, now: Instant) -> Paying {
        Paying::new((coffee(), String::new()), words, stops, None, now)
    }

    /// White on amber and black on amber at once is a grey that nobody can read.
    #[test]
    fn a_word_that_nods_is_in_one_ink_at_a_time() {
        let words = Rect::new(0.0, 0.0, 80.0, HIGH);
        let yes = Chip::new(canvas(), "sí, paga", words, Some(canvas().look.amber()));
        let full = yes.full.as_ref().unwrap();
        let inks = |share| {
            full.show(share);
            full.words.each_ref().map(|words| words.opacity())
        };
        assert_eq!(
            [0.0, 0.4, 0.6, 1.0].map(inks),
            [[1.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 1.0]]
        );
        assert!(Chip::new(canvas(), "cancela", words, None).full.is_none());
    }

    #[test]
    fn both_words_are_buttons_with_room_around_them() {
        let now = Instant::now();
        let long = PayWords {
            yes: "oui, effectue le paiement",
            no: "annuler",
            ..WORDS
        };
        for words in [WORDS, long] {
            let answers = Answers::new(canvas(), &paying(words, None, now), now);
            let [yes, no] = &answers.buttons[..] else {
                panic!("two words to say")
            };
            assert_eq!((yes.button, no.button), (Button::Yes, Button::No));
            assert_eq!([yes.area.h, no.area.h, yes.area.y], [30.0, 30.0, 7.0]);
            assert!(yes.area.x > SIDE + 10.0 && no.area.x - yes.area.right() > 2.0 * APART);
            assert!((answers.size.w - no.area.right() - SIDE).abs() < 0.6);
            assert!(answers.size.w < 460.0, "{:?}", answers.size);
        }
    }

    #[test]
    fn what_is_read_from_the_right_begins_there() {
        let arabic = PayWords {
            say: ["قل ", " أو ", ""],
            yes: "نعم، ادفع",
            no: "إلغاء",
            ..WORDS
        };
        // Nobody hears Hebrew, so what one says is in English.
        let hebrew = PayWords {
            say: ["אמרו ", " או ", ""],
            ..WORDS
        };
        let now = Instant::now();
        for words in [arabic, hebrew] {
            let answers = Answers::new(canvas(), &paying(words, None, now), now);
            let [yes, no] = &answers.buttons[..] else {
                panic!("two words to say")
            };
            assert!(yes.area.x > no.area.right() && yes.area.right() < answers.size.w - SIDE);
            assert!((no.area.x - SIDE).abs() < 0.6);
        }
    }

    #[test]
    fn some_languages_say_it_behind_the_words() {
        let japanese = PayWords {
            say: ["", "か", "と言ってください"],
            yes: "はい、払って",
            no: "キャンセル",
            ..WORDS
        };
        let now = Instant::now();
        let answers = Answers::new(canvas(), &paying(japanese, None, now), now);
        let [yes, no] = &answers.buttons[..] else {
            panic!("two words to say")
        };
        assert!((yes.area.x - SIDE).abs() < 0.6, "no gap where nothing stands");
        assert!(answers.size.w - no.area.right() > SIDE + 80.0);
    }

    #[test]
    fn the_word_that_they_say_fills_with_light() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(WORDS, None, start);
        let mut answers = Answers::new(canvas(), &paying, start);
        paying.pays(at(1000));
        let mut wide = |ms: u64| {
            answers.show(&paying, None, at(ms));
            let Say::Either(chips) = &answers.say else {
                panic!("two words to say")
            };
            chips.each_ref().map(|chip| {
                if chip.lit.isHidden() {
                    0.0
                } else {
                    chip.lit.bounds().size.width
                }
            })
        };
        assert_eq!(wide(1000), [0.0; 2]);
        let [half, other] = wide(1200);
        let [all, _] = wide(1500);
        assert!(half > 0.0 && half < all && other == 0.0, "{half} of {all}");
    }

    #[test]
    fn what_goes_by_itself_has_one_word_that_stops_it() {
        let now = Instant::now();
        let answers = Answers::new(canvas(), &paying(WORDS, Some(SAY_CANCEL), now), now);
        let [cancel] = &answers.buttons[..] else {
            panic!("one word to say")
        };
        assert_eq!(cancel.button, Button::Cancel);
        assert_eq!(answers.size.h, LINE);
    }

    #[test]
    fn the_word_at_the_end_is_in_the_middle_of_the_same_glass() {
        let start = Instant::now();
        let mut paying = paying(WORDS, None, start);
        let before = Answers::new(canvas(), &paying, start);
        paying.cancelled(start);
        let after = Answers::new(canvas(), &paying, start + Duration::from_secs(1));
        assert_eq!((after.size, after.buttons.len()), (before.size, 0));
    }

    #[test]
    fn the_word_at_the_end_comes_once_the_words_to_say_have_gone() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(WORDS, None, start);
        paying.cancelled(start);
        let mut answers = Answers::new(canvas(), &paying, at(650));
        let seen = |ms: u64| {
            answers.show(&paying, None, at(ms));
            let Say::Came(word) = &answers.say else {
                panic!("only what came of it")
            };
            word.opacity()
        };
        assert_eq!([650, 740, 940].map(seen), [0.0, 0.0, 1.0]);
    }
}
