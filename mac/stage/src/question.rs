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
    /// What it wants to do: "Press Send".
    pub about: String,
    pub no: &'static str,
    pub yes: &'static str,
}

/// Whoever says no more than that asks in English.
impl From<&str> for Asks {
    fn from(about: &str) -> Asks {
        Asks {
            about: about.to_owned(),
            no: "No",
            yes: "Yes",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Question {
    pub asks: Asks,
    /// It stands still while the pointer is over it, and while somebody talks:
    /// they may be answering.
    pub wait: Wait,
    is_pointed: bool,
    they_talk: bool,
}

impl Question {
    pub fn new(asks: impl Into<Asks>, lasts: impl Into<Option<Duration>>, now: Instant) -> Question {
        Question {
            asks: asks.into(),
            wait: Wait::new(lasts, now),
            is_pointed: false,
            they_talk: false,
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
        now.saturating_duration_since(self.wait.since) >= SETTLES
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
