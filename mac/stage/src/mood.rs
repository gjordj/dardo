//! What the companion is doing, which its light tells, and VoiceOver in a word.

use std::time::{Duration, Instant};

use dardo_language::Texts;
use dardo_protocol::Label;

use crate::life::earliest;
use crate::stay::Stay;

/// How long it shows that something is done.
const DONE: Duration = Duration::from_secs(4);
/// What is over sooner needs no button that stops it.
const SOON: Duration = Duration::from_millis(800);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    Idle,
    /// They may speak in a moment: the microphone does not hear them yet.
    Waking,
    Listening,
    Thinking,
    /// There is no internet, and it says so.
    Offline,
    /// There still is none.
    StillOffline,
    Working,
    Asking,
    Paused,
    Error,
    Done,
}

impl Mood {
    /// A light runs through it, for as long as something goes on that they wait for.
    pub fn has_light(self) -> bool {
        matches!(self, Mood::Thinking | Mood::Working)
    }
}

/// Since when it is in a mood, and why.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct State {
    /// What went wrong. Empty: nothing did.
    pub words: String,
    pub mood: Mood,
    pub since: Instant,
}

/// What it is doing, and for a while what just happened.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Moods {
    steady: State,
    /// Since when the model thinks about what they said in the conversation.
    thinks: Option<Instant>,
    brief: Option<(State, Stay)>,
    /// `None`: there is internet.
    offline: Option<(State, Stay)>,
    /// They do not want to be heard, and it rests for that.
    is_muted: bool,
    /// Since when it has something to do. `None`: it has nothing.
    busy: Option<Instant>,
    /// Whether an open microphone hears by now.
    hears: bool,
}

impl State {
    fn new(mood: Mood, words: &str, since: Instant) -> State {
        State {
            words: words.to_owned(),
            mood,
            since,
        }
    }

    /// How it is, in the words of the menu. Empty: nothing goes on.
    pub fn says(&self, texts: &Texts) -> &str {
        let menu = &texts.menu_box;
        match self.mood {
            Mood::Idle | Mood::Waking => "",
            Mood::Listening => menu.listening,
            Mood::Thinking => menu.thinking,
            Mood::Working => menu.working,
            Mood::Asking => menu.waits_for_you,
            Mood::Paused => menu.paused,
            Mood::Done => texts.orders.ended.done,
            Mood::Offline | Mood::StillOffline | Mood::Error => &self.words,
        }
    }
}

impl Moods {
    pub fn new(now: Instant) -> Moods {
        Moods {
            steady: State::new(Mood::Idle, "", now),
            thinks: None,
            brief: None,
            offline: None,
            is_muted: false,
            busy: None,
            hears: true,
        }
    }

    /// As its light tells it.
    pub fn at(&self, now: Instant) -> State {
        let does = self.does(now);
        let Some((offline, stay)) = self.offline.as_ref().filter(|_| self.waits(does.mood)) else {
            return does;
        };
        match stay.over(now) {
            None => offline.clone(),
            Some(over) => State::new(Mood::StillOffline, &offline.words, over),
        }
    }

    /// Without internet nothing comes of what it does then, or not much.
    fn waits(&self, does: Mood) -> bool {
        matches!(does, Mood::Waking | Mood::Listening | Mood::Thinking) || does == Mood::Idle && !self.is_muted
    }

    /// The same, whether or not there is internet.
    pub fn does(&self, now: Instant) -> State {
        let steady = self.steady();
        let Some((brief, stay)) = &self.brief else {
            return steady;
        };
        match stay.over(now) {
            None => brief.clone(),
            Some(over) => State {
                since: steady.since.max(over),
                ..steady
            },
        }
    }

    /// The same when nothing has just happened. What it thinks about looks as a job does. Who
    /// mutes it sees that at once, and what they said before goes on.
    fn steady(&self) -> State {
        let acts = matches!(self.steady.mood, Mood::Thinking | Mood::Working | Mood::Asking);
        match self.thinks.filter(|_| !acts && !self.is_muted) {
            Some(since) => State::new(Mood::Thinking, Label::Thinking.as_str(), since),
            None => self.steady.clone(),
        }
    }

