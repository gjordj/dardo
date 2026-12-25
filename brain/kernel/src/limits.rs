//! How much is used of the plan that the model runs on. Whoever hears it says it
//! here, and a session tells it to an app whose user wants to see it.

use std::sync::Arc;

use dardo_protocol::brain::Limits;
use tokio::sync::watch::{Receiver, Sender};

/// One for all who think in a brain, on whatever thread they are. It keeps nothing
/// that nobody follows.
#[derive(Debug, Clone)]
pub struct LimitsNow(Arc<Sender<Option<Limits>>>);

impl LimitsNow {
    /// What is known now, and then each time that somebody says it. `None`: nobody has
    /// said anything.
    pub fn follow(&self) -> Receiver<Option<Limits>> {
        self.0.subscribe()
    }

    /// Whether anybody wants to know it.
    pub fn is_followed(&self) -> bool {
        self.0.receiver_count() > 0
    }

    pub fn say(&self, limits: Limits) {
        // It fails, and forgets it, when nobody follows.
        let _ = self.0.send(Some(limits));
    }

    /// Until somebody says them again.
    pub fn forget(&self) {
        self.0.send_replace(None);
    }

    /// Whoever followed them does so no more. Others may.
    pub fn let_go(&self) {
        if !self.is_followed() {
            self.forget();
        }
    }
}

impl Default for LimitsNow {
    fn default() -> LimitsNow {
        LimitsNow(Arc::new(Sender::new(None)))
    }
}

#[cfg(test)]
mod tests {
    use dardo_protocol::brain::Limit;

    use super::*;

    #[test]
    fn it_keeps_only_what_somebody_follows() {
        let week = |percent| Limits {
            at: 1_790_000_000.0,
            all: vec![Limit {
                hours: 168,
                percent,
                until: 1_790_300_000.0,
            }],
        };
        let limits = LimitsNow::default();
        limits.say(week(5));
        assert_eq!(*limits.follow().borrow(), None, "nobody wanted to know it");
        let mut heard = limits.follow();
        limits.clone().say(week(94));
        assert!(heard.has_changed().unwrap());
        assert_eq!(*heard.borrow_and_update(), Some(week(94)));
        assert_eq!(
            *limits.follow().borrow(),
            Some(week(94)),
            "whoever comes later has it too"
        );
        limits.let_go();
        assert_eq!(*heard.borrow(), Some(week(94)), "somebody else follows it");
        limits.forget();
        assert_eq!(*heard.borrow_and_update(), None);
        limits.say(week(95));
        drop(heard);
        limits.let_go();
        assert_eq!(*limits.follow().borrow(), None);
    }
}
