//! What is on the card of a list: a line for each part of something, and how
//! far each of them is.

use std::time::{Duration, Instant};

use crate::keys::Keys;
use crate::life::Life;
use crate::touch::Touch;

/// How long it stays once all of it is done.
pub(crate) const DONE: Duration = Duration::from_secs(4);

/// How far one of them is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Done,
    /// It is the turn of this one.
    Now,
    /// The same, and its words say how far it is. Nobody has to hear of each
    /// step of that.
    Loads,
    ToCome,
    /// The same, and they asked for it while the agent was at something else.
    Added,
    /// The user can try it, before the others or after them.
    ToTry,
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Step<'a> {
    pub says: &'a str,
    pub part: Part,
    /// How far it was before, and until when.
    pub was: Option<(Part, Instant)>,
}

/// What is on it, which says where it is and how it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind<'a> {
    /// One thing after the other, on a card in a corner.
    Steps,
    /// Only what they added to something shorter than a list. That is no card: it
    /// is as narrow as its words.
    Short,
    /// On a card in the middle of the screen.
    News {
        title: &'a str,
        /// `None`: somebody hears the user.
        talk: Option<&'a Talk>,
    },
}

/// How the user can talk to it while nobody hears them: what is before the keys,
/// what they are called, and what is after that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Talk {
    pub text: [String; 3],
    pub keys: Keys,
}

/// As it is now.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct List<'a> {
    /// When it began, which tells it from the list after it.
    pub since: Instant,
    pub kind: Kind<'a>,
    /// In their order.
    pub steps: Vec<Step<'a>>,
    /// The agent acts now, and does not wait for the user.
    pub is_going_on: bool,
    pub life: Life,
    /// What the user does with the button that closes it.
    pub closes: Touch,
}

impl List<'_> {
    pub fn says(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().map(|step| step.says)
    }

    pub fn is_short(&self) -> bool {
        self.kind == Kind::Short
    }
}
