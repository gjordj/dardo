//! A payment that Dardo is about to make, and what came of it. It has a card of its own.

use std::time::{Duration, Instant};

use dardo_protocol::Payment;

use crate::life::earliest;
use crate::notice::Stops;
use crate::stay::Stay;

/// What there is to say to it, and what it says in the end, in their language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayWords {
    /// What stands before the two words to say, between them, and behind them: "Say ", " or ", "".
    pub say: [&'static str; 3],
    pub no: &'static str,
    /// The only yes that pays: "Yes, pay".
    pub yes: &'static str,
    /// The page has the order: "Paid".
    pub paid: &'static str,
    /// Nothing goes out: "Canceled".
    pub cancelled: &'static str,
}

/// From its coming until the card stands. Nobody can read it before that.
pub(crate) const STANDS: Duration = Duration::from_millis(260);
/// How long all of it takes to go.
pub(crate) const GOES: Duration = Duration::from_millis(320);
/// The word that they said fills with light before anything else happens on the card: they
/// see that they were heard. A no takes a little less.
const YES: Duration = Duration::from_millis(700);
const NO: Duration = Duration::from_millis(650);
/// So long one sees what came of it.
const PAID: Duration = Duration::from_millis(2200);
const CANCELLED: Duration = Duration::from_secs(1);
/// Whoever heard them aloud tells within that what it was.
const TOLD: Duration = Duration::from_secs(2);
/// While it pays its card is on the page that says what comes of it, and they may have to do something
/// there, as to write a code. So it goes once Dardo has seen that page, but for the time that they
/// need to see that it pays, and at the latest after so long.
const PAYS_AT_LEAST: Duration = Duration::from_secs(1);
const PAYS_AT_MOST: Duration = Duration::from_secs(5);
/// Its light moves so long after they were last at it. Then it stands still until they are again.
const AWAKE: Duration = Duration::from_secs(30);
/// The words nod no more than once in so long.
const NODS: Duration = Duration::from_millis(1200);

/// What its card is about. The question itself and the time that is left are where those of
/// everything else are: which yes counts is nothing that this knows.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Paying {
    pub payment: Payment,
    /// "Pay 18.40 € to Tostado?".
    pub about: String,
    pub words: PayWords,
    /// It goes by itself unless they stop it like that. `None`: it waits for their yes.
    pub stops: Option<Stops>,
    /// When its card came up: once more when it had gone, and something came of it.
    pub up: Instant,
    /// When these words did: they can be in another language since.
    pub since: Instant,
    /// When they were last at it.
    stirred: Instant,
    nodded: Option<Instant>,
    is_pointed: bool,
    they_talk: bool,
    /// When their yes came, or its time was over.
    yes: Option<Instant>,
    /// When Dardo saw the page after that.
    seen: Option<Instant>,
    end: Option<End>,
}

/// What came of it, and from when on one sees that.
#[derive(Debug, Clone, PartialEq)]
struct End {
    came: Came,
    since: Instant,
    /// When they said no.
    no: Option<Instant>,
    stay: Stay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Came {
    /// The page has the order.
    Paid,
    /// They did not want it.
    Cancelled,
    /// It did not work. Why is said where all that goes wrong is.
    Failed,
    /// Nobody can tell.
    Unknown,
}

/// How many seconds ago each part of it began. `None`: it has not.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Beat {
    pub up: f64,
    /// They said it, and its word fills with light.
    pub yes: Option<f64>,
    pub no: Option<f64>,
    /// Dardo presses the shop's button.
    pub pays: Option<f64>,
    pub paid: Option<f64>,
    /// Nothing comes of it.
    pub off: Option<f64>,
    pub goes: Option<f64>,
    /// The words to say nod.
    pub nods: Option<f64>,
    /// Its light stands still.
    pub rests: Option<f64>,
}

impl Paying {
    /// `before`: what is there. The same payment asked once more is still on that card.
    pub fn new(
        (payment, about): (Payment, String),
        words: PayWords,
        stops: Option<Stops>,
        before: Option<&Paying>,
        now: Instant,
    ) -> Paying {
        let same = before.filter(|before| before.asks() && before.payment == payment);
        Paying {
            up: same.map_or(now, |same| same.up),
            payment,
            about,
            words,
            stops,
            since: now,
            stirred: now,
            nodded: None,
            is_pointed: false,
            they_talk: false,
            yes: None,
            seen: None,
            end: None,
        }
    }

