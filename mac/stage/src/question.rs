//! A question that waits for a while, and then nobody answering means no. One that has
//! no end waits until they answer.

use std::time::{Duration, Instant};

use crate::wait::Wait;

/// No yes counts before that: a click or a key already on its way cannot
/// answer a question that just came up.
const SETTLES: Duration = Duration::from_millis(500);

/// What the agent asks, and what the two buttons say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asks {
    /// Whether it may, with the signs that a question has in its language: "Press Send?".
    pub about: String,
    pub no: &'static str,
    pub yes: &'static str,
    /// Only they can do it, such as to tick a box that asks whether they are a person. That asks
    /// them nothing: the buttons are to leave it, and to say that it is done.
    pub is_theirs: bool,
}

/// Whoever says no more than that asks in English.
impl From<&str> for Asks {
    fn from(about: &str) -> Asks {
        Asks {
            about: about.to_owned(),
            no: "No",
            yes: "Yes",
            is_theirs: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Question {
    pub asks: Asks,
    /// It stands still while the pointer is over it, and while somebody talks:
    /// they may be answering.
    pub wait: Wait,
    /// From when on it stands there to be read.
    stands: Instant,
    is_pointed: bool,
    they_talk: bool,
}

impl Question {
    pub fn new(asks: impl Into<Asks>, lasts: impl Into<Option<Duration>>, now: Instant) -> Question {
        Question {
            asks: asks.into(),
            wait: Wait::new(lasts, now),
            stands: now,
            is_pointed: false,
            they_talk: false,
        }
    }

    /// On something that takes so long to come. It waits without an end.
    pub fn on_its_way(asks: Asks, comes: Duration, now: Instant) -> Question {
        Question {
            stands: now + comes,
            ..Question::new(asks, None, now)
        }
    }

    pub fn point(&mut self, is_on: bool, now: Instant) {
        self.is_pointed = is_on;
        self.hold(now);
    }

    pub fn talk(&mut self, talks: bool, now: Instant) {
        self.they_talk = talks;
        self.hold(now);
    }

    fn hold(&mut self, now: Instant) {
        self.wait.hold(self.is_pointed || self.they_talk, now);
    }

    pub fn takes_yes(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.stands) >= SETTLES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yes_takes_half_a_second() {
        let start = Instant::now();
        let question = Question::new("Press Send", Duration::from_secs(10), start);
        assert!(!question.takes_yes(start + Duration::from_millis(499)));
        assert!(question.takes_yes(start + Duration::from_millis(500)));
    }

    #[test]
    fn what_takes_a_while_to_come_takes_a_yes_later() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let question = Question::on_its_way("Pay".into(), Duration::from_millis(260), start);
        assert!(!question.takes_yes(at(759)) && question.takes_yes(at(760)));
        assert_eq!(question.wait.left(at(1 << 40)), None, "it has no end");
    }

    #[test]
    fn it_stands_still_until_nobody_is_at_it() {
        let start = Instant::now();
        let mut question = Question::new("Press Send", Duration::from_secs(10), start);
        question.point(true, start);
        question.talk(true, start);
        question.talk(false, start);
        assert!(question.wait.is_held(), "the pointer is on it still");
        question.talk(true, start);
        question.point(false, start);
        assert!(question.wait.is_held());
        question.talk(false, start);
        assert!(!question.wait.is_held());
    }
}
