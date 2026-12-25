//! The Mac app without its windows: what the user chose, a session with the
//! brain, and what there is to see.
#![cfg(target_os = "macos")]

mod app;
mod choice;
mod claude;
mod errands;
mod light;
mod limits;
mod memory;
mod microphone;
mod mind;
mod notice;
mod open;
mod orders;
mod others;
mod ports;
mod report;
mod session;
mod settings;
mod sharing;
mod shortcut;
mod show;
mod tasks;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod tongue;
mod view;
mod wait;
mod wish;
pub mod words;

pub use app::{first_view, run};
pub use claude::{Claude, Missing};
pub use dardo_stage::Speed;
pub use dardo_update::{REPOSITORY, Release, Update, Version};
pub use limits::Used;
pub use notice::Notice;
pub use ports::{Brain, Brains, Diary, Guard, Mac, Places, Ports, Provider, Running, Sound, SpeechModel};
pub use settings::{Before, Settings};
pub use sharing::Sharing;
pub use shortcut::{Modifier, Refusal, Shortcut, TalkKey};
pub use tongue::of_a_reader;
pub use view::{Download, Fix, Problem, Rehearsal, Status, Talk, View, Way};
pub use wish::Wish;
