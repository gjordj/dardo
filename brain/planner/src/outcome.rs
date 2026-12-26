//! How a run ended, and what the user reads about it.

use dardo_gate::who_said_no;
use dardo_kernel::ModelError;
use dardo_kernel::model::Cause;
use dardo_language::Texts;
use dardo_text::text::{capital, on_one_line};

use crate::obstacles::Obstacle;

/// The longest message an overlay shows.
const MAX_CHARS: usize = 300;

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done {
        /// The model's words. `None`: the screen showed the task complete
        /// before the model said so.
        summary: Option<String>,
    },
    /// The model needs an answer from the user first.
    Asked {
        question: String,
    },
    /// The model said done, and the screen does not show it.
    Unverified {
        claim: String,
        why: String,
    },
    OutOfTurns(u32),
    OutOfTime,
    /// The same actions kept repeating.
    Stuck(Vec<String>),
    /// No line got through any more, because of this.
    Blocked(Obstacle),
    /// By the user, or because a line failed or was denied.
    Stopped(String),
    /// No picture of the screen comes, and why.
    Unseen(String),
    /// The model did not answer.
    Failed(ModelError),
}

impl Outcome {
    /// For the journal.
    pub fn as_str(&self) -> &'static str {
        match self {
            Outcome::Done { .. } => "done",
            Outcome::Asked { .. } => "asked",
            Outcome::Unverified { .. } => "unverified",
            Outcome::OutOfTurns(_) => "max_turns",
            Outcome::OutOfTime => "timeout",
            Outcome::Stuck(_) | Outcome::Blocked(_) => "stuck",
            Outcome::Stopped(_) => "stopped",
            Outcome::Unseen(_) | Outcome::Failed(_) => "error",
        }
    }

    /// The same: what the user is not told, where there is more to it.
    pub fn why(&self) -> Option<String> {
        match self {
            Outcome::Unverified { why, .. } | Outcome::Stopped(why) | Outcome::Unseen(why) => Some(why.clone()),
            Outcome::Failed(error) => Some(error.to_string()),
            _ => None,
        }
    }

    /// The run, or the model, took too long.
    pub fn is_late(&self) -> bool {
        match self {
            Outcome::OutOfTime => true,
            Outcome::Failed(error) => error.cause == Cause::TimedOut,
            _ => false,
        }
    }

    /// What came of it, in the words of whoever ended it.
    pub fn words(&self) -> Option<&str> {
        let words = match self {
            Outcome::Done { summary } => summary.as_deref()?,
            Outcome::Asked { question: words } | Outcome::Unverified { claim: words, .. } | Outcome::Stopped(words) => {
                words
            }
            _ => return None,
        };
        Some(words).filter(|words| !words.is_empty())
    }

    /// What to tell the user about a task that did not end well: one line,
    /// without keys. `None`: it did.
    pub fn problem(&self, texts: &Texts) -> Option<String> {
        let says = &texts.gave_up;
        let told = match self {
            Outcome::Done { .. } | Outcome::Asked { .. } => return None,
            Outcome::Unverified { .. } => says.unverified.into(),
            Outcome::OutOfTurns(turns) => says.steps((*turns).into()),
            Outcome::OutOfTime => says.too_late.into(),
            // The actions can hold what the model typed, so they are not shown.
            Outcome::Stuck(_) => says.same_thing.into(),
            Outcome::Blocked(by) => by.told(says).into(),
            Outcome::Stopped(why) => match who_said_no(why, &texts.orders.why) {
                Some(who) => texts.counts.all(&capital(who)),
                None => says.a_step_failed.into(),
            },
            Outcome::Unseen(_) => says.sees_nothing.into(),
            Outcome::Failed(error) => error.told(texts),
        };
        Some(on_one_line(&told, MAX_CHARS))
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::{ENGLISH, Written};

    use super::*;

    #[test]
    fn says_in_plain_words_what_went_wrong() {
        for (outcome, text) in [
            (
                Outcome::Failed(ModelError::other("no  such\nmodel")),
                "The model failed: no such model",
            ),
            (Outcome::OutOfTurns(1), "Stopped after 1 step."),
            (Outcome::OutOfTurns(6), "Stopped after 6 steps."),
            (Outcome::OutOfTime, "It took too long, so I stopped."),
            // Nothing of what it did, and no reason that is for a model.
            (
                Outcome::Stuck(vec!["press #7 \"private\"".into()]),
                "I did the same three times and got nowhere, so I stopped.",
            ),
            (
                Outcome::Stopped("command failed or denied".into()),
                "A step did not work, so I stopped.",
            ),
            // They were asked, and know what they said.
            (Outcome::Stopped("closes: cmd+q (not confirmed)".into()), "You said no."),
            (
                Outcome::Stopped("closes: cmd+q (stopped by the user)".into()),
                "You stopped it.",
            ),
            (
                Outcome::Stopped("closes: cmd+q (nobody answered)".into()),
                "You were asked, and did not answer.",
            ),
            (
                Outcome::Unseen("a password field".into()),
                "I no longer see the screen, so I stopped.",
            ),
            (
                Outcome::Unverified {
                    claim: "sent it".into(),
                    why: "no turns left".into(),
                },
                "I could not confirm that it is done.",
            ),
            (
                Outcome::Blocked(Obstacle::IsGrey),
                "What I have to press stays grey, so I stopped.",
            ),
        ] {
            assert_eq!(outcome.problem(ENGLISH).as_deref(), Some(text));
        }
        assert_eq!(Outcome::Done { summary: None }.problem(ENGLISH), None);
    }

    /// Elsewhere it stands behind a colon, and begins small there.
    #[test]
    fn who_said_no_reads_it_as_a_sentence_of_their_language() {
        for (code, told) in [
            ("es", "Dijiste que no."),
            ("ja", "あなたが「いいえ」と答えました。"),
            ("hi", "आपने मना किया।"),
            ("th", "คุณตอบว่าไม่"),
        ] {
            let stopped = Outcome::Stopped("closes: cmd+q (not confirmed)".into());
            let texts = Written::of(code).unwrap().texts();
            assert_eq!(stopped.problem(texts).as_deref(), Some(told));
        }
    }

    #[test]
    fn a_model_that_did_not_answer_in_time_is_late() {
        let failed = |cause| Outcome::Failed(ModelError::new(cause, "no answer"));
        assert!(failed(Cause::TimedOut).is_late() && Outcome::OutOfTime.is_late());
        assert!(!failed(Cause::Network).is_late());
    }
}
