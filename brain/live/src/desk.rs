//! What Live needs from the session it runs in.

use std::rc::Rc;

use dardo_gate::{Question, Reply};
use dardo_kernel::{Frame, Look};
use dardo_lines::{Element, Point};
use dardo_planner::Ended;
use dardo_protocol::brain::Unread;
use dardo_text::tongue::Tongue;
use futures_util::future::LocalBoxFuture;
use tokio::time::Instant;

use crate::mind::Answer;

use crate::failure::Failure;
use crate::plan::Plan;

/// In place of words that nobody understood. They are no yes.
pub const NOT_UNDERSTOOD: &str = "…";

/// What the user sees of a live conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// The user began or stopped talking.
    Talking(bool),
    /// What they said. They may go on while it is not complete. `means`: what
    /// they want with it, when that is a shortcut of theirs. `goes_on`: with
    /// what they asked for before, which was still under way or which the model
    /// asked about. `stops`: all of it is an order to stop.
    Heard {
        words: String,
        means: Option<String>,
        complete: bool,
        goes_on: bool,
        stops: bool,
    },
    /// What they said was only for a line of a job that waits for them.
    Answered(String),
    /// They did not say yes to a line that waited for it, but something else:
    /// it was broken off, and is not to go by itself the next time.
    HeldBack,
    /// A few words from the model.
    Says(String),
    /// What they said to a line that waits for them was not understood, and it still waits.
    /// They are asked this about it.
    NotThat(String),
    /// What they asked for did not work, and nobody goes on with it.
    Failed(Failure),
    /// The model found something here.
    Found(Point),
    /// What it is going to do for a longer request, and what of that is done.
    /// It takes the place of the one before.
    Plan(Plan),
    /// What the model answers, from the start of its reply. It goes on while
    /// it is not complete.
    Answers { words: String, complete: bool },
    /// The model thinks about what they said, or no longer does. Its lines run meanwhile, and
    /// one sees those anyway.
    Thinks(bool),
    /// The model is through with what they said until now. It may not have been
    /// for it, or only a noise: then nothing else is told.
    Through,
    /// The model's voice, to play after what plays now: 16-bit samples at
    /// [`RATE`](dardo_protocol::media::RATE), the low byte first.
    Voice(Vec<u8>),
    /// Drop what was not played yet.
    Hush,
    /// The model could not do something, and the conversation goes on. Why, in
    /// words that are safe to show.
    Problem(String),
    /// The user wants nobody to listen any more: the conversation is over.
    Muted,
}

