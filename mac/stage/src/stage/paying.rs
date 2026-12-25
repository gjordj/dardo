//! Money is about to go out.

use std::time::{Duration, Instant};

use dardo_protocol::Payment;

use super::Stage;
use crate::notice::Stops;
use crate::payment::PayWords;
use crate::question::Asks;

impl Stage {
    /// It waits for a yes to a payment, without an end.
    pub fn ask_to_pay(&mut self, _payment: Payment, about: String, words: PayWords, now: Instant) {
        let PayWords { no, yes, .. } = words;
        self.ask(Asks { about, no, yes }, None::<Duration>, now);
    }

    /// It pays in a moment unless they stop it.
    pub fn pays_soon(
        &mut self,
        _payment: Payment,
        about: String,
        _words: PayWords,
        stops: Stops,
        lasts: Duration,
        now: Instant,
    ) {
        self.notice(&about, stops, lasts, now);
    }

    /// They said something that is no yes to money: the words to say nod.
    pub fn nods(&mut self, _now: Instant) {}

    /// Their yes came, or the time is over: Dardo presses the shop's button.
    pub fn pays(&mut self, now: Instant) {
        self.answered(true, now);
    }

    /// The page says that it has the order.
    pub fn paid(&mut self, now: Instant) {
        self.done(now);
    }

    /// It came to nothing: they said no (`why` is `None`), or the shop did.
    pub fn not_paid(&mut self, why: Option<&str>, now: Instant) {
        self.answered(false, now);
        if let Some(why) = why {
            self.error(why, now);
        }
    }
}
