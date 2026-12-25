//! What the model writes to have something done: one command on each line.

use std::cell::Cell;
use std::fmt::Display;
use std::sync::LazyLock;
use std::time::Duration;

use dardo_lines::drawing::only_draws;
use dardo_lines::{self as lines, Button, Grammar, Point, Verb, all_said, is_verb, said, verb_of};
use dardo_planner::{Ended, How, Obstacle, line_on};
use dardo_text::text::prefix;
use regex::Regex;
use tokio::time::{Instant, sleep};

use crate::desk::Note;
use crate::eyes::{Act, DID_NOTHING, Eyes};
use crate::plan::{End, is_number};
use crate::targets::{ends, has_to_look, place};
use crate::theirs::Became;
use crate::tools::{Tools, Turn};

/// Of a command, when the model is told what came of it, in characters. It
/// knows what it wrote.
const MAX_LINE: usize = 160;
/// What the text of a terminal is called, when it has a name at all.
const TEXT_OF_A_TERMINAL: &str = "\"Terminal content area\"";
/// Why a step of a procedure is not over yet, and nobody can say that something is paid.
pub const LOOK_AT_IT: &str = "not yet: nobody has seen whether it worked. Begin your next reply with that line, once the \
                          screen shows it";
/// And why a message has not gone out yet. What the model wrote after that is mostly what
/// sends it, so it goes on.
const NOT_OUT: &str = "not yet: nothing went out to them. Once the screen shows the message in their chat, write tick \
                       with its number";
/// What the model is told of the line that pays. They see on a card what it says of that.
const SAY_IF_IT_IS_PAID: &str = "[Dardo note] That pays. As soon as a screenshot shows that the shop has the order, \
                                 write this line: paid. When it shows that it did not work, write: not paid \"why\", in \
                                 their language. While it shows neither of them, write neither.";
const NEEDS_TEXT: &str = "it needs text in quotes";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// On the screen, in the words of [`dardo_lines`]. `@"Send"` in it is
    /// the place of what is called so.
    Act(String),
    /// Until the screen has done what the last command makes it do, and for so
    /// long at most.
    Wait(Duration),
    /// Exactly so long, for the user to look at what is there.
    Show(Duration),
    /// Only the user can do `what`, `at` that place: pixels, `@"its words"` or `@t1`. `None`: it
    /// is nowhere on the screen.
    Theirs { at: Option<String>, what: String },
    /// A job that goes on beside the conversation.
    Delegate(String),
    /// The user has to do this, or no longer: it is on a list of their own.
    Task { what: String, on: bool },
    /// What is on it.
    Tasks,
    /// A word is one of the user's own from now on, or not any more.
    Learn { word: String, on: bool },
    /// The user wants this kept for good. `instead`: in place of the one that has
    /// these words.
    Remember { what: String, instead: Option<String> },
    /// Or no longer: the one that has these words. `None`: nothing of it.
    Forget(Option<String>),
    /// The user says that for something longer from now on, or not any more.
    Shortcut { says: String, means: Option<String> },
    /// The user sees these parts of what they asked for, as a list. Without any, a
    /// procedure that was broken off goes on.
    Plan(Vec<String>),
    /// That part ended so: the next one, when none is named.
    Ends(Option<String>, End),
    /// To several people, each with who gets it first. The user sees all of them, and says
    /// yes to that once.
    Messages(Vec<String>),
    /// The page says that it has the order that they let it pay, or why it has not.
    Paid { why_not: Option<String> },
    /// Nothing goes on that works for the user.
    Stop,
}

/// What came of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub went_well: bool,
    /// For the model.
    pub told: String,
    /// The user was asked about it, and said something else than yes or no.
    pub held_back: bool,
    /// It could not run as things were, and may be written again.
    pub is_undone: bool,
    /// Whether what it does on the screen got through, or what was in the way. `None`:
    /// it changes nothing there, or it was not to be: the user or the gate said so.
    pub came: Option<Result<(), Obstacle>>,
}

