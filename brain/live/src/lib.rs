//! Live: an open microphone, a model that hears the user and sees the screen,
//! and the tools it works with.

mod app_asks;
mod command;
mod desk;
mod ears;
mod errand;
mod eyes;
mod failure;
mod finder;
mod history;
mod kept;
mod line;
mod live;
mod matching;
mod mind;
mod named;
mod plan;
mod pointing;
mod prompt;
#[cfg(test)]
mod random_talk;
mod reply;
mod request;
mod sight;
mod still;
mod targets;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod theirs;
mod thinking;
mod tools;
mod user;
mod waiting;

pub use app_asks::{after_the_end, is_meant};
pub use command::LOOK_AT_IT;
pub use desk::{ActingTurn, Adds, Before, Delegated, Desk, NOT_UNDERSTOOD, News, Note, Order, Ordered, Since};
pub use errand::Errand;
pub use eyes::{Act, Eyes};
pub use failure::Failure;
pub use finder::Finder;
pub use history::{PAST_LASTS, Past};
pub use live::{Live, Parts};
pub use matching::{names_it, speaks_of, who_is};
pub use mind::Answer;
pub use named::{is_named, is_still, one_command, one_named, one_switch};
pub use plan::{End, Plan, Step, not_to};
pub use prompt::{Reaches, for_computer, instructions};
pub use reply::asks;
pub use targets::Targets;
pub use theirs::THEIRS_LASTS;
pub use tools::{AFTER_A_FAILURE, BUSY, Tools};
