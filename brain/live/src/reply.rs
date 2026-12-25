//! One reply of the model, and what came of it so far. Its commands run while it
//! is still writing the rest.

use std::cell::RefCell;
use std::rc::Rc;

use dardo_kernel::{Frame, ModelError};
use dardo_lines::quote;
use dardo_planner::Came;
use futures_util::StreamExt;
use futures_util::stream::{LocalBoxStream, iter};
use tokio::sync::SetOnce;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::command::{Command, Doer, Outcome};
use crate::eyes::{Act, Eyes};
use crate::failure::Failure;
use crate::line::{Line, Lines};
use crate::plan::End;
use crate::tools::{AFTER_A_FAILURE, Tools};

/// Commands of one reply. A long form needs fewer.
pub const MAX_COMMANDS: usize = 40;
/// Of a command that began and of which nothing more was heard.
pub const BROKEN_OFF: &str = "broken off: it may be done, or a part of it";

#[derive(Debug, Default)]
pub struct Reply {
    pub written: String,
    /// Each command, and what came of it, if anything did yet.
    pub commands: Vec<(String, Option<Outcome>)>,
    /// One of them acts.
    acts: bool,
    /// For the user, each with how many commands stand before it.
    pub words: Vec<(usize, String)>,
    /// Nothing is for the user: what was said was not for the model.
    pub silent: bool,
    /// The commands finish the request, and then it says this.
    pub done: Option<String>,
    /// It goes on with the request no longer.
    pub failed: Option<Failure>,
    /// It wants to see the screen, and was shown it: something that it waits for
    /// is not there yet.
    pub waits: bool,
    /// The connection was lost before its end.
    pub is_cut_off: bool,
}

/// Why a reply was not read to its end.
pub enum Halt {
    /// It needs the screen as it is now, after what it did last. The commands
    /// that are left did not run, because of this.
    Look(&'static str, Option<Act>),
    Failed(ModelError),
}

/// What one reply may do.
pub struct Limits<'a> {
    /// The screenshot it is written with.
    pub shown: Option<&'a Rc<Frame>>,
    /// The model has one already that shows the same.
    pub is_known: bool,
    /// It was sent none, and may ask for one.
    pub may_look: bool,
    /// What it points at may have changed since the screenshot.
    pub recheck: bool,
    /// Set once the user has finished talking. Nothing runs or shows before.
    pub sure: &'a SetOnce<()>,
}

impl Reply {
    /// So many commands did, before one that did not.
    pub fn went_well(&self) -> usize {
        let went_well = |(_, outcome): &&(String, Option<Outcome>)| outcome.as_ref().is_some_and(|it| it.went_well);
        self.commands.iter().take_while(went_well).count()
    }

    /// One of its commands did.
    pub fn has_begun(&self) -> bool {
        self.commands.iter().any(|(_, outcome)| outcome.is_some())
    }

    /// One of them did, and is not over.
    pub fn is_acting(&self) -> bool {
        let mut commands = self.commands.iter();
        commands.any(|(line, outcome)| *outcome == Some(Outcome::new(line, false, BROKEN_OFF)))
    }

    /// The last one that began only waited for a yes: that is none.
    pub fn takes_back_the_last(&mut self) {
        let last = self.commands.iter_mut().rfind(|(_, outcome)| outcome.is_some());
        if let Some((_, outcome)) = last {
            *outcome = None;
        }
    }

    /// What came of those that do something on the screen, when there are any.
    pub fn came(&self) -> Option<Came> {
        let came = || self.commands.iter().filter_map(|(_, outcome)| outcome.as_ref()?.came);
        let got_through = came().any(|came| came.is_ok());
        match came().find_map(Result::err) {
            Some(by) if got_through => Some(Came::InPart(by)),
            Some(by) => Some(Came::Not(by)),
            None => got_through.then_some(Came::Through),
        }
    }

