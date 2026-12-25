//! Notice a model whose lines do not get through, reply after reply: the page moves
//! under each click, or its button stays grey. Each time it can be another line, so
//! [`Circles`](crate::Circles) sees none.

use dardo_protocol::NotDone;
use dardo_text::tongue::Tongue;

use crate::refusal::NO_FIELD;

/// After so many replies in a row the model hears of it, and so many are the last. Of
/// 1,392 jobs that went well eight had three of them, and none had six.
const TOLD: u32 = 3;
const LAST: u32 = 6;
/// So many of which a part got through count as one: something goes on there.
const IN_PART: u32 = 4;

/// For the model, when it is [`Blocked::Often`].
pub const ANOTHER_WAY: &str = "Three replies in a row had a command that did not get through, so you are going round in \
                               circles. Do not try that again: take another way, such as the keys, a menu or another \
                               page. If there is none, stop and tell the user in one sentence how far you got and what \
                               is in the way.";

/// What keeps a line from getting through, or all of the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Obstacle {
    /// What it goes for is somewhere else by then, or gone.
    Moves,
    IsGrey,
    /// Nothing there has that name.
    IsMissing,
    TakesNoText,
    /// What is written does not go out.
    StaysThere,
    /// The model waits for something, and it is not there after a long time.
    NeverComes,
    Other,
}

/// What a reply did on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// All of it got through.
    Through,
    /// A part of it did, and this was in the way of the rest.
    InPart(Obstacle),
    /// Nothing did, because of this.
    Not(Obstacle),
}

/// What follows from a reply, after the ones before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocked {
    No,
    /// The model has to hear [`ANOTHER_WAY`].
    Often,
    /// Nobody goes on, because of this.
    Always(Obstacle),
}

#[derive(Debug, Default)]
pub struct Obstacles {
    /// The replies that did not get through. Each of them makes [`IN_PART`] here.
    in_a_row: u32,
}

impl Obstacle {
    /// `why`: a line did not run, as the model hears it.
    pub fn of(why: &str) -> Obstacle {
        match NotDone::of(why) {
            Some(NotDone::StaleTarget | NotDone::TargetChanged | NotDone::TargetNotFront) => Obstacle::Moves,
            Some(NotDone::ElementDisabled) => Obstacle::IsGrey,
            Some(NotDone::NoCommand | NotDone::NoSuchText | NotDone::NoTab | NotDone::OpenNotFound) => {
                Obstacle::IsMissing
            }
            Some(NotDone::NoEcho | NotDone::NotSeen) => Obstacle::TakesNoText,
            Some(NotDone::StillThere) => Obstacle::StaysThere,
            None if why == NO_FIELD => Obstacle::TakesNoText,
            _ => Obstacle::Other,
        }
    }

    /// For the user, when nobody goes on.
    pub fn told(self, tongue: Tongue) -> &'static str {
        tongue.pick(match self {
            Obstacle::Moves => [
                "What I want to press keeps moving or is gone, so I stopped.",
                "Lo que quiero pulsar no deja de moverse o ya no está, así que lo dejo.",
            ],
            Obstacle::IsGrey => [
                "What I have to press stays grey, so I stopped.",
                "Lo que tengo que pulsar sigue en gris, así que lo dejo.",
            ],
            Obstacle::IsMissing => [
                "I do not find what I need there, so I stopped.",
                "No encuentro ahí lo que necesito, así que lo dejo.",
            ],
            Obstacle::TakesNoText => [
                "The text that I write does not get into its field, so I stopped.",
                "El texto que escribo no entra en su casilla, así que lo dejo.",
            ],
            Obstacle::StaysThere => [
                "The text does not go out of its field, so I stopped.",
                "El texto no sale de su casilla, así que lo dejo.",
            ],
            Obstacle::NeverComes => [
                "What I was waiting for did not come, so I stopped.",
                "Lo que esperaba no ha llegado, así que lo dejo.",
            ],
            Obstacle::Other => [
                "Nothing that I tried there worked, so I stopped.",
                "Nada de lo que he probado ahí ha funcionado, así que lo dejo.",
            ],
        })
    }
}