    /// Whether nothing goes on and nothing just happened. Its light says no more
    /// then than whether it hears them.
    pub fn rests(&self, now: Instant) -> bool {
        match self.does(now).mood {
            Mood::Idle | Mood::Paused => true,
            // Who has muted it is heard only while they hold the keys to talk.
            Mood::Waking | Mood::Listening => !self.is_muted,
            _ => false,
        }
    }

    /// When it changes by itself. `None`: it does not.
    pub fn changes(&self, now: Instant) -> Option<Instant> {
        let ends = [&self.brief, &self.offline].map(|one| one.as_ref().and_then(|(_, stay)| stay.until()));
        earliest(ends.map(|end| end.filter(|end| now < *end)))
    }

    /// Whether the pointer is on the words that came up then.
    pub fn point(&mut self, words: Option<Instant>, now: Instant) {
        for (state, stay) in self.brief.iter_mut().chain(&mut self.offline) {
            stay.point(words == Some(state.since), now);
        }
    }

    /// What went wrong, for as long as its words are there to be read.
    pub fn warns(&self, now: Instant) -> Option<&State> {
        let is_there = |(_, stay): &&(State, Stay)| stay.over(now).is_none();
        let error = self.brief.as_ref().filter(is_there);
        let error = error.filter(|(state, _)| state.mood == Mood::Error);
        error.or(self.offline.as_ref().filter(is_there)).map(|(state, _)| state)
    }

    /// Nobody reads any more what just happened.
    pub fn forget(&mut self) {
        self.brief = None;
        if let Some((offline, stay)) = &mut self.offline {
            *stay = Stay::of(Duration::ZERO, offline.since);
        }
    }

    /// There is no internet, and these words say it for a moment. `None`:
    /// there is.
    pub fn offline(&mut self, words: Option<&str>, now: Instant) {
        self.offline = words.map(|words| (State::new(Mood::Offline, words, now), Stay::to_read(words, now)));
    }

    /// Since when there is no internet, and what it says of that.
    pub fn without_internet(&self) -> Option<&State> {
        self.offline.as_ref().map(|(state, _)| state)
    }

    pub fn mute(&mut self, is_muted: bool) {
        self.is_muted = is_muted;
    }

    /// Whether an open microphone hears by now.
    pub fn hears(&mut self, hears: bool, now: Instant) {
        self.hears = hears;
        if matches!(self.steady.mood, Mood::Waking | Mood::Listening) {
            self.label(Label::Listening, true, now);
        }
    }

    /// The brain rests as "Listening" whether or not anybody hears. That
    /// word shows only while the microphone does.
    pub fn label(&mut self, label: Label, microphone: bool, now: Instant) {
        let mood = match label {
            // After a stop they can say what to do instead.
            Label::Listening | Label::Paused if microphone && self.hears => Mood::Listening,
            Label::Listening | Label::Paused if microphone => Mood::Waking,
            // The brain rests right after an error, and that does not take
            // the error away.
            Label::Listening => Mood::Idle,
            Label::Thinking => Mood::Thinking,
            Label::Working => Mood::Working,
            Label::Asking => Mood::Asking,
            Label::Paused => Mood::Paused,
        };
        let is_brief = self.brief.as_ref().is_some_and(|(_, stay)| stay.over(now).is_none());
        // It rests like that too while the user can speak at any time.
        let rests = matches!(mood, Mood::Idle | Mood::Waking | Mood::Listening);
        let interrupts = !rests && is_brief;
        if interrupts {
            self.brief = None;
        }
        if interrupts || mood != self.steady.mood {
            self.steady = State::new(mood, "", now);
        }
        self.busy = self.busy.or(Some(now)).filter(|_| !rests);
    }

    /// Whether the model thinks about what they said in the conversation. That is seen, and it
    /// is nothing to stop: they go on with what they do.
    pub fn thinks(&mut self, thinks: bool, now: Instant) {
        self.thinks = thinks.then(|| self.thinks.unwrap_or(now));
    }

    /// From when on the user can stop it. `None`: there is nothing to stop.
    pub fn stops(&self) -> Option<Instant> {
        self.busy.map(|since| since + SOON)
    }

    pub fn error(&mut self, words: &str, now: Instant) {
        let error = State::new(Mood::Error, words, now);
        self.brief = Some((error, Stay::to_read(words, now)));
    }

