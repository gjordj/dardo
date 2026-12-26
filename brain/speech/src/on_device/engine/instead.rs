//! What people say alone, in the place of a short text.
//!
//! A model knows a word or two badly when that is all they say: for "envíalo" it
//! writes "India", "Yeah" or "MBL". So it is asked how likely each order is for
//! the same sound, and the best one takes the place of the whole text when that
//! is not much less than what it wrote. "Every website" is "abre WhatsApp" in the
//! same way, and "sierra la ventana" begins with "cierra".
//!
//! Many say something first, as in "vale, abre WhatsApp". That stays, and what comes
//! after it is looked at as if they had said it alone.
//!
//! There are hundreds of orders. Many begin alike, and that is read once. And
//! the one that fits best so far goes on first: most others are given up unread
//! when it ends above all that they can still be.

use std::rc::Rc;

use super::orders::{Kind, OFTEN_A_NOISE, OFTEN_A_SILENCE};
use super::own_words::{OwnWords, Place};
use super::steps::{Decode, Step, Steps};
use super::surest::{Known, Language};

/// What it writes for an order that was said alone has no more tokens than this:
/// "Cierra para ellos desktop." has eight, and that is Parallels Desktop.
const SHORT: usize = 10;

/// When it is less sure than this of its best text, it was noise or half a word.
/// What people say alone must be likely by itself then, and not only next to
/// that: whoever says "no lo envíes" and is cut off does not want anything sent.
/// But an app that nobody wanted is soon closed again, and music, too. And a yes to a
/// line that waits is none then: a cough and half a word sound like that.
const LOST: f32 = -1.0;

/// An order about an app, one of theirs, and one that is one of a kind has no more letters
/// than this for each one of what it takes the place of: the longest had 1.7 (measured).
/// There are hundreds, and whoever says "sí" waits for none of them.
const LONGER: f32 = 2.0;
/// Where the model is lost it may write even less: "abre VLC" came out as "WLF".
const LONGER_WHEN_LOST: f32 = 2.5;

/// A model begins an order with a capital letter or without one. Where one of the two is
/// less likely than the other by more than this, it only takes time. After "vale," both
/// can be near, and what comes next shows which it is.
const CLEARLY: f32 = 2.0;

/// So many tokens are read for all the orders together, and then the best one so
/// far is taken: nearly every right one is found within thirty.
const TOKENS: usize = 48;

/// A short text, or what comes in one after "vale,".
struct Heard<'a> {
    known: &'a Known<'a>,
    /// They said it first, and it is for nobody.
    first: &'a [usize],
    text: &'a [usize],
    /// The logarithm of the chance of both.
    sure: f32,
    /// So many the text has.
    letters: usize,
    /// What people say alone is a part of it: "no la envía", "abre para ellos".
    has_alone: bool,
    /// One begins with what is there.
    has_verb: bool,
}

/// An order that is being written.
struct Draft<'a, Past> {
    heard: &'a Heard<'a>,
    orders: &'a OwnWords<'a>,
    /// The one of the language comes first, and then what they said before the order.
    tokens: Vec<usize>,
    /// Where the decoder stands after them.
    step: Rc<Step<Past>>,
    /// What comes next.
    piece: usize,
    /// In the order, after that piece.
    place: Place,
    /// The rest is whatever they said after the order.
    is_whole: bool,
    /// The logarithm of the chance of all this.
    sure: f32,
    /// What the order is worth against that.
    worth: f32,
}

/// In `begun` the decoder has read all but the language. `None`: there is an
/// order already, or none is worth more than the text. It has no tokens when
/// nobody said anything.
pub(super) fn an_order_instead_of<D: Decode>(
    text: &[usize],
    sure: f32,
    known: &Known,
    begun: &Rc<Step<D::Past>>,
    steps: &mut Steps<D>,
) -> ort::Result<Option<Vec<usize>>> {
    let begins = [Some(0), known.said_first.in_front_of(text)].into_iter().flatten();
    let heard = begins.map(|at| Heard::new(text.split_at(at), sure, known));
    let heard: Vec<Heard> = heard.filter(|heard| (1..=SHORT).contains(&heard.text.len())).collect();
    if heard.iter().any(Heard::is_right) {
        return Ok(None);
    }
    let (mut best, mut most) = (None, sure);
    let mut drafts = vec![];
    for heard in &heard {
        for language in known.languages {
            drafts.extend(heard.could_be(language, begun, most, steps)?);
        }
    }
    let last = steps.reads + TOKENS;
    while steps.reads < last
        && let Some(next) = the_best_so_far(&drafts, most)
    {
        let longer = drafts.swap_remove(next).on(most, steps)?.into_iter();
        for draft in longer.filter(|draft| !draft.goes_round()) {
            if draft.piece != known.end {
                drafts.push(draft);
            } else if draft.can_be() {
                (best, most) = (Some(draft.tokens[1..].to_vec()), draft.hope());
            }
        }
    }
    let is_a_noise = known.asked && sure < LOST && OFTEN_A_NOISE.contains(&&*known.words.written(text));
    Ok(best.or_else(|| is_a_noise.then(Vec::new)))
}

