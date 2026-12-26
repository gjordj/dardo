//! What the app hears from its session.

use std::time::Duration;

use dardo_eyes::{Hold, Lost};
use dardo_hands::Refusal;
use dardo_lines::Command;
use dardo_protocol::brain::{
    InkShape, Limits, LiveActivity, LiveState, LiveTranscript, Order, OrderBegan, Paid, PlanUpdated, Tokens,
};
use dardo_protocol::{ErrorEvent, Label, Payment, TaskUpdated};
use dardo_system::{Facts, Handle, Mapping, Point, Rect};
use tokio::sync::oneshot;

pub enum Told {
    /// `thinks`: nothing acts, and the model thinks about what they said in the conversation.
    Label {
        label: Label,
        thinks: bool,
    },
    Task(TaskUpdated),
    /// The parts of what the user asked for, and how many are done.
    ToDo(PlanUpdated),
    /// This line has run. One that types is not told: it can have a password in
    /// it.
    Ran(Box<Command>),
    /// Something they asked for goes on, or has other words now.
    Began(OrderBegan),
    /// It is over, and this came of it.
    Order(Order),
    Says(String),
    Error(ErrorEvent),
    /// Why a line was refused, for the user alone: it may name another app.
    Blocked(String),
    /// May the agent do this? The session waits for its answer, and the brain
    /// for so long. `by_itself`: it does, unless the user says no. `pays`: money goes
    /// out by it, and the page says this of that. Without `by_itself` it waits until they
    /// answer, `within` no time. So does what `is_theirs`: only they can do that, and the brain
    /// sees when they have. `language`: the one that `about` is written in, if the brain says it.
    Asks {
        about: String,
        language: Option<String>,
        by_itself: bool,
        pays: Option<Payment>,
        is_theirs: bool,
        within: Option<Duration>,
    },
    /// They said something that is no yes to money, and the question waits still.
    SaysTooLittle,
    /// The money may go, and the agent presses what pays.
    Pays,
    /// It has pressed that, and sees the page since then.
    SeesThePage,
    /// What came of the payment whose card is there. Why, when it is not paid and they
    /// wanted it.
    Paid(Paid, Option<String>),
    /// They gave the answer aloud, and the brain has heard it.
    Answered,
    /// Nobody waits for the answer any more.
    NeverMind,
    /// The agent would act there, and it is being checked whether it may.
    Plans(Point),
    /// It does not. Why, when the user should know.
    GivesUp(Option<String>),
    Acts(Point),
    /// It has written this into an app.
    Types(String),
    Shows(Box<Showing>),
    /// This picture of the screen is in the clipboard now: a PNG or a JPEG.
    Copied(Vec<u8>),
    /// Who makes the app is to know what went wrong.
    Reports,
    /// They want to know what is new.
    ShowsWhatIsNew,
    /// And what they have to do.
    ShowsToDo,
    /// Where the brain looked, and for how long to show it.
    Looked(InkShape, Rect, Duration),
    /// What the brain sees, each time that changes.
    Sees(Sees),
    Live(LiveState),
    Heard(LiveTranscript),
    Talks(LiveActivity),
    /// Of the model, at 24 kHz.
    Voice(Vec<i16>),
    /// What the models have read and written today.
    Tokens(Tokens),
    /// How much of their plan with Claude is used.
    Limits(Limits),
    /// The brain is gone.
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sees {
    Screen,
    /// Nothing, until what must not leave the Mac is gone.
    Hidden(Hold),
    /// `again`: trying once more may work.
    Lost {
        why: Lost,
        again: bool,
    },
}

/// Something the agent shows the user. The brain waits until it is there.
pub struct Showing {
    pub line: Command,
    pub on: On,
    pub done: oneshot::Sender<Result<(), Refusal>>,
}

pub struct On {
    /// The picture that the numbers of the line are about.
    pub picture: Option<Mapping>,
    pub element: Option<(Handle, Facts)>,
}
