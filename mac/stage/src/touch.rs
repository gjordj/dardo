//! What the user does to what is shown.

use std::time::Instant;

/// For whoever runs the app. [`Stage::touched`](crate::Stage::touched) takes
/// each one first.
#[derive(Debug, Clone, PartialEq)]
pub enum Touch {
    /// The agent stops.
    Stop,
    /// To the question.
    Yes,
    No,
    /// The pointer is on something else now. `None`: nothing there waits for
    /// it.
    Over(Option<Waits>),
    /// One drawing goes, by its number.
    Dismiss(u64),
    /// So do all on the same window as that one.
    DismissWindow(u64),
    /// All of them go.
    Clear,
    /// The list of what the agent does goes, and stays away.
    DismissPlan,
    /// So does what is new.
    DismissWhatsNew,
    /// So does what somebody does first.
    DismissFirstSteps,
    /// So does the card of what the user has to do. It is small then.
    DismissToDo,
    /// They want to see all of what is small in the corner: the steps of the agent.
    OpenPlan,
    /// The same of what they have to do.
    OpenToDo,
    /// What is small in the corner goes, until something on it is another.
    HideSmall,
    /// The answer goes to the pasteboard.
    Copy(String),
    /// Who makes the app gets to know what did not work.
    Report,
}

/// What does not go while the pointer is on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    /// By when it came up.
    Question(Instant),
    /// What the companion says, by when that came up.
    Words(Instant),
    /// By its number.
    Answer(u64),
    /// The list in a corner.
    List,
    /// The one in the middle.
    News,
    /// The one of what they have to do.
    ToDo,
}
