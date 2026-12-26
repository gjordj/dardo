//! What the agent does by itself after a while, unless the user says no.

use std::borrow::Cow;

use crate::keys::Cap;
use crate::wait::Wait;

/// How the user says no to that, in their language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stops {
    /// What stands before the word or the key that does it, and after it: "Say ", " to cancel".
    pub how: [&'static str; 2],
    /// “cancel”, or what the key is called. It is a button too.
    pub by: Cow<'static, str>,
    /// One sees this key, and hears what it is called.
    pub key: Option<Cap>,
    /// What they read when they have: "Stopped".
    pub done: &'static str,
}

impl Stops {
    /// "Say “cancel” to cancel".
    pub(crate) fn in_words(&self) -> String {
        let [before, after] = self.how;
        format!("{before}{}{after}", self.by)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Notice {
    /// "Send “I’ll be late” to Ana".
    pub about: String,
    pub stops: Stops,
    /// It stands still while somebody talks.
    pub wait: Wait,
}
