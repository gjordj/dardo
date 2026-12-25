//! What a line does that cannot be taken back.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// It also publishes, submits a form or runs what is written in a terminal.
    Sends,
    Deletes,
    Pays,
    /// It types a password, or sends one.
    SignsIn,
    /// A list or a plan.
    Leaves,
    /// An app, a window or a tab, and what was not saved there is lost.
    Closes,
    /// It changes something in Dardo itself: a setting, or what it keeps.
    Itself,
}

pub type Effects = BTreeSet<Effect>;

impl Effect {
    /// What something may do of which nobody knows more.
    pub fn all() -> Effects {
        use Effect::{Closes, Deletes, Itself, Leaves, Pays, Sends, SignsIn};
        [Sends, Deletes, Pays, SignsIn, Leaves, Closes, Itself].into()
    }
}