impl Command {
    /// `None`: these are words for the user, and those begin with a capital
    /// letter. The error says what the model wrote wrong.
    pub fn read(line: &str) -> Option<Result<Command, String>> {
        let line = line.trim_start_matches(|c: char| !c.is_alphabetic());
        if !line.starts_with(char::is_lowercase) {
            return None;
        }
        let rest = line.split_once(char::is_whitespace).map_or("", |(_, rest)| rest);
        let rest = rest.trim_matches(['`', ' ']);
        let words = |of: fn(String) -> Command| match said(rest) {
            Ok(words) if words.is_empty() => Err(NEEDS_TEXT.into()),
            Ok(words) => Ok(of(words)),
            Err(why) => Err(why.to_owned()),
        };
        Some(match &*verb_of(line)? {
            "delegate" => words(Command::Delegate),
            "task" => words(|what| Command::Task { what, on: true }),
            "untask" => words(|what| Command::Task { what, on: false }),
            "tasks" if rest.is_empty() => Ok(Command::Tasks),
            "learn" => words(|word| Command::Learn { word, on: true }),
            "unlearn" => words(|word| Command::Learn { word, on: false }),
            "remember" if rest.starts_with('"') => {
                let mut all = all_said(rest).into_iter();
                let what = all.next().unwrap_or_default();
                let instead = all.next();
                Ok(Command::Remember { what, instead })
            }
            "forget" if rest == "all" => Ok(Command::Forget(None)),
            "forget" if rest.starts_with('"') => words(|what| Command::Forget(Some(what))),
            "shortcut" if rest.starts_with('"') => {
                let mut all = all_said(rest).into_iter();
                let says = all.next().unwrap_or_default();
                let means = all.next();
                Ok(Command::Shortcut { says, means })
            }
            "plan" if rest.is_empty() => Ok(Command::Plan(vec![])),
            "plan" if rest.starts_with('"') => parts(rest).map(Command::Plan),
            "messages" if rest.starts_with('"') => parts(rest).map(Command::Messages),
            "paid" if rest.is_empty() => Ok(Command::Paid { why_not: None }),
            "not" if rest.starts_with("paid \"") => {
                let why = all_said(rest).join(" ");
                match why.is_empty() {
                    true => Err(NEEDS_TEXT.into()),
                    false => Ok(Command::Paid { why_not: Some(why) }),
                }
            }
            "tick" => {
                let (number, texts) = part(rest)?;
                Ok(Command::Ends(number.or(texts.into_iter().next()), End::Done))
            }
            "skip" => ends_with_why(rest, End::Skipped)?,
            // Without a number, all of the request did.
            "failed" => ends_with_why(rest, End::Failed)?,
            "stop" if rest.is_empty() => Ok(Command::Stop),
            "theirs" => theirs(rest)?,
            "wait" => Ok(wait(line)),
            "show" => Ok(Command::Show(Duration::from_millis(rest.parse().ok()?))),
            // "cancel the order" and "report it to them" are for the user.
            "cancel" | "report" if read(line).is_none() => return None,
            // So is "choose the one that you like". What is wrong with a way is for the grammar to say.
            "choose" if Grammar::default().read(line).is_none() => return None,
            verb if is_verb(verb) => Ok(Command::Act(line.to_owned())),
            _ => return None,
        })
    }

    /// Something is done on the screen with it, and it does not only draw over that.
    pub fn acts(&self) -> bool {
        match self {
            Command::Act(line) => !only_draws(line),
            command => command.is_theirs(),
        }
    }

    /// Only the user can do it.
    pub fn is_theirs(&self) -> bool {
        matches!(self, Command::Theirs { .. })
    }

    /// Where it is about, when it says so in pixels: where it clicks, drags or scrolls.
    pub fn points(&self) -> Vec<Point> {
        match self {
            Command::Act(line) => ends(line),
            Command::Theirs { at: Some(at), .. } => ends(&place(at)),
            _ => vec![],
        }
    }
}

