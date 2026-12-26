//! What to look at, and what whoever looks is told.

use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::time::Instant;

use dardo_system::{App, Display, Mapping, Process};

use crate::hold::Hold;
use crate::plan::View;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight {
    /// A whole display: this one, or the main one.
    Screen(Option<u32>),
    /// Only the windows of an app: its name, bundle id or process id.
    App(String),
}

#[derive(Debug, Clone)]
pub struct Options {
    /// At most so many pictures a second while nobody waits for what the
    /// hands did.
    pub pace: u32,
    /// Pixels of the longer side of a picture, at most.
    pub longest: u32,
    /// Of the JPEG: 1 to 100, as libjpeg counts.
    pub quality: u8,
    /// Where what is switched on in other apps is noted down until it is
    /// switched off again, for [`undo_a_crash`](crate::undo_a_crash).
    pub note: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            pace: 4,
            longest: 1280,
            // What Apple's encoder makes of 0.7, which the pictures had
            // before: the size and the detail are the same.
            quality: 91,
            note: None,
        }
    }
}

impl Options {
    /// A picture of all that is on that display.
    pub fn picture_of(&self, display: Display) -> Mapping {
        View::of_screen(display, BTreeSet::new(), self.longest).mapping
    }
}

pub enum Seen {
    /// The process whose windows the pictures show from now on.
    Bound(App, Process),
    Shot(Shot),
    /// No picture leaves until the next `Shot`.
    Held(Hold),
    /// It ended. `again`: trying once more may work.
    Lost {
        why: Lost,
        again: bool,
    },
}

/// Why it does not see any more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lost {
    /// The user does not let Dardo record the screen.
    NotAllowed,
    /// macOS did not begin with it, or not with this app or display.
    Failed,
    /// The app shows no window.
    NoWindow,
    AppEnded,
    /// macOS stopped it, and what it says of that.
    Stopped(String),
}

/// For the diary.
impl fmt::Display for Lost {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Lost::NotAllowed => to.write_str("macOS does not let it"),
            Lost::Failed => to.write_str("macOS failed to record it"),
            Lost::NoWindow => to.write_str("the app shows no window"),
            Lost::AppEnded => to.write_str("the app has ended"),
            Lost::Stopped(says) => write!(to, "macOS stopped it: {says}"),
        }
    }
}

pub struct Shot {
    pub jpeg: Vec<u8>,
    /// Where its pixels are on the screens.
    pub mapping: Mapping,
    /// How many windows of the app are in it. `None`: it shows a display.
    pub windows: Option<u32>,
    /// `x, y, w, h` in its pixels. `None`: it is the last one once more.
    pub changed: Option<[i64; 4]>,
    /// When its pixels were on the screen.
    pub captured: Instant,
}