    /// It wants to see something that is not there yet, and does nothing else.
    pub fn only_waits(&self) -> bool {
        self.waits && self.commands.is_empty()
    }

    /// Its commands without those that could not run, when it does something with them. To
    /// wait after them is that, too.
    pub fn did(&self) -> Option<String> {
        let is_undone = |outcome: &Option<Outcome>| outcome.as_ref().is_some_and(|it| it.is_undone);
        let did = self.commands.iter().filter(|(_, outcome)| !is_undone(outcome));
        let lines: Vec<&str> = did.map(|(line, _)| line.as_str()).collect();
        ((self.acts || self.waits) && !lines.is_empty()).then(|| lines.join("\n"))
    }

    /// The user hears something, or that it is done.
    pub fn speaks(&self) -> bool {
        !self.silent && (self.is_last() || !self.words.is_empty())
    }

    /// The model thinks that nothing is left to do for the request.
    fn is_last(&self) -> bool {
        self.done.is_some() || self.failed.is_some()
    }

    /// Nothing is left to do for the request.
    pub fn finishes(&self) -> bool {
        self.commands.is_empty() && !self.waits || self.is_last() && self.went_well() == self.commands.len()
    }

    /// To the user.
    pub fn says(&self) -> String {
        let done = self.done.iter().filter(|words| self.finishes() && !words.is_empty());
        let words = self.words.iter().map(|(_, words)| words).chain(done);
        words.map(String::as_str).collect::<Vec<_>>().join("\n")
    }
}

/// Also of Chinese and Japanese, and of Arabic.
const QUESTION_MARKS: [char; 3] = ['?', '？', '؟'];

/// The words ask the user something. Before their end, a question in quotes is
/// somebody else's, and a "?" before a letter is a part of a link.
pub fn asks(words: &str) -> bool {
    let is_after_it = |c: char| !c.is_alphanumeric() && !QUESTION_MARKS.contains(&c);
    if words.trim_end_matches(is_after_it).ends_with(QUESTION_MARKS) {
        return true;
    }
    let mut is_quoted = false;
    let next = words.chars().skip(1).map(Some).chain([None]);
    words.chars().zip(next).any(|(c, next)| {
        is_quoted = match c {
            '"' => !is_quoted,
            '«' | '“' => true,
            '»' | '”' => false,
            _ => is_quoted,
        };
        QUESTION_MARKS.contains(&c) && !is_quoted && !next.is_some_and(char::is_alphanumeric)
    })
}

/// Read a reply to its end. Its commands go out as soon as each is written.
pub async fn read(
    pieces: LocalBoxStream<'_, Result<String, ModelError>>,
    limits: &Limits<'_>,
    reply: &RefCell<Reply>,
    tools: &Tools,
    commands: UnboundedSender<Result<Command, String>>,
) -> Result<(), Halt> {
    let mut lines = Lines::default();
    // The last line may have no end.
    let mut pieces = pieces.map(Some).chain(iter([None]));
    while let Some(piece) = pieces.next().await {
        let piece = piece.transpose().map_err(Halt::Failed)?;
        let mut reply = reply.borrow_mut();
        let whole = match &piece {
            Some(piece) => {
                reply.written.push_str(piece);
                lines.feed(piece)
            }
            None => lines.end().into_iter().collect(),
        };
        for line in whole {
            match line {
                Line::Do(line, command) => {
                    reply.commands.push((line, None));
                    reply.acts |= command.as_ref().is_ok_and(Command::acts);
                    let points = command.as_ref().is_ok_and(|command| !command.points().is_empty());
                    let blind = points && limits.shown.is_none();
                    let command = match command {
                        _ if blind && limits.may_look && reply.commands.len() == 1 => {
                            let why = "not run: you had no screenshot to point in. Here it is.";
                            return Err(Halt::Look(why, None));
                        }
                        _ if blind => Err("not run: you have no screenshot to point in".into()),
                        _ if reply.commands.len() > MAX_COMMANDS => {
                            Err(format!("not run: at most {MAX_COMMANDS} commands in one reply"))
                        }
                        command => command,
                    };
                    // Nobody takes it when the running of commands was halted.
                    let _ = commands.send(command);
                }
                Line::Look if limits.may_look && reply.commands.is_empty() => return Err(Halt::Look("", None)),
                Line::Look => reply.waits = true,
                Line::Silent => reply.silent = true,
                Line::Done(words) => reply.done = Some(words),
                // One of a list of theirs did, and the others go on.
                Line::Failed(Failure { what, tried }) if tools.is_on_the_list(&what) => {
                    let tried = tried.join("; ");
                    let line = format!("failed {} {}", quote(&what), quote(&tried));
                    reply.commands.push((line, None));
                    let _ = commands.send(Ok(Command::Ends(Some(what), End::Failed(tried))));
                }
                Line::Failed(failure) => reply.failed = Some(failure),
                Line::Said(words) => {
                    let after = reply.commands.len();
                    reply.words.push((after, words));
                }
            }
        }
    }
    Ok(())
}