/// `214 498 "Tick the box"`. `None`: this is no such line.
fn theirs(rest: &str) -> Option<Result<Command, String>> {
    static LINE: LazyLock<Regex> = LazyLock::new(|| {
        let place = r#"\d+[\s,]+\d+|@"[^"]+"|@'[^']+'|@t\d+"#;
        Regex::new(&format!(r#"^({place})?[\s,]*(["'].*)?$"#)).expect("the pattern is valid")
    });
    let line = LINE.captures(rest)?;
    let at = line.get(1).map(|at| at.as_str().to_owned());
    Some(match said(line.get(2).map_or("", |what| what.as_str())) {
        Ok(what) if what.is_empty() => Err(NEEDS_TEXT.into()),
        Ok(what) => Ok(Command::Theirs { at, what }),
        Err(why) => Err(why.to_owned()),
    })
}

/// `"part" "part"`
fn parts(rest: &str) -> Result<Vec<String>, String> {
    let parts = all_said(rest);
    match parts.is_empty() {
        true => Err(NEEDS_TEXT.into()),
        false => Ok(parts),
    }
}

/// The part of the list that a line is about, and what the line says of it: `12
/// "you said no"`. One without a number is named by its words. `None`: this is no
/// such line.
fn part(rest: &str) -> Option<(Option<String>, Vec<String>)> {
    let (number, texts) = rest.split_at(rest.find('"').unwrap_or(rest.len()));
    let number = number.trim().trim_end_matches([':', '.']);
    if !number.is_empty() {
        return is_number(number).then(|| (Some(number.to_owned()), all_said(texts)));
    }
    Some((None, all_said(texts)))
}

/// `skip 12 "why"`, `skip "its words" "why"`, and `skip "why"` for the next one.
fn ends_with_why(rest: &str, end: fn(String) -> End) -> Option<Result<Command, String>> {
    let (mut which, mut texts) = part(rest)?;
    if which.is_none() && texts.len() > 1 {
        which = Some(texts.remove(0));
    }
    Some(match texts.is_empty() {
        true => Err(NEEDS_TEXT.into()),
        false => Ok(Command::Ends(which, end(texts.join("; ")))),
    })
}

/// What is wrong with it is for the grammar to say.
fn wait(line: &str) -> Command {
    match read(line).map(|line| line.verb) {
        Some(Verb::Wait(ms)) => Command::Wait(Duration::from_millis(ms)),
        _ => Command::Act(line.to_owned()),
    }
}

fn read(line: &str) -> Option<lines::Command> {
    Grammar::default().read(line)?.ok()
}

/// As on a link. The right button brings up a menu.
fn clicks(line: &lines::Command) -> bool {
    matches!(
        line.verb,
        Verb::Click {
            button: Button::Left,
            ..
        } | Verb::Double(_)
    )
}

/// See [`Outcome::came`].
fn came(ended: &Ended) -> Option<Result<(), Obstacle>> {
    match &ended.how {
        _ if only_draws(&ended.line) => None,
        How::Answered(_) | How::Denied(_) | How::Gone => None,
        How::Skipped(why) | How::Failed(why) => Some(Err(Obstacle::of(why))),
        _ => read(&ended.line).is_some_and(|line| line.acts()).then_some(Ok(())),
    }
}

/// It landed on that, and not on a tab or a button, which have a name.
/// `on`: as [`dardo_planner::Ended`] says it.
fn is_text_of_a_terminal(on: Option<&str>) -> bool {
    on.is_none_or(|on| !on.starts_with('"') || on.starts_with(TEXT_OF_A_TERMINAL))
}

impl Outcome {
    /// It went well, and the model needs no word about it.
    fn quiet() -> Outcome {
        Outcome {
            went_well: true,
            told: String::new(),
            held_back: false,
            is_undone: false,
            came: None,
        }
    }

    /// `how` it ended, or why it did not.
    pub fn new(line: &str, went_well: bool, how: impl Display) -> Outcome {
        Outcome {
            went_well,
            told: format!("{} ({how})", prefix(line, MAX_LINE)),
            held_back: false,
            is_undone: false,
            came: None,
        }
    }
}

/// Does the commands of one reply, one after another.
pub struct Doer<'a> {
    tools: &'a Tools,
    eyes: &'a Eyes,
    gives_time: &'a Cell<bool>,
    /// The last command on the screen.
    pub acted: Option<Act>,
    /// From the first command on the screen: nothing else acts between two of
    /// them.
    turn: Option<Turn<'a>>,
}

impl<'a> Doer<'a> {
    /// `gives_time`: set while it does nothing, for the user to look.
    pub fn new(tools: &'a Tools, eyes: &'a Eyes, gives_time: &'a Cell<bool>) -> Doer<'a> {
        Doer {
            tools,
            eyes,
            gives_time,
            acted: None,
            turn: None,
        }
    }

    /// Before a command that acts, if it is the first one.
    pub async fn make_room(&self) {
        if self.turn.is_none() {
            self.tools.make_room().await;
        }
    }

    /// Waits until the screen shows what the last command on it did.
    pub async fn looks(&self) {
        if let Some(act) = self.acted {
            self.tools.note(Note::Looked(self.eyes.settled(act).await));
        }
    }

    /// The last command on the screen, as far as anybody can see.
    async fn did_nothing(&self) -> bool {
        match self.acted {
            Some(act) => self.eyes.did_nothing(act).await,
            None => false,
        }
    }

    /// It does not get as far as the app.
    pub fn refused(&self, line: &str, why: impl Display) -> Outcome {
        let why = why.to_string();
        self.tools.note(Note::Refused { line, why: &why });
        Outcome::new(line, false, why)
    }

    /// `line`: the command as the model wrote it.
    pub async fn run(&mut self, line: &str, command: &Command) -> Outcome {
        let how = match command {
            Command::Act(line) => return self.act(line).await,
            Command::Wait(limit) => {
                let now = self.eyes.at(Instant::now());
                let since = self.acted.map_or(now, |act| act.posted);
                let look = self.eyes.settle(since, *limit).await;
                if self.acted.is_some() {
                    self.tools.note(Note::Looked(look));
                }
                Ok("ok".into())
            }
            Command::Show(time) => {
                self.gives_time.set(true);
                sleep(*time).await;
                self.gives_time.set(false);
                Ok("ok".into())
            }
            Command::Theirs { at, what } => return self.leaves_to_them(line, at.as_deref(), what).await,
            Command::Delegate(job) => {
                // That takes it.
                self.turn = None;
                let handed = self.tools.delegate(job);
                handed.map(|(task, told)| format!("task #{task}: {told}"))
            }
            Command::Task { what, on } => self.tools.task(what, *on),
            Command::Tasks => self.tools.tasks(),
            Command::Learn { word, on } => self.tools.learn(word, *on).map(|()| "ok".into()),
            Command::Remember { what, instead } => self.tools.remember(what, instead.as_deref()),
            Command::Forget(what) => {
                if what.is_none() {
                    // Whoever asks them for their yes takes it.
                    self.turn = None;
                }
                self.tools.forget(what.as_deref()).await
            }
            Command::Shortcut { says, means } => self.tools.shortcut(says, means.as_deref()).map(|()| "ok".into()),
            Command::Plan(steps) => {
                if self.tools.has_unsent() {
                    // As for messages.
                    self.turn = None;
                }
                match self.tools.plan(steps).await {
                    Ok(told) => return self.did_to_the_list(line, "plan", told),
                    Err(why) => Err(why),
                }
            }
            Command::Messages(to) => {
                // Whoever asks them for their yes takes it.
                self.turn = None;
                match self.tools.messages(to).await {
                    Ok(told) => return self.did_to_the_list(line, "messages", Some(told)),
                    Err(why) => Err(why),
                }
            }
            Command::Paid { why_not } => self.tools.paid(why_not.as_deref()),
            Command::Ends(which, End::Done) if self.tools.is_not_out(which.is_some()) => {
                return Outcome::new(line, true, NOT_OUT);
            }
            Command::Ends(which, end) => {
                if !matches!(end, End::Skipped(_)) {
                    if self.acted.is_some() && self.tools.is_in_a_procedure() {
                        return self.refused(line, LOOK_AT_IT);
                    }
                    if self.did_nothing().await {
                        return self.refused(line, DID_NOTHING);
                    }
                }
                match self.tools.end(which.as_deref(), end.clone()) {
                    Ok(told) => return self.did_to_the_list(line, line, told),
                    Err(why) => Err(why),
                }
            }
            Command::Stop => {
                // It waits until nobody has it.
                self.turn = None;
                self.tools.stop().await;
                Ok("ok".into())
            }
        };
        match how {
            Ok(how) => {
                self.tools.note(Note::Did(line));
                Outcome::new(line, true, how)
            }
            Err(why) => self.refused(line, why),
        }
    }

    /// `short`: what the model needs of `line`, to know what this is about.
    fn did_to_the_list(&self, line: &str, short: &str, told: Option<String>) -> Outcome {
        self.tools.note(Note::Did(line));
        told.map_or_else(Outcome::quiet, |told| Outcome::new(short, true, told))
    }

    /// It has it already after the first command that needs it.
    fn takes_the_turn(&mut self) -> Result<(), String> {
        if self.turn.is_none() {
            self.turn = Some(self.tools.take_turn()?);
        }
        Ok(())
    }

    /// Nothing else acts until they have done `what`, or do not want to.
    async fn leaves_to_them(&mut self, line: &str, at: Option<&str>, what: &str) -> Outcome {
        if let Err(why) = self.takes_the_turn() {
            return self.refused(line, why);
        }
        // What changes from now on is what they do.
        self.looks().await;
        let began = self.eyes.at(Instant::now());
        let turn = self.turn.as_ref().expect("it was taken");
        let became = turn.leaves_to_them(self.eyes, at, what).await;
        self.acted = Some(began.into());
        match became {
            Ok(became @ (Became::Done | Became::Changed)) => {
                self.tools.note(Note::Did(line));
                // Nothing else of the reply runs before somebody has looked what it is.
                Outcome::new(line, became == Became::Done, became)
            }
            Ok(became) => self.refused(line, became),
            Err(why) => self.refused(line, why),
        }
    }

    async fn act(&mut self, line: &str) -> Outcome {
        if let Err(why) = self.takes_the_turn() {
            return self.refused(line, why);
        }
        // It may be what the command before this one brings: something else
        // of that name could be there until then, and a menu still moves.
        if has_to_look(line) {
            self.looks().await;
        }
        let turn = self.turn.as_ref().expect("it was taken");
        let is_in_a_terminal = self.tools.is_in_a_terminal();
        let ended = turn.act(line).await;
        // The app says when it did something.
        let done = ended.as_ref().ok().and_then(|ended| Some((ended, ended.posted?)));
        self.acted = Some(match done {
            Some((ended, posted)) => {
                let line = read(&ended.line);
                let is = |such: fn(&lines::Command) -> bool| line.as_ref().is_some_and(such);
                Act {
                    posted,
                    opened: is(|line| matches!(line.verb, Verb::Open { .. } | Verb::Tab(_))),
                    has_to_show: is(lines::Command::has_to_show),
                    in_a_terminal: is_in_a_terminal && is(clicks) && is_text_of_a_terminal(ended.on.as_deref()),
                }
            }
            None => self.eyes.at(Instant::now()).into(),
        });
        let mut outcome = match ended {
            Ok(ended) => Outcome {
                held_back: matches!(ended.how, How::Answered(_)),
                is_undone: matches!(ended.how, How::Skipped(_)),
                came: came(&ended),
                ..Outcome::new(&line_on(&ended.line, ended.on.as_deref()), ended.ran(), ended.how)
            },
            Err(why) => Outcome {
                came: Some(Err(Obstacle::of(&why))),
                ..Outcome::new(line, false, why)
            },
        };
        if self.tools.is_paying() {
            outcome.told += &format!(" {SAY_IF_IT_IS_PAID}");
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use dardo_kernel::config::SpokenShortcut;
    use dardo_planner::Posted;
    use futures_util::future::join;
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::task::LocalSet;

    use super::*;
    use crate::desk::Desk;
    use crate::testing::{World, button};
    use crate::tools::UNDER_WAY;

    fn read(line: &str) -> Command {
        Command::read(line).unwrap().unwrap()
    }

    #[test]
    fn a_command_is_in_small_letters_and_words_are_not() {
        let learn = |word: &str, on| Command::Learn { word: word.into(), on };
        let ends = |which: Option<&str>, end| Command::Ends(which.map(str::to_owned), end);
        let theirs = |at: Option<&str>, what: &str| Command::Theirs {
            at: at.map(str::to_owned),
            what: what.into(),
        };
        for (line, command) in [
            ("click 640 212", Command::Act("click 640 212".into())),
            ("- `click 640 212`", Command::Act("click 640 212`".into())),
            ("2. press enter", Command::Act("press enter".into())),
            ("doubleclick @\"Mail\"", Command::Act("doubleclick @\"Mail\"".into())),
            ("circle 640 212 30", Command::Act("circle 640 212 30".into())),
            ("cancel", Command::Act("cancel".into())),
            ("choose \"Save\"", Command::Act("choose \"Save\"".into())),
            ("wait 800", Command::Wait(Duration::from_millis(800))),
            ("wait a bit", Command::Act("wait a bit".into())),
            ("show 3000", Command::Show(Duration::from_secs(3))),
            (
                "theirs 214 498 \"Tick the box «I'm not a robot»\"",
                theirs(Some("214 498"), "Tick the box «I'm not a robot»"),
            ),
            (
                "theirs @\"I'm not a robot\" \"Tick the box\"",
                theirs(Some("@\"I'm not a robot\""), "Tick the box"),
            ),
            ("`theirs @t1, 'Tick it'`", theirs(Some("@t1"), "Tick it")),
            (
                "theirs \"Say yes on your phone\"",
                theirs(None, "Say yes on your phone"),
            ),
            ("delegate \"tidy \\\"up\\\"\"", Command::Delegate("tidy \"up\"".into())),
            (
                "task \"buy milk\"",
                Command::Task {
                    what: "buy milk".into(),
                    on: true,
                },
            ),
            (
                "untask \"milk\"",
                Command::Task {
                    what: "milk".into(),
                    on: false,
                },
            ),
            ("`tasks`", Command::Tasks),
            ("learn \"Ada Byron\"", learn("Ada Byron", true)),
            ("unlearn \"STAGE\"", learn("STAGE", false)),
            (
                "remember \"My terminal is Ghostty\"",
                Command::Remember {
                    what: "My terminal is Ghostty".into(),
                    instead: None,
                },
            ),
            (
                "remember \"My terminal is iTerm\" \"Ghostty\"",
                Command::Remember {
                    what: "My terminal is iTerm".into(),
                    instead: Some("Ghostty".into()),
                },
            ),
            ("forget \"terminal\"", Command::Forget(Some("terminal".into()))),
            ("`forget all`", Command::Forget(None)),
            (
                "shortcut \"mail\" \"open Gmail\"",
                Command::Shortcut {
                    says: "mail".into(),
                    means: Some("open Gmail".into()),
                },
            ),
            (
                "shortcut \"mail\"",
                Command::Shortcut {
                    says: "mail".into(),
                    means: None,
                },
            ),
            (
                "plan \"Find it\" \"Send it\"",
                Command::Plan(vec!["Find it".into(), "Send it".into()]),
            ),
            ("plan", Command::Plan(vec![])),
            (
                "messages \"Nora: her post\" \"Theo: his photo\"",
                Command::Messages(vec!["Nora: her post".into(), "Theo: his photo".into()]),
            ),
            ("tick", Command::Ends(None, End::Done)),
            ("tick 7", Command::Ends(Some("7".into()), End::Done)),
            ("tick 11.3.", Command::Ends(Some("11.3".into()), End::Done)),
            ("tick \"Water the plants\"", ends(Some("Water the plants"), End::Done)),
            ("skip \"you said no\"", ends(None, End::Skipped("you said no".into()))),
            (
                "skip 12 \"you said no\"",
                ends(Some("12"), End::Skipped("you said no".into())),
            ),
            (
                "skip \"Water the plants\" \"you said no\"",
                ends(Some("Water the plants"), End::Skipped("you said no".into())),
            ),
            (
                "failed 7 \"the page\" \"another page\"",
                ends(Some("7"), End::Failed("the page; another page".into())),
            ),
            ("stop", Command::Stop),
            ("`paid`", Command::Paid { why_not: None }),
            (
                "not paid \"The card was declined\"",
                Command::Paid {
                    why_not: Some("The card was declined".into()),
                },
            ),
        ] {
            assert_eq!(read(line), command, "{line}");
        }
        for words in [
            "Click on File, then on Export.",
            "Stop",
            "stop the music first",
            "cancel the order first",
            "choose the one that you like",
            "plan the trip with her",
            "messages are in the other tab",
            "shortcut keys are in the menu",
            "remember to water the plants",
            "forget it",
            "forget",
            "tick the box",
            "tick 7 boxes",
            "skip the intro",
            "failed to open it",
            "show me the way",
            "theirs is the blue one",
            "theirs 7 boxes",
            "paid the invoice",
            "not paid yet",
            "not the one that they paid",
            "¿Lo abro?",
            "ya está abierto",
            "3",
            "",
        ] {
            assert_eq!(Command::read(words), None, "{words}");
        }
        for (line, why) in [
            ("delegate", "it needs text in quotes"),
            ("task \"\"", "it needs text in quotes"),
            ("forget \"\"", "it needs text in quotes"),
            ("skip 12", "it needs text in quotes"),
            ("plan \"Find it", "it needs text in quotes"),
            ("messages \"Nora: her post", "it needs text in quotes"),
            ("not paid \"\"", "it needs text in quotes"),
            ("theirs 214 498", "it needs text in quotes"),
            ("theirs 214 498 \"Tick the", "unterminated quoted string"),
            ("delegate \"tidy the", "unterminated quoted string"),
        ] {
            assert_eq!(Command::read(line), Some(Err(why.into())), "{line}");
        }
    }

    #[test]
    fn knows_where_a_command_points() {
        for (line, points) in [
            ("click 640 212", &[(640, 212)][..]),
            ("drag 1 2 30 40", &[(1, 2), (30, 40)]),
            ("scroll 5 6 down", &[(5, 6)]),
            ("type \"12 34\"", &[]),
            ("click @\"Apply\"", &[]),
            ("circle 1 2 3", &[]),
            ("theirs 214 498 \"Tick 1 2\"", &[(214, 498)]),
            ("theirs @\"I'm not a robot\" \"Tick it\"", &[]),
            ("theirs \"Say yes on your phone\"", &[]),
            ("tasks", &[]),
        ] {
            assert_eq!(read(line).points(), points, "{line}");
        }
    }

    /// Do them, and say what came of each.
    async fn outcomes(world: &World, lines: &[&str]) -> Vec<Outcome> {
        let (tools, eyes, gives_time) = (world.tools(unbounded_channel().0), world.eyes(), Cell::default());
        let mut doer = Doer::new(&tools, &eyes, &gives_time);
        let mut outcomes = vec![];
        for line in lines {
            outcomes.push(doer.run(line, &read(line)).await);
        }
        outcomes
    }

    fn told(outcomes: &[Outcome]) -> Vec<(bool, &str)> {
        outcomes.iter().map(|it| (it.went_well, &*it.told)).collect()
    }

    #[tokio::test(start_paused = true)]
    async fn nothing_else_acts_between_two_commands() {
        let world = World::new();
        world.desk.shows([button("Search field", 1016, 558)]);
        let came = outcomes(&world, &["click @\"search field\"", "type \"Jev\"", "press enter"]).await;
        assert_eq!(
            told(&came),
            [
                (true, "click 1036 568 (ok)"),
                (true, "type \"Jev\" (ok)"),
                (true, "press enter (ok)")
            ]
        );
        assert_eq!((world.desk.turns.get(), world.desk.is_acting()), (1, false));
    }

    #[tokio::test(start_paused = true)]
    async fn says_why_a_command_did_not_go_well() {
        let world = World::new();
        world
            .desk
            .ends
            .borrow_mut()
            .extend([Ok(How::Denied("no".into())), Err("held: a password field".into())]);
        let long = format!("type \"{}\"", "a".repeat(500));
        let came = outcomes(&world, &["click 1 2", "press tab", "click @t9", &long]).await;
        assert_eq!(
            told(&came)[..3],
            [
                (false, "click 1 2 (denied: no)"),
                (false, "press tab (held: a password field)"),
                (false, "click @t9 (unknown ref t9)"),
            ]
        );
        assert!(came[3].told.ends_with("aaa (ok)") && came[3].told.len() < 200);
        let turn = world.desk.take_turn();
        let came = outcomes(&world, &["press tab"]).await;
        assert_eq!(
            told(&came),
            [(false, "press tab (busy: another action is running, and stop ends it)")]
        );
        drop(turn);
    }

    /// The model hears once how to say it, and nobody says it for the model.
    #[tokio::test(start_paused = true)]
    async fn the_line_that_pays_asks_what_came_of_it() {
        let world = World::new();
        world.desk.pays.set(true);
        let came = outcomes(&world, &["click 1 2", "paid", "not paid \"The card was declined\""]).await;
        let note = format!("click 1 2 (ok) {SAY_IF_IT_IS_PAID}");
        assert_eq!(
            told(&came),
            [
                (true, &*note),
                (true, "paid (ok)"),
                (true, "not paid \"The card was declined\" (ok)")
            ]
        );
        let said = world.desk.paid.take();
        assert_eq!(said, [None, Some("The card was declined".to_owned())]);
        // It has seen the screen since, and this one pays nothing.
        world.desk.note(Note::Asks(world.eyes().look().as_ref()));
        assert_eq!(
            told(&outcomes(&world, &["click 1 2"]).await),
            [(true, "click 1 2 (ok)")]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn waits_for_the_screen_and_not_for_the_time() {
        let world = World::new();
        let start = Instant::now();
        let changes = async {
            sleep(Duration::from_millis(300)).await;
            world.push_screen(0.3, Some((40, 40)));
        };
        let (came, ()) = join(outcomes(&world, &["press tab", "wait 5000", "wait 700"]), changes).await;
        assert_eq!(told(&came)[1], (true, "wait 5000 (ok)"));
        assert_eq!(
            start.elapsed().as_millis(),
            450,
            "it had settled, and did not change again"
        );
        outcomes(&world, &["press tab", "wait 700"]).await;
        assert_eq!(start.elapsed().as_millis(), 1150);
        let came = outcomes(&world, &["show 3000", "press tab", "show 700"]).await;
        assert_eq!(told(&came)[0], (true, "show 3000 (ok)"));
        assert_eq!(
            start.elapsed().as_millis(),
            4850,
            "time to look is not over when the screen is still"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn looks_for_a_name_on_what_the_command_before_it_brings() {
        let world = World::new();
        world.desk.shows([button("Sound", 0, 0)]);
        let start = Instant::now();
        let menu = async {
            sleep(Duration::from_millis(200)).await;
            world.push_screen(0.2, Some((40, 40)));
            sleep(Duration::from_millis(100)).await;
            world.desk.shows([button("Sound", 100, 40)]);
            world.push_screen(0.3, Some((80, 40)));
        };
        let (came, ()) = join(outcomes(&world, &["click 5 5", "click @\"Sound\""]), menu).await;
        assert_eq!(told(&came)[1], (true, "click 120 50 (ok)"));
        assert_eq!(start.elapsed().as_millis(), 450, "it had stopped moving");
        // Pixels are from the screenshot, and wait for nothing.
        outcomes(&world, &["click 5 5", "click 6 6"]).await;
        assert_eq!(start.elapsed().as_millis(), 450);
    }

    #[tokio::test(start_paused = true)]
    async fn what_open_opens_is_there_when_it_ends() {
        for line in ["open \"System Settings\"", "tab \"System Settings\""] {
            let world = World::new();
            world.desk.shows([button("Bluetooth", 100, 40)]);
            let start = Instant::now();
            world.desk.posted.set(Some(Posted {
                at: 0.0,
                client_at: None,
            }));
            outcomes(&world, &[line, "click @\"Bluetooth\""]).await;
            assert_eq!(start.elapsed().as_millis(), 250, "it does not wait for more to change");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_planner_and_a_stop_get_the_turn() {
        let world = World::new();
        LocalSet::new()
            .run_until(async {
                let lines = [
                    "press tab",
                    "delegate \"tidy up\"",
                    "press tab",
                    "stop",
                    "task \"buy milk\"",
                    "tasks",
                    "untask \"buy milk\"",
                    "learn \"STAGE\"",
                    "unlearn \"Figma\"",
                    "shortcut \"mail\" \"open Gmail\"",
                    "shortcut \"post\"",
                ];
                let came = outcomes(&world, &lines).await;
                assert_eq!(
                    told(&came)[1..],
                    [
                        (true, &*format!("delegate \"tidy up\" (task #1: {UNDER_WAY})")),
                        (false, "press tab (busy: another action is running, and stop ends it)"),
                        (true, "stop (ok)"),
                        (true, "task \"buy milk\" (ok)"),
                        (true, "tasks (buy milk)"),
                        (true, "untask \"buy milk\" (ok)"),
                        (true, "learn \"STAGE\" (ok)"),
                        (false, "unlearn \"Figma\" (it is none of the user's words)"),
                        (true, "shortcut \"mail\" \"open Gmail\" (ok)"),
                        (false, "shortcut \"post\" (they have none)"),
                    ]
                );
                assert_eq!(world.desk.words.list(), ["STAGE"]);
                let mail = SpokenShortcut {
                    says: "mail".into(),
                    means: "open Gmail".into(),
                };
                assert_eq!(world.desk.shortcuts.list(), [mail]);
                assert_eq!((world.desk.turns.get(), world.desk.stops.get()), (1, 1));
            })
            .await;
    }

    #[tokio::test(start_paused = true)]
    async fn what_they_want_remembered_is_kept_replaced_and_forgotten() {
        let world = World::new();
        let bus = "remember \"I take the bus\"";
        let why = format!("{bus} (they want no memory)");
        assert_eq!(told(&outcomes(&world, &[bus]).await), [(false, &*why)]);
        world.desk.remembered.set(Some(vec![]));
        let lines = [
            bus,
            "remember \"I take the train\" \"I take the bus\"",
            "remember \"I walk home\"",
            "forget \"I walk home\"",
        ];
        let came = outcomes(&world, &lines).await;
        assert!(came.iter().all(|came| came.went_well), "{came:?}");
        let left = || world.desk.remembered.list().unwrap();
        assert_eq!(left(), ["I take the train"]);
        // They are asked for their yes in a turn of its own.
        let came = outcomes(&world, &["press tab", "forget all"]).await;
        assert_eq!(told(&came)[1], (true, "forget all (ok)"));
        assert_eq!(left(), [""; 0]);
    }
}