    /// Whether it waits still, for them or for its time.
    pub fn asks(&self) -> bool {
        self.yes.is_none() && self.end.is_none()
    }

    /// The pointer is on it, or on the words below it.
    pub fn point(&mut self, is_on: bool, now: Instant) {
        if is_on || self.is_pointed {
            self.stirred = now;
        }
        self.is_pointed = is_on;
        if let Some(End {
            came: Came::Failed,
            stay,
            ..
        }) = &mut self.end
        {
            stay.point(is_on, now);
        }
    }

    pub fn talk(&mut self, talks: bool, now: Instant) {
        self.they_talk = talks;
        self.stirred = now;
    }

    /// Whether they are at it, so that its time does not run.
    pub fn is_held(&self) -> bool {
        self.is_pointed || self.they_talk
    }

    pub fn nod(&mut self, now: Instant) {
        let is_soon = self.nodded.is_some_and(|nodded| now < nodded + NODS);
        if self.asks() && !is_soon {
            self.nodded = Some(now);
            self.stirred = now;
        }
    }

    /// Their yes came, or its time is over. Whoever thought that nothing comes of it was wrong.
    pub fn pays(&mut self, now: Instant) {
        if !self.is(Came::Paid) {
            self.yes = self.yes.or(Some(now));
            self.end = None;
        }
    }

    /// Dardo sees the page since it pressed the shop's button.
    pub fn is_seen(&mut self, now: Instant) {
        self.seen = self.seen.or(Some(now));
    }

    pub fn paid(&mut self, now: Instant) {
        let since = self.pays_since().unwrap_or(now).max(now);
        self.ends(Came::Paid, since, |since| Stay::of(PAID, since));
    }

    /// They do not want it, or not any more.
    pub fn cancelled(&mut self, now: Instant) {
        // Nothing fills what ends by itself but its time.
        let no = Some(now).filter(|_| self.stops.is_none() && self.yes.is_none());
        // After their yes this can be because it costs something else by now, and then they are asked
        // again in a moment: that is all there is to see.
        let is_at_once = no.is_none() && self.yes.is_none();
        let since = if is_at_once { now } else { now + NO };
        self.ends(Came::Cancelled, since, |since| Stay::of(CANCELLED, since));
        if let Some(end) = self.end.as_mut().filter(|end| end.came == Came::Cancelled) {
            end.no = end.no.or(no);
        }
    }

    /// As long as one reads why.
    pub fn failed(&mut self, why: &str, now: Instant) {
        self.ends(Came::Failed, now, |since| Stay::to_read(why, since));
    }

    /// Nothing is known of it.
    pub fn leaves(&mut self, now: Instant) {
        self.ends(Came::Unknown, now, |since| Stay::of(Duration::ZERO, since));
    }

    /// They said something, and it will be told whether that was a yes.
    pub fn was_heard(&mut self, now: Instant) {
        self.leaves(now + TOLD);
    }

    fn ends(&mut self, came: Came, since: Instant, stays: impl FnOnce(Instant) -> Stay) {
        // What is paid stays paid.
        if self.is(came) || self.is(Came::Paid) {
            return;
        }
        let since = match self.goes_since(since) {
            // It has nothing to say, and is on its way already.
            Some(goes) if came == Came::Unknown => goes,
            // It comes once more to say it.
            Some(_) if self.is_gone(since) => {
                self.up = since;
                since + STANDS
            }
            _ => since,
        };
        self.end = Some(End {
            came,
            since,
            no: None,
            stay: stays(since),
        });
    }

    fn is(&self, came: Came) -> bool {
        self.end.as_ref().is_some_and(|end| end.came == came)
    }

    /// Whether Dardo has begun to pay, and nobody knows yet what comes of it.
    pub fn is_paying(&self) -> bool {
        self.yes.is_some() && self.end.is_none()
    }

    /// From when on one sees that Dardo pays.
    fn pays_since(&self) -> Option<Instant> {
        // Nobody said anything when its time was over.
        let heard = if self.stops.is_some() { Duration::ZERO } else { YES };
        self.yes.map(|yes| yes + heard)
    }