impl Obstacles {
    /// A reply ended. `None`: it only looked, waited or talked.
    pub fn turn(&mut self, came: Option<Came>) -> Blocked {
        let (by, counts) = match came {
            None => return Blocked::No,
            Some(Came::Through) => {
                self.in_a_row = 0;
                return Blocked::No;
            }
            Some(Came::InPart(by)) => (by, 1),
            Some(Came::Not(by)) => (by, IN_PART),
        };
        let before = self.in_a_row / IN_PART;
        self.in_a_row += counts;
        match self.in_a_row / IN_PART {
            LAST.. => Blocked::Always(by),
            TOLD if before < TOLD => Blocked::Often,
            _ => Blocked::No,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `x`: nothing of it got through. `+`: a part of it did. `v`: all of it. `.`: it only
    /// looked.
    fn blocked(replies: &str) -> Vec<Blocked> {
        let mut obstacles = Obstacles::default();
        let came = |reply| match reply {
            'x' => Some(Came::Not(Obstacle::IsGrey)),
            '+' => Some(Came::InPart(Obstacle::IsGrey)),
            'v' => Some(Came::Through),
            _ => None,
        };
        replies.chars().map(|reply| obstacles.turn(came(reply))).collect()
    }

    #[test]
    fn the_model_hears_of_three_in_a_row_and_six_are_the_last() {
        use Blocked::{Always, No, Often};
        assert_eq!(blocked("xxxxxx"), [No, No, Often, No, No, Always(Obstacle::IsGrey)]);
        assert_eq!(
            blocked("xxvxxx"),
            [No, No, No, No, No, Often],
            "one that worked is between"
        );
        assert_eq!(blocked("xx..x"), [No, No, No, No, Often], "to look is no way out");
        assert_eq!(
            blocked(&"xxxxxv".repeat(9)).iter().filter(|it| **it == Often).count(),
            9
        );
        assert!(!blocked(&"xxxxxv".repeat(9)).contains(&Always(Obstacle::IsGrey)));
    }

    /// It sends two messages in each reply, and only the first goes out. That is work which
    /// goes on, and one that always gets something harmless through still has an end.
    #[test]
    fn a_reply_of_which_a_part_got_through_counts_less() {
        let ends = |replies: &str| {
            let blocked = blocked(replies);
            let first = |of: Blocked| blocked.iter().position(|it| *it == of).map(|at| at + 1);
            [first(Blocked::Often), first(Blocked::Always(Obstacle::IsGrey))]
        };
        assert_eq!(ends(&"+".repeat(11)), [None, None]);
        assert_eq!(ends(&"+".repeat(30)), [Some(12), Some(24)]);
        assert_eq!(ends("xx+++x++x+x"), [Some(6), Some(11)], "it takes nothing back");
        assert_eq!(ends(&"+++++++++++v".repeat(4)), [None, None]);
    }

    /// In plain words, and never those of the line: they can be private.
    #[test]
    fn they_hear_what_was_in_the_way() {
        for (why, by) in [
            ("stale_target", Obstacle::Moves),
            ("element_disabled: \"Continue\" is greyed out", Obstacle::IsGrey),
            ("no_such_text: nothing says it", Obstacle::IsMissing),
            ("not_seen: look first", Obstacle::TakesNoText),
            (NO_FIELD, Obstacle::TakesNoText),
            ("still_there: look first", Obstacle::StaysThere),
            ("refused: background mode", Obstacle::Other),
            ("window_went_away: it closed", Obstacle::Other),
        ] {
            assert_eq!(Obstacle::of(why), by, "{why}");
            let [english, spanish] = [Tongue::English, Tongue::Spanish].map(|tongue| by.told(tongue));
            assert!(english.ends_with(", so I stopped.") && spanish.ends_with(", así que lo dejo."));
        }
    }
}
