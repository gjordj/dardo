//! What somebody wants done.

use freefall_gate::AskedFor;
use freefall_protocol::Origin;
use freefall_protocol::brain::Point;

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
        Wanted {
            what: What::New {
                title: title.into(),
                origin,
            },
            pointer: None,
            asked: None,
            trace: Trace::default(),
            tried: None,
            asks: None,
        }
    }

    pub fn again(task: u64) -> Wanted {
        Wanted {
            what: What::Again(task),
            pointer: None,
            asked: None,
            trace: Trace::default(),
            tried: None,
            asks: None,
        }
    }
}