/// What happens to what they asked for. Only a record of it is made from that.
#[derive(Debug)]
pub enum Note<'a> {
    /// The last sound of what they say was then. They may go on.
    Silent(Instant),
    /// They have finished, and nobody could read what they said, for this reason.
    NotHeard(&'a str),
    /// The model is asked now, and sees this picture.
    Asks(Option<&'a Rc<Frame>>),
    /// More of its reply is here.
    Writes,
    /// The next line for the app names something by its words, and has pixels for
    /// them by then.
    Names(&'a str),
    /// A command was done that is nothing for the app.
    Did(&'a str),
    /// A command did not get as far as the app.
    Refused { line: &'a str, why: &'a str },
    /// Somebody waited until the screen showed what the last line did.
    Looked(Look),
    /// The model is done with it.
    Answered(&'a Answer),
    /// The same, when it needed no model.
    Ordered(&'a Ordered),
}

/// What the user had said to messages before they are asked about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Before {
    /// Nobody has asked them.
    Unasked,
    /// They had said yes, and the list was broken off. Its next one may have gone out. With all
    /// that they said since that yes: see [`Since::said`].
    Agreed(String),
    /// The same, not long ago, and all that they say now is to go on.
    GoesOn(String),
}

/// What came since they let the messages of a list go out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Since {
    /// All that they said, to whomever, each time on a line of its own.
    pub said: String,
    /// Who has theirs, and the list does not say so yet.
    pub went_to: Vec<String>,
    /// Those of them whose chat did not say who they are. They were next on the list, and the
    /// message can have been for another one on it.
    pub unnamed: Vec<String>,
}

/// The user's computer and tasks, as far as Live may touch them.
pub trait Desk {
    fn tell(&self, news: News);

    /// It changes nothing of what is done.
    fn note(&self, _: Note<'_>) {}

    /// The user begins to say something new: nothing is under way that it could
    /// be about, and nothing was asked. Its lines do not go on from the ones
    /// until now.
    fn begins(&self);

    /// What accessibility lists now, in frame pixels. `None`: the app cannot
    /// say.
    fn elements(&self) -> LocalBoxFuture<'_, Option<Vec<Element>>>;

    /// What they want who say this, when all of it is a shortcut of theirs. From
    /// then on it is as if they had said that.
    fn means(&self, words: &str) -> Option<String>;

    /// What to do for words that say it all, such as "next song". `None`: a
    /// model has to read them.
    fn order(&self, words: &str) -> Option<Order>;

    /// The same, of words that only the screen makes an order: "press Save", with
    /// one button of that name. `None`: a model has to read them.
    fn named<'a>(&'a self, words: &'a str) -> LocalBoxFuture<'a, Option<Order>>;

    /// The tab of the terminal that these words alone go to: "dos". Said in the
    /// middle of something they may mean something else.
    fn tab_alone(&self, words: &str) -> Option<u8>;

    /// They said "cancel", and everything is about to stop. After that, this takes
    /// away what an app asks in front of them. `was_busy`: the word may be for what
    /// was under way here. `None`: no app can.
    fn cancel(&self, words: &str, was_busy: bool) -> Option<Order>;

    /// The line for what a request begins with, when that needs no model and the
    /// rest does: `open "Safari"` for "open Safari and find me a flight". `None`:
    /// the model writes all of it.
    fn first_step<'a>(&'a self, words: &'a str) -> LocalBoxFuture<'a, Option<String>>;

    /// An order that does no harm runs as soon as its words are understood, and the
    /// model asks them nothing.
    fn is_ultra_fast(&self) -> bool;

    /// What they are told things in now: their words change it, and so does what they
    /// choose.
    fn tongue(&self) -> Tongue;

    /// Whether a text to write begins with these words. It may be long.
    fn is_dictation(&self, words: &str) -> bool;

    /// Nobody ends so: "tell Ana that I cannot come to the". They are looking
    /// for the next word.
    fn is_unfinished(&self, words: &str) -> bool;

    /// The one turn to act. Nothing else acts until it is dropped, not even
    /// between two of its lines. `None`: something else is acting.
    fn take_turn(&self) -> Option<Box<dyn ActingTurn>>;

    /// Hand a job over, to go on beside the conversation.
    fn delegate(&self, job: &str) -> Result<Delegated, String>;

    /// The user has to do this, or no longer: it is on a list of their own, which
    /// stays from one day to the next. The answer is for the model, and so is the
    /// error, which says why it cannot.
    fn task(&self, what: &str, on: bool) -> Result<String, String>;

    /// What is on that list, for the model.
    fn tasks(&self) -> Result<String, String>;

    /// The user wants this to be one of their own words, or none any more. The
    /// error says why it cannot.
    fn learn(&self, word: &str, on: bool) -> Result<(), String>;

    /// The user wants this kept for good, in place of what has the words `instead`.
    /// Both answers are for the model.
    fn remember(&self, what: &str, instead: Option<&str>) -> Result<String, String>;

    /// They want that no longer which has these words. `None`: nothing of it, once
    /// they have said yes to that.
    fn forget<'a>(&'a self, what: Option<&'a str>) -> LocalBoxFuture<'a, Result<String, String>>;

    /// All that is kept for good, as the model is told it. `None`: there is nothing.
    fn remembered(&self) -> Option<String>;

    /// Whether these messages may go out. If the user has to say so they see them, until
    /// another list is told. Their yes is for one message to each of these people, and for no
    /// other. The error is for the model.
    fn agrees(&self, messages: Plan, before: Before) -> LocalBoxFuture<'_, Result<(), String>>;

    /// Of the last messages that they let go out, or of those that they have just asked for.
    fn since_their_yes(&self) -> Since;

    /// What they let go was pressed and pays, and the model has not seen since what came
    /// of it. Never when no app shows that.
    fn is_paying(&self) -> bool;

    /// The page says that it has the order, or `why_not`. Both answers are for the model.
    fn paid(&self, why_not: Option<&str>) -> Result<String, String>;

    /// The user wants to say `says` for `means` from now on, or for nothing any
    /// more. The error says why they cannot, for the model.
    fn shortcut(&self, says: &str, means: Option<&str>) -> Result<(), String>;

    /// Stop everything that works for the user.
    fn stop(&self) -> LocalBoxFuture<'_, ()>;

    /// The user wants something now: whoever acts stops for that, and has let go
    /// when this ends. A note for the model: of what they had asked for elsewhere.
    fn make_room(&self) -> LocalBoxFuture<'_, Option<String>>;

    /// Why a text that went to a program in a terminal was not read. Before
    /// anybody says that it was sent. It is told once.
    fn unread(&self) -> LocalBoxFuture<'_, Option<Unread>>;

    /// A terminal is in front, and whatever opens comes in front of it.
    fn is_in_a_terminal(&self) -> bool;

    /// The app that the user has in front of them. `None`: nobody can say, they do something else
    /// there while Dardo works behind it, or macOS asks something, which goes with the answer.
    fn front_app(&self) -> Option<String>;

    /// What an app asks because of the last line here, as soon as there is
    /// something that the model has not seen. It is told once.
    fn app_asks(&self) -> LocalBoxFuture<'_, String>;

    /// A line that waits for the user, until they have answered.
    fn question(&self) -> Option<Question>;

    /// What only they could do, when it was seen a moment ago that they had. Nobody waits for it
    /// any more, but they may be saying so just now.
    fn just_done(&self) -> Option<Question>;

    /// They said that, to the line that waits for them if there is one. `seen`:
    /// the one that waited when they began.
    fn answer(&self, words: &str, seen: Option<&Question>);
}

/// Something to do that needs no model.
pub struct Order {
    /// Whether it does no harm when the user had not finished.
    pub is_harmless: bool,
    /// On the computer: whoever acts there stops for it.
    pub acts: bool,
    /// It runs while it is awaited.
    pub run: LocalBoxFuture<'static, Ordered>,
}

/// What came of an order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ordered {
    /// For the model: the line that ran.
    Done(String),
    /// It ran, and what they see is not what they may expect: what it sent waits
    /// there, or what it opened is behind their windows. `told`: for the user.
    Waits { why: &'static str, told: &'static str },
    /// For the user: why it did not.
    Failed(String),
    /// The same, but nothing here is called so: the words mean something else.
    /// `tried`: for the model, the line and what the app said of it.
    Unknown { why: String, tried: Option<String> },
    /// There was nothing to do it to, and nobody has to hear of that.
    Nothing,
}

pub trait ActingTurn {
    /// One line, through the safety gate to the app. An error: it could not
    /// even begin. Dropping the answer stops the line.
    fn act<'a>(&'a self, line: &'a str) -> LocalBoxFuture<'a, Result<Ended, String>>;

    /// Only the user can do `what`: they see `at` which place, and nobody acts until they have.
    /// A yes says that they did it, or `done` has ended: that can be seen. A no says that they
    /// do not want to. Without either it is nothing after a while.
    fn leaves_to_them<'a>(
        &'a self,
        what: &'a str,
        at: Option<Point>,
        done: LocalBoxFuture<'a, ()>,
    ) -> LocalBoxFuture<'a, Reply>;
}

/// Tells whoever does a job what they add to it. False: it is over.
pub type Adds = Box<dyn Fn(&str) -> bool>;

/// A job that was handed over.
pub struct Delegated {
    pub task: u64,
    /// `None`: whoever does it cannot be told of more.
    pub adds: Option<Adds>,
    /// How it ended, in a few words, once it has.
    pub ended: LocalBoxFuture<'static, String>,
}
