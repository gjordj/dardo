//! A line about something that one can say: the words at the left, and what comes of
//! them at the right, in a paler ink. While the pointer is there, something else can
//! stand at the right.

use super::{Control, Do, Kind, Row, bare};
use crate::own::Own;

#[derive(Clone, PartialEq, Default)]
pub struct Phrase {
    /// Before the words, and what one hears of it.
    pub sign: Option<(Brought, String)>,
    /// Empty: what it does stands in their place.
    pub says: String,
    pub does: String,
    pub near: Near,
}

/// What a version of Dardo brought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brought {
    New,
    Better,
}

/// What stands at the right while the pointer is there.
#[derive(Clone, PartialEq, Default)]
pub enum Near {
    /// The same as before.
    #[default]
    Same,
    Words(String),
    /// Its title, and what it does.
    Button(String, Do<()>),
}

pub fn phrase(says: impl Into<String>, does: impl Into<String>) -> Phrase {
    Phrase {
        says: says.into(),
        does: does.into(),
        ..Phrase::default()
    }
}

impl Phrase {
    pub fn signed(self, sign: Brought, heard: impl Into<String>) -> Phrase {
        let sign = Some((sign, heard.into()));
        Phrase { sign, ..self }
    }

    /// They read there what it needs.
    pub fn needing(self, first: impl Into<String>) -> Phrase {
        let near = Near::Words(first.into());
        Phrase { near, ..self }
    }

    /// There is a button that does it.
    pub fn tried(self, title: impl Into<String>, press: impl Fn(&mut Own) + 'static) -> Phrase {
        let near = Near::Button(title.into(), Do::new(move |(), own| press(own)));
        Phrase { near, ..self }
    }

    /// There is nothing to press.
    pub fn is_only_read(&self) -> bool {
        !matches!(self.near, Near::Button(..))
    }

    /// All of it, for who has no pointer to rest there.
    pub fn heard(&self) -> String {
        let sign = self.sign.as_ref().map_or("", |(_, heard)| heard);
        let near = match &self.near {
            Near::Same => "",
            Near::Words(words) | Near::Button(words, _) => words,
        };
        let parts = [sign, &self.says, &self.does, near];
        let parts = parts.into_iter().filter(|part| !part.is_empty());
        parts.collect::<Vec<_>>().join(", ")
    }
}

impl From<Phrase> for Row {
    fn from(phrase: Phrase) -> Row {
        bare(Control {
            name: phrase.heard(),
            kind: Kind::Phrase(phrase),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_hears_all_that_one_can_see() {
        let line = || phrase("“Open Notes”", "Goes to it if it is open");
        assert_eq!(line().heard(), "“Open Notes”, Goes to it if it is open");
        let tried = line().signed(Brought::New, "New").tried("Try it", |_| {});
        assert!(line().is_only_read() && !tried.is_only_read());
        assert_eq!(phrase("“Undo”", "").needing("In a text").heard(), "“Undo”, In a text");
        assert_eq!(phrase("", "It listens").heard(), "It listens");
        let Row { words, controls, .. } = tried.into();
        assert!(words.is_empty());
        assert_eq!(controls[0].name, "New, “Open Notes”, Goes to it if it is open, Try it");
    }
}