/// All that an open microphone heard is a word that the model often writes for a noise, and
/// it is not sure of it. To a line that waits that is nothing, as above. But whether a model
/// has asked them something nobody knows here, so whoever knows decides.
pub(super) fn may_be_nobody(text: &[usize], sure: f32, known: &Known) -> bool {
    let is_often = |written: &str| OFTEN_A_NOISE.contains(&written) || OFTEN_A_SILENCE.contains(&written);
    // It stands for something that they want done.
    let is_theirs = || known.has_order(text, |kind, is_all| kind == Kind::Theirs && is_all);
    known.is_open && !known.asked && sure < LOST && is_often(&known.words.written(text)) && !is_theirs()
}

/// Which of those goes on that can still be worth more than `most`.
fn the_best_so_far<Past>(drafts: &[Draft<Past>], most: f32) -> Option<usize> {
    let hopeful = drafts.iter().enumerate().filter(|(_, draft)| draft.hope() > most);
    let best = hopeful.max_by(|(_, one), (_, other)| one.so_far().total_cmp(&other.so_far()));
    best.map(|(at, _)| at)
}

impl<'a> Heard<'a> {
    fn new((first, text): (&'a [usize], &'a [usize]), sure: f32, known: &'a Known<'a>) -> Heard<'a> {
        let has = |counts: fn(Kind) -> bool| known.has_order(text, |kind, _| counts(kind));
        Heard {
            known,
            first,
            text,
            sure,
            letters: known.words.written(text).chars().count(),
            has_alone: has(|kind| kind == Kind::Alone),
            has_verb: has(Kind::only_begins),
        }
    }

    /// There is an order.
    fn is_right(&self) -> bool {
        self.known.has_order(self.text, |kind, is_all| match kind {
            Kind::Alone | Kind::Near(_) | Kind::Theirs => is_all,
            Kind::Unique | Kind::App => true,
            Kind::Begins | Kind::Unexpected | Kind::Yes(_) => false,
        })
    }

    /// Somebody may have given this order, as far as the text says it.
    fn may_be(&self, orders: &OwnWords, order: Place) -> bool {
        let loses_a_word = || self.loses_a_word(orders.spelled(order));
        let is_too_long = || orders.letters(order) as f32 > self.longest();
        match orders.kind(order) {
            Kind::Alone => !self.has_alone && !loses_a_word(),
            Kind::Near(_) => !self.known.asked && !loses_a_word(),
            Kind::Theirs => !self.known.asked && !is_too_long() && !loses_a_word(),
            Kind::Unique | Kind::App => !is_too_long(),
            Kind::Begins | Kind::Unexpected => !self.has_alone && !self.has_verb,
            Kind::Yes(_) => self.known.asked && self.sure >= LOST && orders.is_taken_for(order, self.text),
        }
    }

    /// A word of theirs is in the text, and not in this. Nobody says that alone, but it
    /// may be the name of an app.
    fn loses_a_word(&self, instead: &str) -> bool {
        self.known.words.is_one_lost(self.text, instead)
    }

    /// So many letters one of the many orders may have.
    fn longest(&self) -> f32 {
        let longer = if self.sure < LOST { LONGER_WHEN_LOST } else { LONGER };
        longer * self.letters as f32
    }

    /// The orders that somebody may have given, each with its first piece, in every way
    /// that can still be worth more than `most`.
    fn could_be<D: Decode>(
        &'a self,
        language: &'a Language<'a>,
        begun: &Rc<Step<D::Past>>,
        most: f32,
        steps: &mut Steps<D>,
    ) -> ort::Result<Vec<Draft<'a, D::Past>>> {
        let orders = &language.orders;
        let places = orders.begin(self.first.len());
        let places: Vec<Place> = places.filter(|order| self.may_be(orders, *order)).collect();
        let mut drafts = vec![];
        if places.is_empty() {
            return Ok(drafts);
        }
        let (mut tokens, mut step, mut piece, mut sure) = (vec![], begun.clone(), language.token, 0.0);
        for next in self.first {
            step = steps.after(&tokens, &step, piece)?;
            sure += step.chance(*next);
            tokens.push(piece);
            piece = *next;
        }
        for place in places {
            let order = Draft {
                heard: self,
                orders,
                tokens: tokens.clone(),
                step: step.clone(),
                piece,
                place,
                is_whole: false,
                sure,
                worth: self.worth(orders, place),
            };
            let mut ways = order.on(most, steps)?;
            ways.sort_by(|one, other| one.sure.total_cmp(&other.sure));
            while let Some(way) = ways.pop() {
                ways.retain(|other| other.place != way.place || way.sure - other.sure <= CLEARLY);
                drafts.push(way);
            }
        }
        Ok(drafts)
    }

    fn worth(&self, orders: &OwnWords, order: Place) -> f32 {
        let worth = orders.worth_instead_of(order, self.text);
        match orders.kind(order) {
            Kind::Near(_) | Kind::Unique | Kind::App | Kind::Unexpected | Kind::Yes(_) => worth,
            Kind::Alone | Kind::Theirs | Kind::Begins => worth - (LOST - self.sure).max(0.0),
        }
    }
}

