//! What is told in two lengths: a line beside the companion, and all of it for who
//! wants to read it.

use crate::sentence::{Sentence, filled};

#[derive(Debug, Clone, Copy)]
pub struct Told {
    /// There is no room for a long one.
    pub short: &'static str,
    pub full: &'static str,
}

/// The same of what did not work, which has a reason.
#[derive(Debug, Clone, Copy)]
pub struct Failed {
    pub short: &'static str,
    pub(crate) full: Sentence,
}

impl Failed {
    /// `why`: without a full stop.
    pub fn full(&self, why: &str) -> String {
        filled(self.full.whole(), &[why])
    }
}

/// What stands before a part of a line that is drawn, such as keys, and after it.
pub type Around = [&'static str; 2];