    fn goes_since(&self, now: Instant) -> Option<Instant> {
        match &self.end {
            Some(end) => end.stay.over(now),
            None => self.leaves_the_page().filter(|over| now >= *over),
        }
    }

    /// From when on they see all of the page while it pays.
    fn leaves_the_page(&self) -> Option<Instant> {
        let pays = self.pays_since()?;
        let seen = self.seen.map(|seen| seen.max(pays + PAYS_AT_LEAST));
        earliest([seen, Some(pays + PAYS_AT_MOST)])
    }

    /// Nobody sees it now. While it pays it can come once more.
    pub fn is_gone(&self, now: Instant) -> bool {
        self.goes_since(now).is_some_and(|goes| now >= goes + GOES)
    }

    /// It is gone, and nothing more can come of it.
    pub fn is_over(&self, now: Instant) -> bool {
        self.end.is_some() && self.is_gone(now)
    }

    /// Whether one still sees what there is to say to it.
    pub fn is_asked(&self, now: Instant) -> bool {
        let ends = self.end.as_ref().map(|end| end.since);
        earliest([self.pays_since(), ends]).is_none_or(|over| now < over)
    }

    /// What it is about, for the card that knows neither who gets it nor how much. What there is
    /// to say to it stands below that already.
    pub fn in_short(&self) -> String {
        let sentences = sentences(&self.about).into_iter();
        let short: String = sentences.filter(|it| !it.contains(self.words.yes)).collect();
        match short.trim() {
            "" => self.about.clone(),
            short => short.into(),
        }
    }

    /// The word for what came of it, below its card, and since when.
    pub fn says(&self, now: Instant) -> Option<(&'static str, Instant)> {
        let end = self.end.as_ref()?;
        let is_said = end.came == Came::Cancelled && now >= end.since && end.stay.over(now).is_none();
        is_said.then_some((self.words.cancelled, end.since))
    }

    /// Since when what is below its card is there: the words to say, or that word.
    pub fn below_since(&self, now: Instant) -> Instant {
        self.says(now).map_or(self.since, |(_, since)| since)
    }

    /// What came of it, once one sees that, and since when.
    pub fn end(&self, now: Instant) -> Option<(Came, Instant)> {
        let end = self.end.as_ref().filter(|end| now >= end.since);
        end.map(|end| (end.came, end.since))
    }

    pub fn beat(&self, now: Instant) -> Beat {
        let ago = |since: Option<Instant>| Some(now.checked_duration_since(since?)?.as_secs_f64());
        let ended = |are: &[Came]| {
            let end = self.end.as_ref().filter(|end| are.contains(&end.came));
            end.map(|end| end.since)
        };
        let waits = self.asks() && self.stops.is_none();
        Beat {
            up: ago(Some(self.up)).unwrap_or_default(),
            yes: ago(self.yes.filter(|_| self.stops.is_none())),
            no: ago(self.end.as_ref().and_then(|end| end.no)),
            pays: ago(self.pays_since()),
            paid: ago(ended(&[Came::Paid])),
            off: ago(ended(&[Came::Cancelled, Came::Failed])),
            goes: ago(self.goes_since(now)),
            nods: ago(self.nodded),
            rests: ago(Some(self.stirred + AWAKE).filter(|_| waits)),
        }
    }

    /// When it looks different the next time by itself, as in `Life::changes`.
    pub fn changes(&self, now: Instant) -> Option<Instant> {
        const SETTLES: Duration = Duration::from_secs(1);
        if self.is_gone(now) {
            return None;
        }
        let moves = match &self.end {
            _ if self.goes_since(now).is_some() => true,
            Some(End { came: Came::Paid, .. }) => true,
            Some(end) => now < end.since + SETTLES,
            None if self.stops.is_none() && self.asks() => now < self.stirred + AWAKE + SETTLES,
            None => true,
        };
        if moves {
            return Some(now);
        }
        self.end.as_ref().and_then(|end| end.stay.until())
    }
}