impl<Past> Draft<'_, Past> {
    /// What it can be worth at most: no token makes it surer.
    fn hope(&self) -> f32 {
        self.sure + self.worth
    }

    /// The part of its worth counts that is written: an order that is worth much
    /// has much hope before anybody knows whether they said anything like it.
    fn so_far(&self) -> f32 {
        self.sure + self.worth * self.orders.share(self.place)
    }

    /// The order and what comes after it, without what comes next.
    fn written(&self) -> &[usize] {
        &self.tokens[1 + self.heard.first.len()..]
    }

    /// Nobody said so much more than what was heard.
    fn goes_round(&self) -> bool {
        self.written().len() >= self.heard.text.len() + self.orders.letters(self.place)
    }

    /// What only begins an order is none by itself, and no word of theirs is
    /// lost for it. What they made up does something only when it is all they say. And
    /// a breath is near to "uno", but nobody said that.
    fn can_be(&self) -> bool {
        let (written, known) = (self.written(), self.heard.known);
        let goes_on = || self.orders.goes_on(self.place, written);
        match self.orders.kind(self.place) {
            Kind::Near(_) => (known.has_a_voice)(),
            Kind::Theirs => !goes_on() && (known.has_a_voice)(),
            kind if kind.only_begins() => goes_on() && !self.heard.loses_a_word(&known.words.written(written)),
            _ => true,
        }
    }

    /// With its next piece, in every way to go on from there that can still be
    /// worth more than `most`.
    fn on<D: Decode<Past = Past>>(self, most: f32, steps: &mut Steps<D>) -> ort::Result<Vec<Self>> {
        let step = steps.after(&self.tokens, &self.step, self.piece)?;
        let tokens = [&self.tokens[..], &[self.piece]].concat();
        let is_whole = self.is_whole || self.orders.is_over(self.place, step.first);
        let ways: Vec<(usize, Place)> = if is_whole {
            vec![(step.first, self.place)]
        } else {
            self.orders.on(self.place).collect()
        };
        let ways = ways
            .into_iter()
            .map(|(piece, place)| (piece, place, self.sure + step.chance(piece)));
        let hopeful = ways.filter(|(.., sure)| sure + self.worth > most);
        let draft = |(piece, place, sure)| Draft {
            heard: self.heard,
            orders: self.orders,
            tokens: tokens.clone(),
            step: step.clone(),
            piece,
            place,
            is_whole,
            sure,
            worth: self.worth,
        };
        Ok(hopeful.map(draft).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::{SHORT, TOKENS};

    const IN_SPANISH: [&[&str]; 2] = [&[], &["Stage"]];

    /// They said "stage", an order in Spanish. For the model that is so much less
    /// likely than "Abre", and in English it is sure of this.
    fn stage_alone(less: f32, english: &[usize]) -> impl Fn(&[usize]) -> Next {
        move |after| match after {
            [] => vec![(ENGLISH, 9.0)],
            [ENGLISH, rest @ ..] => vec![(*english.get(rest.len()).unwrap_or(&END), 20.0)],
            [SPANISH] => vec![(OPEN, 20.0), (STAGE, 20.0 - less)],
            _ => vec![(END, 20.0)],
        }
    }

    #[test]
    fn an_order_takes_the_place_of_a_short_text_whatever_that_is() {
        for english in [&[SUPER][..], &[DOT], &[SU, PER].repeat(SHORT / 2)] {
            let next = stage_alone(3.0, english);
            assert_eq!(written(&[], 99, &next).0, english);
            assert_eq!(with_orders(IN_SPANISH, &[], 99, &next).0, [STAGE], "{english:?}");
        }
    }

    #[test]
    fn a_text_stays_when_it_is_surer_than_an_order_is_worth() {
        let next = stage_alone(5.0, &[SUPER]);
        assert_eq!(with_orders(IN_SPANISH, &[], 99, &next).0, [SUPER]);
    }

    #[test]
    fn where_the_model_is_lost_an_order_must_be_likely_by_itself() {
        let next = |then: usize, less: f32| {
            move |after: &[usize]| match after {
                [] => vec![(ENGLISH, 9.0)],
                // About 1.9 less at each of these.
                [ENGLISH] => vec![(SU, 1.0)],
                [ENGLISH, SU] => vec![(PER, 1.0)],
                [SPANISH] => vec![(OPEN, 20.0), (STAGE, 20.0 - less)],
                [SPANISH, OPEN] | [SPANISH, OPEN, _] => vec![(SU, 0.1)],
                [SPANISH, STAGE] => vec![(then, 20.0)],
                _ => vec![(END, 20.0)],
            }
        };
        let heard = |order, then, less| with_orders([&[], &[order]], &[], 99, next(then, less)).0;
        assert_eq!(heard("stage", END, 4.0), [STAGE]);
        assert_eq!(heard("stage", END, 5.0), [SU, PER]);
        // Next to that text, one about an app only has to be likelier, and so has one
        // that the model does not expect.
        for (order, enough, too_little) in [("stage super", 10.5, 11.0), ("stage…?", 8.0, 8.5)] {
            assert_eq!(heard(order, SUPER, enough), [STAGE, SUPER], "{order}");
            assert_eq!(heard(order, SUPER, too_little), [SU, PER], "{order}");
        }
    }

    #[test]
    fn the_likeliest_order_is_taken() {
        let next = in_spanish(|after| match after {
            [] => vec![(OPEN, 20.0), (STAGE, 17.0), (SUPER, 18.0)],
            _ => vec![(END, 20.0)],
        });
        for orders in [["stage", "super"], ["super", "stage"]] {
            assert_eq!(with_orders([&[], &orders], &[], 99, &next).0, [SUPER]);
        }
    }

    #[test]
    fn the_likeliest_order_is_taken_in_whatever_language() {
        let next = |english: f32, spanish: f32| {
            move |after: &[usize]| match after {
                [] => vec![(ENGLISH, 9.0)],
                [ENGLISH] => vec![(OPEN, 20.0), (SUPER, 20.0 - english)],
                [SPANISH] => vec![(OPEN, 20.0), (STAGE, 20.0 - spanish)],
                _ => vec![(END, 20.0)],
            }
        };
        let orders: [&[&str]; 2] = [&["super"], &["stage"]];
        assert_eq!(with_orders(orders, &[], 99, next(1.0, 2.0)).0, [SUPER]);
        assert_eq!(with_orders(orders, &[], 99, next(2.0, 1.0)).0, [STAGE]);
    }

    /// "Stay super" is like "stage super", but nobody says that.
    #[test]
    fn an_order_that_nothing_is_like_may_be_less_sure() {
        let next = |less: f32| {
            in_spanish(move |after| match after {
                [] => vec![(STAY, 20.0), (STAGE, 20.0 - less)],
                [_] => vec![(SUPER, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |order, less| with_orders([&[], &[order]], &[], 99, next(less)).0;
        assert_eq!(heard("stage super", 6.9), [STAGE, SUPER]);
        assert_eq!(heard("stage super", 7.1), [STAY, SUPER]);
        assert_eq!(heard("stage", 3.1), [STAY, SUPER], "one alone");
    }

    /// It stands for something that they want done.
    #[test]
    fn one_that_they_made_up_is_heard_when_it_is_all_they_say() {
        let next = |less: f32, then: usize| {
            in_spanish(move |after| match after {
                [] => vec![(STAY, 20.0), (STAGE, 20.0 - less)],
                [STAGE] => vec![(then, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let theirs: [&[&str]; 2] = [&[], &["stage="]];
        let heard = |less, then| with_orders(theirs, &[], 99, next(less, then)).0;
        assert_eq!(heard(13.2, END), [STAGE]);
        assert_eq!(heard(13.4, END), [STAY]);
        assert_eq!(heard(2.0, SUPER), [STAY], "they said more");
        assert_eq!(when_asked(theirs, next(2.0, END)), [STAY], "a line waits for an answer");
        assert_eq!(in_a_breath(theirs, next(2.0, END)), [STAY]);
    }

    /// The model writes nothing but a point for a knock on the table.
    #[test]
    fn none_that_they_made_up_takes_the_place_of_a_silence() {
        let next = in_spanish(|after| match after {
            [] => vec![(DOT, 20.0), (STAGE, 19.0)],
            _ => vec![(END, 20.0)],
        });
        let theirs = [&[][..], &["stage="]];
        assert_eq!(with_orders(theirs, &[], 99, &next), written(&[], 99, &next));
    }

    /// Nobody can expect "stage super", but "stage" begins what they want.
    #[test]
    fn what_begins_an_order_is_heard_whatever_comes_after_it() {
        let next = |less: f32| {
            in_spanish(move |after| match after {
                [] => vec![(STAY, 20.0), (STAGE, 20.0 - less)],
                [_] => vec![(SUPER, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |less| with_orders([&[], &["stage…"]], &[], 99, next(less)).0;
        // "Stay" has two letters wrong.
        assert_eq!(heard(2.9), [STAGE, SUPER]);
        assert_eq!(heard(3.1), [STAY, SUPER]);
    }

    /// "Con la radio" is what people say to each other.
    #[test]
    fn what_the_model_hardly_expects_is_worth_the_same_whatever_is_wrong() {
        for wrong in [STAY, SUPER] {
            let next = |less: f32| {
                in_spanish(move |after| match after {
                    [] => vec![(wrong, 20.0), (STAGE, 20.0 - less)],
                    [_] => vec![(A_BASE, 20.0)],
                    _ => vec![(END, 20.0)],
                })
            };
            let heard = |less| with_orders([&[], &["stage…?"]], &[], 99, next(less));
            assert_eq!(heard(4.4).0, [STAGE, A_BASE]);
            assert_eq!(heard(4.6).0, [wrong, A_BASE]);
            assert_eq!(heard(-1.0), written(&[], 99, next(-1.0)), "it is there already");
        }
    }

    /// "Vale, ponlas" is "vale, pon jazz".
    #[test]
    fn an_order_is_heard_after_what_they_say_first() {
        let next = |first: &'static [usize], less: f32| {
            in_spanish(move |after| match first.get(after.len()) {
                Some(next) => vec![(*next, 20.0)],
                None if after.len() == first.len() => vec![(STAY, 20.0), (STAGE, 20.0 - less)],
                None => vec![(END, 20.0)],
            })
        };
        let heard = |first, less| with_orders([&[], &["stage"]], &[], 99, next(first, less)).0;
        // Two letters of "stay" are wrong.
        assert_eq!(heard(&[OKAY, DOT], 2.9), [OKAY, DOT, STAGE]);
        assert_eq!(heard(&[OKAY, DOT], 3.1), [OKAY, DOT, STAY]);
        assert_eq!(heard(&[SUPER, DOT], 1.0), [SUPER, DOT, STAY], "that says something");
        assert_eq!(heard(&[OKAY], 1.0), [OKAY, STAY], "so does \"no\" without a comma");
    }

    #[test]
    fn what_they_say_first_costs_nothing_when_the_rest_is_right_or_long() {
        for rest in [&[STAGE][..], &[SU; SHORT + 1], &[]] {
            let next = in_spanish(move |after| match after {
                [] => vec![(OKAY, 20.0)],
                [_] => vec![(DOT, 20.0)],
                [_, _, rest_so_far @ ..] => vec![(*rest.get(rest_so_far.len()).unwrap_or(&END), 20.0)],
            });
            let without = written(&[], 99, &next);
            assert_eq!(without.0, [&[OKAY, DOT], rest].concat());
            assert_eq!(with_orders(IN_SPANISH, &[], 99, &next), without, "{rest:?}");
        }
    }

    /// A breath is "Oh." for the model, and that is near to "uno".
    #[test]
    fn without_a_voice_nobody_said_a_number() {
        let next = in_spanish(|after| match after {
            [] => vec![(SUPER, 20.0), (STAGE, 19.9)],
            _ => vec![(END, 20.0)],
        });
        assert_eq!(in_a_breath([&[], &["stage~"]], &next), [SUPER]);
        // What nothing else is near to is known without that.
        assert_eq!(in_a_breath([&[], &["stage"]], &next), [STAGE]);
    }

    /// "Siete" comes out as "hear this", and "siento" is not "siete".
    #[test]
    fn what_much_is_near_to_takes_the_place_of_what_is_hardly_likelier() {
        let next = |less: f32| {
            in_spanish(move |after| match after {
                [] => vec![(SUPER, 20.0), (STAGE, 20.0 - less)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |less| with_orders([&[], &["stage~"]], &[], 99, next(less)).0;
        assert_eq!(heard(1.4), [STAGE]);
        assert_eq!(heard(1.6), [SUPER]);
        let while_a_line_waits = when_asked([&[], &["stage~"]], next(0.1));
        assert_eq!(while_a_line_waits, [SUPER], "\"sí\" is near to \"seis\"");
    }

    /// Headphones that begin too late make "pinco" of "cinco".
    #[test]
    fn what_a_number_without_its_first_sound_is_taken_for_is_that_number() {
        let next = |less: f32| {
            in_spanish(move |after| match after {
                [] => vec![(STAY, 20.0), (STAGE, 20.0 - less)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |less| with_orders([&[], &["stage~"]], &[], 99, next(less)).0;
        assert_eq!(heard(4.2), [STAGE]);
        assert_eq!(heard(4.4), [STAY]);
    }

    /// Whoever stops hard after "sí" says "Stick" for the model.
    #[test]
    fn a_yes_takes_the_place_of_what_the_model_takes_it_for() {
        let next = |wrong: usize, less: f32| {
            in_spanish(move |after| match after {
                [] => vec![(wrong, 20.0), (STAGE, 20.0 - less)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |wrong, less| when_asked([&[], &["stage!"]], next(wrong, less));
        assert_eq!(heard(STAY, 4.2), [STAGE]);
        assert_eq!(heard(STAY, 4.4), [STAY]);
        assert_eq!(heard(SUPER, 0.1), [SUPER], "that is nothing like it");
        let when_nothing_waits = with_orders([&[], &["stage!"]], &[], 99, next(STAY, 0.1));
        assert_eq!(when_nothing_waits, written(&[], 99, next(STAY, 0.1)));
    }

    /// "Cancela" may come out as "sí" while a line waits, too.
    #[test]
    fn an_order_takes_the_place_of_a_yes_as_of_anything_else() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAGE, 20.0), (SUPER, 19.0)],
            _ => vec![(END, 20.0)],
        });
        assert_eq!(when_asked([&[], &["stage!", "super"]], &next), [SUPER]);
    }

    /// Half a word can sound like it, and a cough is "Okay".
    #[test]
    fn where_the_model_is_lost_nobody_said_yes() {
        let next = |word: usize, sure: f32| {
            in_spanish(move |after| match after {
                [] => vec![(word, sure), (STAGE, sure - 0.1)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |word, sure| when_asked([&[], &["stage!"]], next(word, sure));
        assert_eq!((heard(STAY, 6.0), heard(STAY, 2.0)), (vec![STAGE], vec![STAY]));
        assert_eq!((heard(OKAY, 6.0), heard(OKAY, 2.0)), (vec![OKAY], vec![]));
        // It is what they said when it can let nothing go. And so is all else, as a "no" is.
        assert_eq!(with_orders([&[], &["stage!"]], &[], 99, next(OKAY, 2.0)).0, [OKAY]);
        assert_eq!(heard(SUPER, 2.0), [SUPER]);
    }

    /// With an open microphone and nobody talking, "Okay" is written again and again.
    #[test]
    fn where_the_model_is_lost_a_lone_word_may_be_nobody() {
        let next = |text: &'static [usize], sure: f32| {
            in_spanish(move |after| match (after.len(), text.get(after.len())) {
                (0, Some(word)) => vec![(*word, sure)],
                (_, Some(word)) => vec![(*word, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let nothing = [&[][..], &[]];
        for (text, sure, in_doubt) in [
            (&[OKAY][..], 2.0, true),
            (&[OKAY, DOT], 2.0, true),
            (&[THANK, YOU, DOT], 2.0, true),
            (&[OKAY], 6.0, false),
            (&[THANK, YOU], 6.0, false),
            // They say more, or something else.
            (&[OKAY, SUPER], 2.0, false),
            (&[THANK, YOU, SUPER], 2.0, false),
            (&[SUPER], 2.0, false),
        ] {
            let heard = with_it_open(nothing, next(text, sure));
            assert_eq!(heard, (text.to_vec(), in_doubt), "{text:?} at {sure}");
        }
        let theirs = with_it_open([&[], &["okay="]], next(&[OKAY], 2.0));
        assert_eq!(theirs, (vec![OKAY], false), "it stands for something");
    }

    /// "Encierra eso" has "cierra" in it.
    #[test]
    fn a_longer_word_with_what_begins_an_order_stays() {
        let next = in_spanish(|after| match after {
            [] => vec![(SUPER, 20.0), (STAGE, 19.0)],
            [SUPER] => vec![(STAGE, 20.0)],
            [STAGE] => vec![(SUPER, 20.0)],
            _ => vec![(END, 20.0)],
        });
        let (text, read) = with_orders([&[], &["stage…"]], &[], 99, &next);
        assert_eq!((text, read), written(&[], 99, &next));
    }

    #[test]
    fn what_begins_an_order_is_none_by_itself() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAY, 20.0), (STAGE, 19.0)],
            [_] => vec![(DOT, 20.0)],
            _ => vec![(END, 20.0)],
        });
        assert_eq!(with_orders([&[], &["stage…"]], &[], 99, &next).0, [STAY, DOT]);
        assert_eq!(with_orders([&[], &["stage"]], &[], 99, &next).0, [STAGE, DOT]);
    }

    #[test]
    fn an_order_that_begins_right_may_go_on_wrong() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAGE, 20.0)],
            [STAGE] => vec![(A_BASE, 20.0), (SUPER, 16.0)],
            _ => vec![(END, 20.0)],
        });
        let (text, read) = with_orders([&[], &["stage…"]], &[], 99, &next);
        assert_eq!((text, read), written(&[], 99, &next), "it costs nothing");
        let orders = [&[][..], &["stage…", "stage super"]];
        assert_eq!(with_orders(orders, &[], 99, &next).0, [STAGE, SUPER]);
    }

    #[test]
    fn an_order_about_a_word_of_theirs_is_heard() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAY, 20.0), (STAGE, 17.5)],
            [_] => vec![(SUPA, 20.0)],
            [_, SUPA] => vec![(BASE, 20.0)],
            _ => vec![(END, 20.0)],
        });
        let heard = |order| with_orders([&[], &[order]], &["Supabase"], 99, &next).0;
        assert_eq!(heard("stage supabase"), [STAGE, SUPA, BASE]);
        assert_eq!(heard("stage…"), [STAGE, SUPA, BASE]);
        assert_eq!(heard("stage supabase="), [STAGE, SUPA, BASE]);
        assert_eq!(heard("stage"), [STAY, SUPA, BASE], "it was not said alone");
    }

    /// "Sierra Supabase" would be "cierra super base".
    #[test]
    fn a_word_of_theirs_is_not_lost_for_what_begins_an_order() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAY, 20.0), (STAGE, 19.0)],
            [STAY] => vec![(SUPER, 20.0), (SUPA, 19.0)],
            [_] => vec![(SUPER, 20.0)],
            [.., SUPER] => vec![(A_BASE, 20.0)],
            [.., SUPA] => vec![(BASE, 20.0)],
            _ => vec![(END, 20.0)],
        });
        let heard = |words| with_orders([&[], &["stage…"]], words, 99, &next).0;
        assert_eq!(heard(&["Supabase"]), [STAY, SUPA, BASE]);
        assert_eq!(heard(&[]), [STAGE, SUPER, A_BASE]);
    }

    /// The first one that is likely enough spares the rest.
    #[test]
    fn what_cannot_be_the_best_order_is_not_read() {
        let next = in_spanish(|after| match after {
            [] => vec![(SU, 20.0), (STAGE, 18.0)],
            [SU] => vec![(PABASE, 20.0)],
            [STAGE] => vec![(SUPER, 20.0), (SUPA, 18.0), (A_BASE, 16.0)],
            _ => vec![(END, 20.0)],
        });
        let (_, of_text) = written(&[], 99, &next);
        for orders in [
            ["stage base", "stage super", "stage supabase"],
            ["stage supabase", "stage super", "stage base"],
        ] {
            let (text, read) = with_orders([&[], &orders], &[], 99, &next);
            assert_eq!(text, [STAGE, SUPER]);
            assert_eq!(read[of_text.len()..], [&[SPANISH, STAGE][..], &[SPANISH, STAGE, SUPER]]);
        }
    }

    #[test]
    fn the_order_that_fits_best_so_far_goes_on_first() {
        let next = in_spanish(|after| match after {
            [] => vec![(SU, 20.0), (STAGE, 19.0), (STAY, 17.5)],
            [SU] => vec![(PABASE, 20.0)],
            [STAGE] => vec![(SU, 20.0), (SUPA, 18.0)],
            [STAGE, SUPA] => vec![(BASE, 20.0)],
            _ => vec![(END, 20.0)],
        });
        let (_, of_text) = written(&[], 99, &next);
        let (text, read) = with_orders([&[], &["stay base", "stage supabase"]], &[], 99, &next);
        assert_eq!(text, [STAGE, SUPA, BASE]);
        let of_orders = &read[of_text.len()..];
        let right = [
            &[SPANISH, STAGE][..],
            &[SPANISH, STAGE, SUPA],
            &[SPANISH, STAGE, SUPA, BASE],
        ];
        assert_eq!(of_orders[..3], right, "though less can still come of it");
        assert_eq!(of_orders[3], [SPANISH, STAY]);
    }

    /// Nobody waits longer for it.
    #[test]
    fn after_so_many_tokens_the_best_order_so_far_is_taken() {
        let endless = "stay".to_owned() + &" super base".repeat(9);
        let next = in_spanish(|after| match after {
            [] => vec![(SU, 20.0), (STAGE, 19.0), (STAY, 18.0)],
            [SU, rest @ ..] if rest.len() < 9 => vec![(PABASE, 20.0)],
            [STAGE] => vec![(SU, 20.0), (SUPER, 18.0)],
            [STAY, rest @ ..] => vec![([SUPER, A_BASE][rest.len() % 2], 20.0)],
            _ => vec![(END, 20.0)],
        });
        let (_, of_text) = written(&[], 99, &next);
        let (text, read) = with_orders([&[], &["stage super", &endless]], &[], 99, &next);
        assert_eq!(text, [STAGE, SUPER]);
        assert_eq!(read.len(), of_text.len() + TOKENS);
    }

    /// "Su" is likelier than "Supa", but nothing goes on to "Supabase" from there.
    #[test]
    fn an_order_is_found_on_a_way_that_is_less_likely_at_first() {
        let next = in_spanish(|after| match after {
            [] => vec![(SU, 20.0), (STAGE, 18.0)],
            [SU] => vec![(PABASE, 20.0)],
            [STAGE] => vec![(SU, 20.0), (SUPA, 18.0)],
            [STAGE, SUPA] => vec![(BASE, 20.0)],
            _ => vec![(END, 20.0)],
        });
        let (text, _) = with_orders([&[], &["stage supabase"]], &[], 99, next);
        assert_eq!(text, [STAGE, SUPA, BASE]);
    }

    /// "Abre" at the beginning, and "abre" after "vale,".
    #[test]
    fn an_order_begins_with_a_capital_letter_or_without_one() {
        let next = |small: f32| {
            in_spanish(move |after| match after {
                [] => vec![(STAY, 20.0), (OKAY, 19.0), (SMALL_OKAY, small)],
                [SMALL_OKAY] => vec![(A_BASE, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |small| with_orders([&[], &["okay base"]], &[], 99, next(small)).0;
        assert_eq!(heard(17.1), [SMALL_OKAY, A_BASE]);
        assert_eq!(heard(16.9), [STAY], "nobody waits for what is clearly less likely");
    }

    /// Whoever says "sí" did not say "abre WhatsApp".
    #[test]
    fn an_order_about_an_app_is_not_looked_for_in_much_less() {
        let next = |others: &'static [(usize, f32)]| {
            in_spanish(move |after| match after {
                [] => [&[(STAY, 20.0), (STAGE, 19.0)], others].concat(),
                [STAGE] => vec![(SU, 20.0), (SUPER, 20.0), (SUPA, 20.0)],
                [STAGE, SUPA] => vec![(BASE, 20.0)],
                _ => vec![(END, 20.0)],
            })
        };
        let heard = |order, others| with_orders([&[], &[order]], &[], 99, next(others));
        let text = |others| written(&[], 99, next(others));
        assert_eq!(heard("stage su", &[]).0, [STAGE, SU]);
        assert_eq!(heard("stage super", &[]), text(&[]));
        // The model is lost: it may be this or that.
        let lost = &[(SU, 19.9), (SUPER, 19.9)];
        assert_eq!(heard("stage super", lost).0, [STAGE, SUPER]);
        assert_eq!(heard("stage supabase", lost), text(lost));
    }

    #[test]
    fn what_an_order_and_the_text_begin_with_is_read_once() {
        let next = in_spanish(|after| match after {
            [] => vec![(STAGE, 20.0)],
            [STAGE] => vec![(A_BASE, 20.0), (SUPER, 18.0)],
            _ => vec![(END, 20.0)],
        });
        let (text, read) = with_orders([&[], &["stage super"]], &[], 99, next);
        assert_eq!(text, [STAGE, SUPER]);
        assert_eq!(read.iter().filter(|read| **read == [SPANISH, STAGE]).count(), 1);
    }

    #[test]
    fn what_many_orders_begin_with_is_read_once() {
        let next = in_spanish(|after| match after {
            [] => vec![(SU, 20.0), (STAGE, 18.0)],
            [SU] => vec![(PABASE, 20.0)],
            [STAGE] => vec![(SUPA, 20.0), (SUPER, 19.0), (A_BASE, 18.0)],
            _ => vec![(END, 20.0)],
        });
        let orders = ["stage base", "stage super", "stage super s", "stage"];
        let (text, mut read) = with_orders([&[], &orders], &[], 99, next);
        assert_eq!(text, [STAGE, SUPER]);
        let all = read.len();
        read.sort();
        read.dedup();
        assert_eq!(read.len(), all, "{read:?}");
    }

    #[test]
    fn what_they_say_after_an_order_is_written_too() {
        let next = in_spanish(|after| match after {
            [] => vec![(OPEN, 20.0), (STAGE, 18.0)],
            [STAGE] => vec![(SUPER, 20.0)],
            _ => vec![(END, 20.0)],
        });
        assert_eq!(with_orders(IN_SPANISH, &[], 99, next).0, [STAGE, SUPER]);
    }

    /// Where it is nothing for an order, nobody waits for it either.
    #[test]
    fn a_text_that_is_no_order_stays_and_costs_nothing() {
        for (what, english, own) in [
            ("they say more", &[SU; SHORT + 1][..], ""),
            ("nobody said anything", &[], ""),
            ("one stands there", &[STAGE, DOT], ""),
            ("one is a part of it: \"don't send it\"", &[SUPER, STAGE, S], ""),
            ("it is a word of their own", &[SUPA, BASE], "Supabase"),
        ] {
            let next = stage_alone(3.0, english);
            let without = written(&[own], 99, &next);
            assert_eq!(without.0, english);
            assert_eq!(with_orders(IN_SPANISH, &[own], 99, &next), without, "{what}");
        }
    }

    /// "Para" is in "abre para ellos desktop".
    #[test]
    fn a_text_with_an_order_inside_of_it_may_be_about_an_app() {
        let next = |english| {
            move |after: &[usize]| match after {
                [] => vec![(ENGLISH, 9.0)],
                [ENGLISH, rest @ ..] if rest.len() < 2 => vec![([STAGE, english][rest.len()], 20.0)],
                [SPANISH] => vec![(OPEN, 20.0), (STAY, 20.0), (SUPER, 17.0)],
                [SPANISH, SUPER] => vec![(A_BASE, 20.0)],
                _ => vec![(END, 20.0)],
            }
        };
        let heard = |orders: &[&str], english| with_orders([&[], orders], &[], 99, next(english));
        assert_eq!(heard(&["stage", "super base"], PER).0, [SUPER, A_BASE]);
        assert_eq!(heard(&["stage", "stay"], PER).0, [STAGE, PER], "but not another one");
        // Where it is all of the text, that is right.
        let as_it_is = written(&[], 99, next(DOT));
        assert_eq!(heard(&["stage", "super base"], DOT), as_it_is);
    }

    #[test]
    fn an_order_belongs_to_its_language() {
        let next = |after: &[usize]| match after {
            [] => vec![(ENGLISH, 9.0)],
            [ENGLISH] => vec![(SUPER, 20.0), (STAGE, 19.0)],
            [SPANISH] => vec![(OPEN, 9.0), (SU, 9.0)],
            _ => vec![(END, 20.0)],
        };
        assert_eq!(with_orders(IN_SPANISH, &[], 99, next).0, [SUPER]);
    }
}
