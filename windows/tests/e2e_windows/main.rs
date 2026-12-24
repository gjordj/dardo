//! The whole program with its real brain, from the words of the user to what is
//! done: with a Claude Code of the test's own, with the hands of Drive mode on a
//! Windows that is none, both on any system, and on the desktop of a real Windows.

#[cfg(windows)]
mod alone;
mod claude_code;
#[cfg(windows)]
mod desktop;
mod drive;
#[cfg(windows)]
mod listed;
#[cfg(windows)]
mod opened;
#[cfg(windows)]
mod started;

use dardo_console::testing::Home;

/// Somebody whose Claude Code gives these replies, one for each turn.
fn home(replies: &[&str]) -> Home {
    Home::new(env!("CARGO_BIN_EXE_dardo-fixture-claude"), replies)
}
