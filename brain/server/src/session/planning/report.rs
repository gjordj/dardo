//! How a task ended: for the user, for the task list and for the tasks after it.

use dardo_data::End;
use dardo_kernel::redact::redact;
use dardo_kernel::{Platform, egress};
use dardo_language::Texts;
use dardo_live::Failure;
use dardo_planner::Outcome;
use dardo_text::text::{len, prefix, squash};

use super::Planning;
use crate::session::board::Ending;
use crate::session::floor::Stop;
use crate::session::trace::Trace;

pub(super) const MAX_MESSAGE: usize = 300;

impl Planning {
    /// For the tasks after this one. `said`: the last words for the user.
    pub(super) fn remember(&self, task: u64, title: &str, outcome: &Outcome, said: &str) {
        let place = &self.place;
        let by_user = place.board.is_by_user(task);
        let (now, mode) = (place.clock.now(), place.terms.mode());
        self.memory.remember(now, mode, title, &result(outcome, said), by_user);
    }

    /// How it ended, for the user and the task list. `left`: what they are told of a list that
    /// was broken off with it.
    pub(super) fn report(&self, task: u64, outcome: &Outcome, model: &str, left: Option<String>) -> Ending {
        let texts = self.place.texts();
        let Some(problem) = outcome.problem(texts) else {
            let words = outcome.words().unwrap_or(outcome.as_str());
            self.place.board.note(task, words);
            return match outcome {
                Outcome::Asked { .. } => Ending::Asked,
                _ => Ending::Done,
            };
        };
        let hint = self.slow_model_hint(model).filter(|_| outcome.is_late());
        let message = match hint {
            Some(hint) => with_hint(&problem, hint, texts),
            None => problem,
        };
        let failure = Failure::because(&message);
        let failure = match left {
            Some(left) => failure.with(&left, texts),
            None => failure,
        };
        // Never to be read as a success.
        let note = match outcome {
            Outcome::Unverified { claim, .. } if !claim.is_empty() => {
                prefix(&texts.gave_up.not_verified(&squash(&redact(claim))), MAX_MESSAGE).to_owned()
            }
            _ => failure.what.clone(),
        };
        match outcome {
            // It may be done.
            Outcome::Unverified { .. } => self.place.error(outcome.as_str(), &message),
            _ => self.place.failed(outcome.as_str(), failure),
        }
        self.place.board.note(task, &note);
        Ending::Stopped
    }

    /// The model could not do it, and has told the user so.
    pub(super) fn did_not_work(&self, task: u64, title: &str, failure: &Failure) -> Ending {
        self.remember(task, title, &Outcome::Stopped(failure.to_string()), "");
        self.place.board.note(task, &failure.what);
        Ending::Stopped
    }

    /// It was to pay, and that is no longer there. They hear just that.
    pub(super) fn paid_nothing(&self, task: u64, title: &str) -> Ending {
        let place = &self.place;
        place.paid_nothing();
        self.did_not_work(task, title, &Failure::because(place.texts().asks.nothing_paid))
    }

    /// The same, for the record. `stop`: why it had to stop, if it had to.
    pub(super) fn record(&self, task: u64, ending: Ending, stop: Option<Stop>, trace: &Trace) {
        let words = || {
            let notes = self.place.board.describe(task).and_then(|task| task.notes);
            notes.and_then(|mut notes| notes.pop()).unwrap_or_default()
        };
        match (ending, stop) {
            (Ending::Done, _) => trace.ends(End::Done),
            (Ending::Asked, _) => trace.ends_asking(&words()),
            (Ending::MadeRoom, _) => {
                self.unbegun.borrow_mut().extend(trace.did_nothing().then_some(task));
                trace.ends(End::WentOn);
            }
            (Ending::Stopped, Some(_)) => trace.ends(End::Stopped),
            (Ending::Stopped, None) => trace.fails(&words()),
        }
    }

    /// It never got to work, or broke.
    pub(super) fn gave_up(&self, task: u64, code: &str, message: String) -> Ending {
        self.place.error(code, &message);
        self.place.board.note(task, &message);
        Ending::Stopped
    }

    /// What helps when a model on this computer takes too long. A screenshot
    /// is a lot of work for a small one.
    fn slow_model_hint(&self, model: &str) -> Option<&'static str> {
        let (place, says) = (&self.place, &self.place.texts().gave_up);
        let hint = match place.terms.platform {
            Platform::Linux => says.slow_model_on_linux,
            _ => says.slow_model,
        };
        egress::is_local(egress::Job::Planner, model, &place.config).then_some(hint)
    }
}

/// What came of a task, for the tasks after it.
fn result(outcome: &Outcome, said: &str) -> String {
    let status = outcome.as_str();
    match (outcome, outcome.words().or(Some(said).filter(|said| !said.is_empty()))) {
        (Outcome::Done { .. }, words) => words.unwrap_or(status).to_owned(),
        (_, Some(words)) => format!("not finished ({status}); {words}"),
        (_, None) => format!("not finished ({status})"),
    }
}

/// The hint is never cut.
fn with_hint(message: &str, hint: &str, texts: &Texts) -> String {
    let rest = MAX_MESSAGE.saturating_sub(len(hint) + 1);
    texts.writing.sentences(prefix(message, rest), hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_of_a_task_is_in_its_own_words() {
        let done = |summary: Option<&str>| Outcome::Done {
            summary: summary.map(Into::into),
        };
        for (outcome, said, text) in [
            (done(Some("sent")), "bye", "sent"),
            (done(None), "bye", "bye"),
            (done(None), "", "done"),
            (
                Outcome::Stopped("press cmd+q (denied)".into()),
                "",
                "not finished (stopped); press cmd+q (denied)",
            ),
            (
                Outcome::OutOfTurns(6),
                "still at it",
                "not finished (max_turns); still at it",
            ),
            (Outcome::OutOfTime, "", "not finished (timeout)"),
        ] {
            assert_eq!(result(&outcome, said), text);
        }
    }
}