/// A dot in the middle of a number ends none.
fn sentences(text: &str) -> Vec<String> {
    const ENDS: [char; 11] = ['.', '?', '!', ';', '\u{37e}', '؟', '۔', '।', '。', '？', '！'];
    let mut sentences: Vec<String> = vec![];
    for part in text.split_inclusive(ENDS) {
        let goes_on = part.starts_with(|c: char| c.is_ascii_digit());
        match sentences.last_mut().filter(|last| goes_on && last.ends_with('.')) {
            Some(last) => last.push_str(part),
            None => sentences.push(part.into()),
        }
    }
    sentences
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Two bags of coffee in a shop that nobody has.
    pub fn coffee() -> Payment {
        Payment {
            amount: Some("18,40 €".into()),
            to: Some("Tostado".into()),
            what: Some("2 bags of coffee".into()),
        }
    }

    pub const WORDS: PayWords = PayWords {
        say: ["Say ", " or ", ""],
        no: "cancel",
        yes: "yes, pay",
        paid: "Paid",
        cancelled: "Canceled",
    };

    fn paying(start: Instant) -> Paying {
        Paying::new((coffee(), "Pay 18,40 € to Tostado?".into()), WORDS, None, None, start)
    }

    #[test]
    fn it_waits_for_them_without_an_end() {
        let start = Instant::now();
        let paying = paying(start);
        let late = start + Duration::from_secs(24 * 60 * 60);
        assert!(paying.asks() && paying.is_asked(late) && !paying.is_gone(late));
        assert_eq!(paying.changes(late), None, "and nothing is painted all that time");
        assert_eq!(paying.beat(late).pays, None);
    }

    #[test]
    fn only_the_page_makes_it_paid() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        paying.pays(at(1000));
        for ms in [1000, 1700, 6699, 6700, 30_000, 90_000] {
            assert_eq!(paying.beat(at(ms)).paid, None, "after {ms}");
        }
        paying.paid(at(5000));
        assert_eq!(paying.beat(at(6000)).paid, Some(1.0));
        assert!(!paying.is_gone(at(7519)) && paying.is_gone(at(7520)));
    }

    /// The bank wants a code on the page that its card is on.
    #[test]
    fn it_is_off_the_page_while_it_pays_and_comes_back_to_say_what_came_of_it() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        for (seen, goes) in [(None, 6700), (Some(1800), 2700), (Some(4000), 4000), (Some(9000), 6700)] {
            let mut paying = paying(start);
            paying.pays(at(1000));
            if let Some(seen) = seen {
                paying.is_seen(at(seen));
            }
            assert_eq!(paying.beat(at(goes - 1)).goes, None, "{seen:?}");
            assert!(paying.beat(at(goes)).goes.is_some() && !paying.is_gone(at(goes + 319)));
            assert!(
                paying.is_gone(at(goes + 320)) && !paying.is_over(at(80_000)),
                "{seen:?}"
            );
            assert_eq!(paying.changes(at(80_000)), None, "nothing is painted meanwhile");

            let ended = |end: &dyn Fn(&mut Paying)| {
                let mut paying = paying.clone();
                end(&mut paying);
                paying
            };
            let paid = ended(&|paying| paying.paid(at(80_000)));
            assert_eq!((paid.up, paid.is_gone(at(80_000))), (at(80_000), false));
            assert_eq!(paid.end(at(80_259)), None, "first it stands");
            assert_eq!(paid.end(at(80_260)), Some((Came::Paid, at(80_260))));
            assert!(!paid.is_over(at(82_779)) && paid.is_over(at(82_780)));
            let failed = ended(&|paying| paying.failed("Nobody knows", at(80_000)));
            assert_eq!(failed.end(at(80_260)), Some((Came::Failed, at(80_260))));
            let unknown = ended(&|paying| paying.leaves(at(80_000)));
            assert!(unknown.is_over(at(80_000)), "it does not come to say nothing");
        }
    }

    /// "Sí, paga… no, cancela."
    #[test]
    fn a_no_after_their_yes_is_seen_unless_they_are_asked_again() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        paying.pays(at(1000));
        paying.cancelled(at(1500));
        assert_eq!((paying.end(at(2149)), paying.beat(at(2149)).no), (None, None));
        assert_eq!(paying.says(at(2150)), Some(("Canceled", at(2150))));
        assert!(paying.is_gone(at(3470)));
    }

    #[test]
    fn they_see_first_that_they_were_heard() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut yes = paying(start);
        yes.pays(at(1000));
        yes.pays(at(1200));
        assert!(yes.is_asked(at(1699)) && !yes.is_asked(at(1700)));
        assert_eq!((yes.beat(at(1500)).yes, yes.beat(at(1500)).pays), (Some(0.5), None));
        assert_eq!(yes.beat(at(2200)).pays, Some(0.5));
        let mut no = paying(start);
        no.cancelled(at(1000));
        assert_eq!((no.beat(at(1500)).no, no.says(at(1500))), (Some(0.5), None));
        assert_eq!(no.says(at(1650)), Some(("Canceled", at(1650))));
        assert!(!no.is_gone(at(2969)) && no.is_gone(at(2970)));
    }

    #[test]
    fn a_no_that_was_none_is_taken_back_and_what_is_paid_is_not() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        paying.was_heard(at(1000));
        assert!(paying.is_asked(at(2999)), "it is told in a moment what it was");
        paying.pays(at(1300));
        assert!(paying.is_paying() && !paying.is_gone(at(6000)));
        paying.paid(at(6000));
        paying.pays(at(6100));
        assert!(!paying.is_paying());
        assert_eq!(paying.end(at(6100)), Some((Came::Paid, at(6000))));
    }

    #[test]
    fn its_card_does_not_repeat_what_stands_below_it() {
        let short = |about: &str| {
            let about = (coffee(), about.to_owned());
            Paying::new(about, WORDS, None, None, Instant::now()).in_short()
        };
        for (about, on_the_card) in [
            ("Press “Buy”? Say “yes, pay”", "Press “Buy”?"),
            ("To pay, say “yes, pay”. Press “Buy”?", "Press “Buy”?"),
            ("Pay 1.234,50 €? Say “yes, pay”", "Pay 1.234,50 €?"),
            ("भुगतान के लिए “yes, pay” कहें। भुगतान करूँ?", "भुगतान करूँ?"),
            ("Say “yes, pay”", "Say “yes, pay”"),
            ("Press “Buy”?", "Press “Buy”?"),
            // As in Thai, where nothing ends a sentence. Half a sum would be another one.
            (
                "Press “$9.99 now or $99.50 a year” Say “yes, pay”",
                "Press “$9.99 now or $99.50 a year” Say “yes, pay”",
            ),
        ] {
            assert_eq!(short(about), on_the_card);
        }
    }

    #[test]
    fn why_it_did_not_work_stays_to_be_read() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        paying.pays(at(0));
        paying.failed("The card was refused", at(4000));
        assert_eq!(paying.beat(at(5000)).off, Some(1.0));
        assert_eq!(paying.changes(at(6000)), Some(at(8200)));
        paying.point(true, at(6000));
        assert!(!paying.is_gone(at(60_000)), "the pointer is on it");
        paying.point(false, at(60_000));
        assert!(paying.is_gone(at(63_320)));
    }

    #[test]
    fn the_words_nod_once_in_a_while() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        paying.nod(at(1000));
        paying.nod(at(2199));
        assert_eq!(paying.beat(at(2199)).nods, Some(1.199));
        paying.nod(at(2200));
        assert_eq!(paying.beat(at(2200)).nods, Some(0.0));
        paying.pays(at(4000));
        paying.nod(at(4000));
        assert_eq!(paying.beat(at(4000)).nods, Some(1.8), "it was heard");
    }

    #[test]
    fn its_light_rests_until_they_are_at_it_again() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut paying = paying(start);
        assert_eq!(paying.changes(at(30_500)), Some(at(30_500)));
        assert_eq!(
            (paying.beat(at(31_000)).rests, paying.changes(at(31_000))),
            (Some(1.0), None)
        );
        paying.talk(true, at(40_000));
        assert_eq!(
            (paying.beat(at(40_000)).rests, paying.changes(at(40_000))),
            (None, Some(at(40_000)))
        );
    }

    #[test]
    fn the_same_payment_asked_again_is_on_the_same_card() {
        let start = Instant::now();
        let later = start + Duration::from_secs(4);
        let first = paying(start);
        let again = |payment| Paying::new((payment, String::new()), WORDS, None, Some(&first), later);
        assert_eq!((again(coffee()).up, again(coffee()).since), (start, later));
        let other = Payment {
            amount: Some("19,90 €".into()),
            ..coffee()
        };
        assert_eq!(again(other).up, later);
    }
}