    pub fn done(&mut self, now: Instant) {
        if self.at(now).mood != Mood::Error {
            let done = State::new(Mood::Done, "", now);
            self.brief = Some((done, Stay::of(DONE, now)));
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;

    use super::*;

    fn seen(moods: &Moods, now: Instant) -> (Mood, String) {
        let state = moods.at(now);
        (state.mood, state.says(ENGLISH).to_owned())
    }

    #[test]
    fn it_says_what_the_agent_does() {
        let now = Instant::now();
        for (label, microphone, mood, words) in [
            (Label::Listening, true, Mood::Listening, "Listening"),
            (Label::Listening, false, Mood::Idle, ""),
            (Label::Thinking, false, Mood::Thinking, "Thinking"),
            (Label::Working, true, Mood::Working, "Working"),
            (Label::Asking, false, Mood::Asking, "Waiting for you"),
            (Label::Paused, false, Mood::Paused, "Paused"),
            (Label::Paused, true, Mood::Listening, "Listening"),
        ] {
            let mut moods = Moods::new(now);
            moods.label(label, microphone, now);
            assert_eq!(seen(&moods, now), (mood, words.to_owned()));
            assert_eq!(moods.changes(now), None);
        }
    }

    #[test]
    fn it_rests_when_there_is_nothing_to_see() {
        let now = Instant::now();
        for (label, microphone, is_muted, rests) in [
            (Label::Listening, false, false, true),
            // Live hears them all the time.
            (Label::Listening, true, false, true),
            (Label::Listening, false, true, true),
            // They hold the keys to talk.
            (Label::Listening, true, true, false),
            // They have stopped it, and that can be long ago.
            (Label::Paused, false, true, true),
            (Label::Thinking, false, false, false),
            (Label::Working, true, false, false),
            (Label::Asking, false, true, false),
        ] {
            let mut moods = Moods::new(now);
            moods.mute(is_muted);
            moods.label(label, microphone, now);
            assert_eq!(moods.rests(now), rests, "{label:?}, {microphone}, {is_muted}");
        }
        let mut moods = Moods::new(now);
        moods.done(now);
        assert_eq!([now, now + DONE].map(|then| moods.rests(then)), [false, true]);
    }

    #[test]
    fn it_shows_that_the_model_thinks_and_has_nothing_to_stop() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.label(Label::Listening, true, start);
        moods.thinks(true, at(1000));
        moods.thinks(true, at(2000));
        assert_eq!(seen(&moods, at(2000)), (Mood::Thinking, "Thinking".to_owned()));
        assert_eq!((moods.at(at(2000)).since, moods.stops()), (at(1000), None));
        assert!(!moods.rests(at(2000)), "who hides it sees it now");
        // The app tells what acts first, and then whether it thinks.
        moods.label(Label::Working, true, at(3000));
        assert_eq!(moods.at(at(3000)).mood, Mood::Working);
        moods.thinks(false, at(3000));
        moods.label(Label::Listening, true, at(4000));
        assert_eq!(moods.at(at(4000)).mood, Mood::Listening);
        moods.thinks(true, at(4000));
        moods.label(Label::Listening, false, at(5000));
        for (is_muted, mood) in [(true, Mood::Idle), (false, Mood::Thinking)] {
            moods.mute(is_muted);
            assert_eq!(moods.at(at(5000)).mood, mood, "muted: {is_muted}");
        }
        moods.offline(Some(OFFLINE), at(6000));
        assert_eq!(moods.at(at(6000)).mood, Mood::Offline);
        moods.offline(None, at(7000));
        moods.thinks(false, at(7000));
        assert_eq!((moods.at(at(7000)).mood, moods.rests(at(7000))), (Mood::Idle, true));
    }

    #[test]
    fn what_has_just_happened_is_seen_before_what_the_model_thinks_next() {
        let start = Instant::now();
        let mut moods = Moods::new(start);
        moods.done(start);
        moods.thinks(true, start);
        assert_eq!(
            [start, start + DONE].map(|now| moods.at(now).mood),
            [Mood::Done, Mood::Thinking]
        );
        moods.error("No", start + DONE);
        assert_eq!(moods.at(start + DONE).mood, Mood::Error);
        moods.forget();
        assert_eq!(moods.at(start + DONE).mood, Mood::Thinking);
    }

    /// A headset takes a moment each time that it is called.
    #[test]
    fn it_listens_only_once_it_hears() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.hears(false, start);
        assert_eq!(moods.at(start).mood, Mood::Idle, "nobody wants to speak");
        moods.label(Label::Listening, true, at(1));
        assert_eq!(seen(&moods, at(1)), (Mood::Waking, String::new()));
        assert_eq!(moods.stops(), None);
        moods.hears(true, at(800));
        assert_eq!(seen(&moods, at(800)), (Mood::Listening, "Listening".to_owned()));
        moods.hears(false, at(900));
        assert_eq!(moods.at(at(900)).mood, Mood::Waking, "it is called once more");
        moods.label(Label::Working, true, at(1000));
        for hears in [true, false] {
            moods.hears(hears, at(1100));
            assert_eq!(moods.at(at(1100)).mood, Mood::Working, "what it does goes on");
        }
        moods.label(Label::Paused, true, at(1200));
        assert_eq!(moods.at(at(1200)).mood, Mood::Waking);
    }

