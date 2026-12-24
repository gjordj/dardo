//! What the agent does by itself after a while, unless the user says no.

use crate::keys::Cap;
use crate::wait::Wait;

/// How the user says no to that, in their language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stops {
    /// "Say", “cancel”, "to cancel". The one in the middle is a button too.
    pub how: [&'static str; 3],
    /// It is what this key is called: one sees the key, and hears that.
    pub key: Option<Cap>,
    /// What they read when they have: "Canceled".
    pub done: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Notice {
    /// "Send “I’ll be late” to Ana".
    pub about: String,
    pub stops: Stops,
    /// It stands still while somebody talks.
    pub wait: Wait,
}
