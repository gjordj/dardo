//! A while that runs out, and stands still for as long as somebody holds it. It can
//! also have no end.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Wait {
    pub since: Instant,
    /// `None`: it has no end.
    pub lasts: Option<Duration>,
    /// How long it was held before.
    held: Duration,
    /// Since when it is held.
    holds: Option<Instant>,
}

/// Whoever has just talked has so long to see that it goes on.
const AFTER_TALK: Duration = Duration::from_secs(1);
/// Whoever begins to talk is heard so much later, at the most.
const HEARD_WITHIN: Duration = Duration::from_millis(300);

impl Wait {
    pub fn new(lasts: impl Into<Option<Duration>>, now: Instant) -> Wait {
        Wait {
            since: now,
            // There is always time to read what it is about.
            lasts: lasts.into().map(|lasts| lasts.max(Duration::from_secs(1))),
            held: Duration::ZERO,
            holds: None,
        }
    }

    pub fn hold(&mut self, is_held: bool, now: Instant) {
        match self.holds {
            None if is_held => self.holds = Some(now),
            Some(since) if !is_held => {
                self.held += now.saturating_duration_since(since);
                self.holds = None;
                let at_least = self.ran(now) + AFTER_TALK;
                self.lasts = self.lasts.map(|lasts| lasts.max(at_least));
            }
            _ => {}
        }
    }

    fn ran(&self, now: Instant) -> Duration {
        let ran = self.holds.unwrap_or(now).saturating_duration_since(self.since);
        ran.saturating_sub(self.held)
    }

    pub fn left(&self, now: Instant) -> Option<Duration> {
        Some(self.lasts?.saturating_sub(self.ran(now)))
    }

    /// Until everybody is heard who began to talk before it ran out.
    pub fn left_to_talk(&self, now: Instant) -> Option<Duration> {
        Some((self.lasts? + HEARD_WITHIN).saturating_sub(self.ran(now)))
    }

    pub fn is_held(&self) -> bool {
        self.holds.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_runs_out_but_not_while_somebody_holds_it() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut wait = Wait::new(Duration::from_secs(3), start);
        let left = |wait: &Wait, ms: u64| wait.left(at(ms)).unwrap().as_millis();
        assert_eq!((left(&wait, 0), left(&wait, 1000)), (3000, 2000));
        wait.hold(true, at(1000));
        wait.hold(true, at(1500));
        assert_eq!(left(&wait, 60_000), 2000, "as long as they like");
        assert!(wait.is_held());
        wait.hold(false, at(60_000));
        wait.hold(false, at(60_100));
        assert_eq!(left(&wait, 60_500), 1500);
        wait.hold(true, at(61_000));
        assert_eq!(left(&wait, 90_000), 1000, "again");
        wait.hold(false, at(90_000));
        assert_eq!(left(&wait, 95_000), 0);
    }

    #[test]
    fn who_has_just_talked_has_a_moment_left() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut wait = Wait::new(Duration::from_secs(3), start);
        let left = |wait: &Wait, ms: u64| wait.left(at(ms)).unwrap().as_millis();
        wait.hold(true, at(2_900));
        assert_eq!(left(&wait, 10_000), 100);
        wait.hold(false, at(10_000));
        assert_eq!(left(&wait, 10_000), 1000);
        assert_eq!(left(&wait, 10_600), 400);
        // Also when they began after its end.
        wait.hold(true, at(11_200));
        wait.hold(false, at(12_000));
        assert_eq!(left(&wait, 12_000), 1000);
    }

    #[test]
    fn one_without_an_end_never_runs_out() {
        let start = Instant::now();
        let hour = |n: u64| start + Duration::from_secs(n * 3600);
        let mut wait = Wait::new(None::<Duration>, start);
        assert_eq!((wait.left(hour(1)), wait.left_to_talk(hour(1))), (None, None));
        wait.hold(true, hour(2));
        wait.hold(false, hour(3));
        assert_eq!(wait.left(hour(4)), None, "also after somebody has talked");
    }

    #[test]
    fn there_is_always_time_to_read_it() {
        let wait = Wait::new(Duration::ZERO, Instant::now());
        assert_eq!(wait.lasts, Some(Duration::from_secs(1)));
    }
}
