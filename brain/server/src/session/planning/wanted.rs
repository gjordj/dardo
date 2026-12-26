//! What somebody wants done.

use dardo_gate::AskedFor;
use dardo_protocol::Origin;
use dardo_protocol::brain::Point;

use crate::session::asked::Open;
use crate::session::trace::Trace;

/// What somebody wants done.
pub struct Wanted {
    pub what: What,
    /// Where the user pointed when they said it.
    pub pointer: Option<Point>,
    /// What the user asked for, when the words of the task are not theirs.
    pub asked: Option<AskedFor>,
    /// The order of theirs that it is for.
    pub trace: Trace,
    /// What was done for it already and did not work, for the model.
    pub tried: Option<String>,
    /// It was done, and since then an app asks this: a model goes on with that.
    pub asks: Option<String>,
    /// It goes on with a request of theirs, and this may be paid already. `None`: it is a new one.
    pub open: Option<Open>,
}

pub enum What {
    New {
        title: String,
        origin: Origin,
    },
    /// A task of the list, once more.
    Again(u64),
}

impl Wanted {
    pub fn new(title: impl Into<String>, origin: Origin) -> Wanted {
        let title = title.into();
        Wanted::only(What::New { title, origin })
    }

    pub fn again(task: u64) -> Wanted {
        Wanted::only(What::Again(task))
    }

    fn only(what: What) -> Wanted {
        Wanted {
            what,
            pointer: None,
            asked: None,
            trace: Trace::default(),
            tried: None,
            asks: None,
            open: None,
        }
    }
}
