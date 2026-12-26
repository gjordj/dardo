//! What is on the card of a list: a line for each part of something, and how
//! far each of them is.

use std::time::{Duration, Instant};

use dardo_language::spoken::Texts;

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
    /// Nobody does it.
    Skipped,
    /// Nobody could do it.
    Failed,
    /// They have put it on their own list just now.
    New,
    /// The user can try it, before the others or after them.
    ToTry,
}

/// How a line looks that is so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Looks {
    pub sign: Sign,
    /// Of a sign that is no dart.
    pub sign_tone: Tone,
    pub tone: Tone,
    pub bold: Bold,
    /// A line goes through its words.
    pub is_crossed_off: bool,
}

/// Before the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Check,
    Dart,
    Ring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Pale,
    /// Of what they asked for just now.
    New,
}

/// What of its words is stressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bold {
    Nothing,
    All,
    /// What the user can say of it.
    Said,
}

impl Part {
    /// Nobody has to do it any more.
    pub fn is_over(self) -> bool {
        matches!(self, Part::Done | Part::Skipped | Part::Failed)
    }

    /// All of them, a line for each: whatever is new looks as it says here.
    pub fn looks(self) -> Looks {
        use Bold::{All, Nothing, Said};
        use Sign::{Check, Dart, Ring};
        use Tone::{New, Pale, Plain};
        let (sign, sign_tone, tone, bold, is_crossed_off) = match self {
            Part::Done => (Check, Pale, Pale, Nothing, true),
            Part::Now | Part::Loads => (Dart, Plain, Plain, All, false),
            Part::ToCome => (Ring, Pale, Plain, Nothing, false),
            Part::Added | Part::New => (Ring, New, New, Nothing, false),
            Part::Skipped | Part::Failed => (Ring, Pale, Pale, Nothing, false),
            Part::ToTry => (Ring, Pale, Plain, Said, false),
        };
        Looks {
            sign,
            sign_tone,
            tone,
            bold,
            is_crossed_off,
        }
    }

    /// The same for who cannot see it, after its words. `None`: there is nothing to
    /// say of it.
    pub fn heard(self, says: &Texts) -> Option<&'static str> {
        match self {
            Part::Done => Some(says.is_done),
            Part::Now | Part::Loads => Some(says.goes_on),
            Part::Added => Some(says.waits),
            Part::Skipped => Some(says.is_skipped),
            Part::Failed => Some(says.did_not_work),
            Part::New => Some(says.is_new),
            Part::ToCome | Part::ToTry => None,
        }
    }
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Step<'a> {
    /// In the whole list, from 0. Not all of that is seen.
    pub place: usize,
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
    /// What the user has to do, as they told it: on a card in a corner that says so.
    Theirs,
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
    /// So many are on it besides those.
    pub more: usize,
    /// When its lines are others by themselves.
    pub changes: Option<Instant>,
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

/// Which lines of a list one sees, in their order, and how many there are besides.
/// `most`: so many fit well. `far`: how far each is from what matters now. The
/// nearest ones are seen, and of those that are as near the first ones.
pub(crate) fn fold(all: usize, most: usize, far: impl Fn(usize) -> usize) -> (Vec<usize>, usize) {
    let mut places: Vec<usize> = (0..all).collect();
    // That there is one more would take a line as that one does.
    if all <= most + 1 {
        return (places, 0);
    }
    places.sort_by_key(|place| far(*place));
    places.truncate(most);
    places.sort_unstable();
    (places, all - most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_shows_what_matters_now_and_how_many_there_are_besides() {
        let first = |all| fold(all, 6, |_| 0);
        assert_eq!(first(0), (vec![], 0));
        assert_eq!(first(6), ((0..6).collect(), 0));
        assert_eq!(first(7), ((0..7).collect(), 0), "\"1 more\" would be as long");
        assert_eq!(first(8), ((0..6).collect(), 2));
        // Of 17 steps it is at that one.
        for (at, seen) in [(0, 0..6), (2, 0..6), (6, 3..9), (16, 11..17), (17, 11..17)] {
            assert_eq!(
                fold(17, 6, |place: usize| place.abs_diff(at)),
                (seen.collect(), 11),
                "at {at}"
            );
        }
        // The last one is new.
        assert_eq!(
            fold(12, 6, |place| usize::from(place != 11)),
            (vec![0, 1, 2, 3, 4, 11], 6)
        );
    }
}