    #[test]
    fn an_error_shows_for_as_long_as_it_takes_to_read_it() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.label(Label::Working, false, start);
        moods.error("Took too long, so I stopped", at(100));
        // The brain rests right after it, and that does not take it away.
        moods.label(Label::Listening, false, at(101));
        // 3 seconds, and 27 letters.
        assert_eq!(
            seen(&moods, at(4719)),
            (Mood::Error, "Took too long, so I stopped".to_owned())
        );
        assert_eq!(moods.changes(at(200)), Some(at(4720)));
        assert_eq!(seen(&moods, at(4720)), (Mood::Idle, String::new()));
        assert_eq!(moods.at(at(9000)).since, at(4720), "it breathes from then on");
        assert_eq!(moods.changes(at(4720)), None);
    }

    #[test]
    fn an_error_waits_while_the_pointer_is_on_its_words() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.error("No", at(100));
        moods.point(Some(at(100)), at(1000));
        assert_eq!(
            (moods.at(at(60_000)).mood, moods.changes(at(1000))),
            (Mood::Error, None)
        );
        moods.point(None, at(60_000));
        assert_eq!(moods.changes(at(60_000)), Some(at(63_000)));
        moods.point(Some(at(5)), at(60_001));
        assert_eq!(moods.changes(at(60_001)), Some(at(63_000)), "that is about others");
        moods.point(Some(at(100)), at(60_002));
        moods.label(Label::Working, false, at(61_000));
        assert_eq!(moods.at(at(61_000)).mood, Mood::Working, "work does not wait for it");
        moods.error("No", at(62_000));
        moods.forget();
        assert_eq!(moods.at(at(62_000)).mood, Mood::Working);
    }

    const OFFLINE: &str = "No internet";

    #[test]
    fn without_internet_that_shows_unless_it_has_more_to_tell() {
        let now = Instant::now();
        for (label, microphone, is_muted, mood) in [
            (Label::Listening, false, false, Mood::Offline),
            (Label::Listening, true, false, Mood::Offline),
            (Label::Listening, true, true, Mood::Offline),
            (Label::Thinking, false, true, Mood::Offline),
            (Label::Listening, false, true, Mood::Idle),
            (Label::Paused, false, false, Mood::Paused),
            (Label::Working, false, false, Mood::Working),
            (Label::Asking, false, false, Mood::Asking),
        ] {
            let mut moods = Moods::new(now);
            moods.mute(is_muted);
            moods.offline(Some(OFFLINE), now);
            moods.label(label, microphone, now);
            assert_eq!(moods.at(now).mood, mood, "{label:?}, {microphone}, {is_muted}");
            moods.offline(None, now);
            assert_eq!(moods.at(now), moods.does(now), "it is back at once");
        }
        let mut moods = Moods::new(now);
        moods.label(Label::Listening, true, now);
        moods.hears(false, now);
        moods.offline(Some(OFFLINE), now);
        assert_eq!(
            (moods.at(now).mood, moods.does(now).mood),
            (Mood::Offline, Mood::Waking)
        );
        moods.done(now);
        assert_eq!(moods.at(now).mood, Mood::Done);
        moods.error("No", now);
        assert_eq!(moods.at(now).mood, Mood::Error);
    }

    #[test]
    fn it_says_once_that_there_is_no_internet_and_then_only_shows_it() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        let warns = |moods: &Moods, ms: u64| moods.warns(at(ms)).map(|state| state.words.clone());
        assert_eq!((warns(&moods, 0), moods.without_internet()), (None, None));
        moods.offline(Some(OFFLINE), start);
        // 3 seconds, and 11 letters.
        assert_eq!(seen(&moods, at(3659)), (Mood::Offline, OFFLINE.to_owned()));
        assert_eq!((warns(&moods, 3659), warns(&moods, 3660)), (Some(OFFLINE.into()), None));
        assert_eq!(moods.changes(at(100)), Some(at(3660)));
        assert_eq!(seen(&moods, at(3660)), (Mood::StillOffline, OFFLINE.to_owned()));
        assert_eq!(moods.changes(at(3660)), None, "nothing is painted while it stays so");
        assert_eq!(moods.without_internet().unwrap().since, start);
    }

    #[test]
    fn its_words_about_the_internet_come_after_an_error_and_wait_for_the_pointer() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.offline(Some(OFFLINE), start);
        moods.error("No", at(100));
        let warns = |moods: &Moods, ms: u64| moods.warns(at(ms)).map(|state| state.words.clone());
        assert_eq!(warns(&moods, 100).as_deref(), Some("No"));
        assert_eq!(moods.changes(at(100)), Some(at(3220)), "whichever is over first");
        assert_eq!(warns(&moods, 3220).as_deref(), Some(OFFLINE));
        moods.point(Some(start), at(3300));
        assert_eq!(warns(&moods, 60_000).as_deref(), Some(OFFLINE));
        moods.point(None, at(60_000));
        assert_eq!(moods.changes(at(60_000)), Some(at(63_000)));
        moods.forget();
        assert_eq!((warns(&moods, 60_000), moods.changes(at(60_000))), (None, None));
        assert_eq!(moods.at(at(60_000)).mood, Mood::StillOffline, "they have only read it");
    }

    #[test]
    fn work_and_a_pause_do_not_wait_for_what_was() {
        let now = Instant::now();
        for (label, mood) in [
            (Label::Thinking, Mood::Thinking),
            (Label::Working, Mood::Working),
            (Label::Asking, Mood::Asking),
            (Label::Paused, Mood::Paused),
        ] {
            let mut moods = Moods::new(now);
            moods.error("No", now);
            moods.label(label, false, now);
            assert_eq!(moods.at(now).mood, mood);
        }
        let mut moods = Moods::new(now);
        moods.error("No", now);
        moods.label(Label::Listening, true, now);
        assert_eq!(moods.at(now).mood, Mood::Error, "it only rests");
        moods.forget();
        assert_eq!(moods.at(now).mood, Mood::Listening);
    }

    #[test]
    fn only_what_takes_a_while_can_be_stopped() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut moods = Moods::new(start);
        moods.label(Label::Listening, true, start);
        assert_eq!(moods.stops(), None, "it only hears");
        for (label, ms) in [(Label::Thinking, 100), (Label::Working, 300), (Label::Paused, 700)] {
            moods.label(label, false, at(ms));
            assert_eq!(moods.stops(), Some(at(900)), "since it began");
        }
        moods.label(Label::Listening, false, at(1000));
        assert_eq!(moods.stops(), None);
    }

    #[test]
    fn done_is_not_said_over_an_error() {
        let start = Instant::now();
        let late = start + Duration::from_secs(5);
        let mut moods = Moods::new(start);
        moods.error("No", start);
        moods.done(start);
        assert_eq!(moods.at(start).mood, Mood::Error);
        moods.done(late);
        assert_eq!(seen(&moods, late), (Mood::Done, "Done".to_owned()));
    }

    #[test]
    fn the_same_again_is_nothing_new() {
        let start = Instant::now();
        let late = start + Duration::from_secs(5);
        let mut moods = Moods::new(start);
        moods.label(Label::Working, false, start);
        moods.label(Label::Working, false, late);
        assert_eq!(moods.at(late).since, start);
    }
}
