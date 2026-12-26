//! Phrases that need no model, in English and in Spanish: "Abre Slack.",
//! "Siguiente canción", "turn it down a bit", "nueva pestaña", "scroll down two
//! pages", "open example.com". Those that count nothing but tabs, as "open Slack",
//! "turn it down a bit" and "go to the third tab", in the other twelve languages
//! that Dardo hears as well.
//!
//! [`recognize`] reads what the user typed or said, and [`Intent::lines`] makes
//! command lines of it. They go through the safety gate and the mode of the
//! session like any other.
//!
//! The whole phrase has to be the order. Whatever could mean something else
//! ("baja el volumen a la mitad", "sube el archivo", "type a reply to Anna")
//! is for the model: a wrong order is much worse than a slow one. When it begins
//! with opening an app or going to a tab, [`first_step`] says so: that can run
//! meanwhile.
//!
//! [`by_name`] is for one thing more, in all the languages that Dardo hears:
//! "press Save", "turn off Bluetooth". Which button or switch that is, and whether
//! there is one, the screen says.
//!
//! The user can say a word of their own for any of it: [`taught`] reads "cuando
//! diga correo, abre Gmail", and [`meaning`] what "correo" stands for then.
//!
//! No clock and no I/O: the caller says what time it is.

mod cards;
mod dictation;
mod first;
mod in_english;
mod intent;
mod last;
mod link;
mod name;
mod news;
mod not_done;
mod orders;
mod path;
mod pattern;
mod phrase;
mod pointer;
mod press;
mod report;
mod said;
mod scroll;
mod shortcut;
mod tab;
mod taught;
mod to_do;
mod watch;
mod words;

/// For the app, which does not know the gate.
pub use dardo_gate::who_said_no;
pub use dictation::{Dictation, is_unfinished};
pub use first::first_step;
pub use in_english::warm;
pub use intent::{InstantError, Intent};
pub use last::Last;
pub use not_done::{did_not_run, in_words};
pub use phrase::{Situation, is_dictation, recognize, tab_alone};
pub use pointer::pixel_at;
pub use press::by_name;
pub use shortcut::{already_means, is_taken, meaning, named, put, why_taken};
pub use taught::{example, sentence, shortcut, taught, written};
pub use watch::{Watch, watch};
