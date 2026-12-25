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
    /// The replies with a line that did not get through.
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
    /// A reply ended. `came`: whether what it did on the screen got through, or what was
    /// in the way of one of its lines. `None`: it only looked, waited or talked.
    pub fn turn(&mut self, came: Option<Result<(), Obstacle>>) -> Blocked {
        match came {
            None => Blocked::No,
            Some(Ok(())) => {
                self.in_a_row = 0;
                Blocked::No
            }
            Some(Err(by)) => {
                self.in_a_row += 1;
                match self.in_a_row {
                    TOLD => Blocked::Often,
                    LAST.. => Blocked::Always(by),
                    _ => Blocked::No,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `x`: a line of it did not get through. `v`: all of them did. `.`: it only looked.
    fn blocked(replies: &str) -> Vec<Blocked> {
        let mut obstacles = Obstacles::default();
        let came = |reply| match reply {
            'x' => Some(Err(Obstacle::IsGrey)),
            'v' => Some(Ok(())),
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
