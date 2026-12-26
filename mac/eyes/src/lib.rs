//! What Dardo sees of this Mac: pictures of the screen or of one app, and
//! what accessibility lists in them. A picture leaves only when every password
//! field that is known is black in it; while that is in doubt, none does. The apps
//! that keep passwords are black as a whole, and nothing is listed of them.
#![cfg(target_os = "macos")]

mod aim;
mod audience;
mod budget;
mod camera;
mod closed;
mod elements;
mod gate;
mod hold;
mod hurried;
mod jpeg;
mod pace;
mod pixels;
mod plan;
mod secrets;
mod seen;
mod stream;
#[cfg(feature = "testing")]
pub mod testing;
mod watch;
mod watcher;

pub use closed::is_closed;
pub use elements::{Row, Table, bundle_of, clicked, focus, search, secure_fields, table, under, words_of};
pub use hold::Hold;
pub use pace::Acted;
pub use secrets::{Scope, typing};
pub use seen::{Lost, Options, Seen, Shot, Sight};
pub use stream::is_unanswered;
pub use watch::{Eyes, undo_a_crash, watch};