/// Run the commands one after another, once the user has finished talking.
pub async fn run(
    mut commands: UnboundedReceiver<Result<Command, String>>,
    limits: &Limits<'_>,
    reply: &RefCell<Reply>,
    eyes: &Eyes,
    mut doer: Doer<'_>,
) -> Result<Option<Act>, Halt> {
    let mut to_recheck = limits.shown.filter(|_| limits.recheck);
    let mut stuck = false;
    let mut n = 0;
    while let Some(command) = commands.recv().await {
        limits.sure.wait().await;
        if !stuck && command.as_ref().is_ok_and(Command::acts) {
            // Before the look: a job would go on changing the screen.
            doer.make_room().await;
        }
        let is_theirs = command.as_ref().is_ok_and(Command::is_theirs);
        if is_theirs {
            // They may be quicker than the lines before it.
            to_recheck = limits.shown.filter(|_| limits.recheck);
        }
        let points = command.as_ref().map(Command::points).unwrap_or_default();
        if let Some(shown) = to_recheck.filter(|_| !points.is_empty()) {
            // What it opened covers what is in the screenshot.
            if is_theirs || doer.acted.is_some_and(|act| act.opened) {
                doer.looks().await;
            }
            if eyes.moved(shown, points).await {
                let why = "not run: the screen changed after that screenshot. Here it is now.";
                return Err(Halt::Look(why, doer.acted));
            }
            to_recheck = None;
        }
        let line = reply.borrow().commands[n].0.clone();
        reply.borrow_mut().commands[n].1 = Some(Outcome::new(&line, false, BROKEN_OFF));
        let outcome = match &command {
            Err(why) => doer.refused(&line, why),
            Ok(_) if stuck => doer.refused(&line, AFTER_A_FAILURE),
            Ok(command) => doer.run(&line, command).await,
        };
        if is_theirs {
            // It was their screen until now.
            to_recheck = limits.shown;
        }
        stuck |= !outcome.went_well;
        reply.borrow_mut().commands[n].1 = Some(outcome);
        n += 1;
    }
    Ok(doer.acted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_has_its_mark_outside_of_quotes() {
        for (words, is_one) in [
            ("Which Marta?", true),
            ("どれですか？", true),
            ("أي واحد؟", true),
            ("On it.\n¿Se lo mando a Marta (la de \"ventas\")?", true),
            ("Shall I write \"Are you coming?\"", true),
            ("**What time** shall I move it to? It is at nine now.", true),
            (
                "I see no tab \"Matilda\". Which one? There are «Audio» and «Podcast».",
                true,
            ),
            ("It is at example.com/?q=flights", false),
            ("Ana asks: «¿Vienes a la reunión?». The field is empty.", false),
            ("\"Shall we eat at two?\" and “How late?” are from Pablo.", false),
            ("", false),
        ] {
            assert_eq!(asks(words), is_one, "{words}");
        }
    }
}
