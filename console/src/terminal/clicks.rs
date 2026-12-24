//! A click into the classic console of Windows begins to select text, and until that
//! ends nobody can write there. Dardo would stand still with its next word, in the
//! middle of a countdown, and their "no" would come too late. So while it works a
//! click there does nothing.

use std::fs::File;
use std::os::windows::io::AsRawHandle;
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Console::{CONSOLE_MODE, GetConsoleMode, SetConsoleCtrlHandler, SetConsoleMode};
use windows::core::BOOL;

use super::mode::{whole, without_clicks};

/// `None`: the clicks are the user's.
static TAKEN: Mutex<Option<Taken>> = Mutex::new(None);

struct Taken {
    console: File,
    /// Its mode before.
    theirs: u32,
}

impl Taken {
    /// Whatever stdin is: the words of Dardo stand in the same window. `None`: there
    /// is no console.
    fn from_the_console() -> Option<Taken> {
        let console = File::options().read(true).write(true).open("CONIN$").ok()?;
        let mut mode = CONSOLE_MODE::default();
        // SAFETY: the handle is open, and the mode lives as long as the call.
        unsafe { GetConsoleMode(HANDLE(console.as_raw_handle()), &raw mut mode) }.ok()?;
        let theirs = whole(mode.0);
        Some(Taken { console, theirs })
    }

    fn set(&self, mode: u32) {
        // SAFETY: the handle is open. A console that is gone has no mode to set.
        let _ = unsafe { SetConsoleMode(HANDLE(self.console.as_raw_handle()), CONSOLE_MODE(mode)) };
    }
}

fn taken() -> MutexGuard<'static, Option<Taken>> {
    TAKEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn take() {
    // SAFETY: a function of ours, which is there as long as the program.
    let _ = unsafe { SetConsoleCtrlHandler(Some(at_ctrl_c), true) };
    let mut taken = taken();
    *taken = Taken::from_the_console();
    if let Some(console) = &*taken {
        console.set(without_clicks(console.theirs));
    }
}

/// The console is as it was, and stays so.
pub fn give_back() {
    if let Some(console) = taken().take() {
        console.set(console.theirs);
    }
}

/// Windows asks this on a thread of its own, and then ends the program. While the
/// brain runs that hears of it, and ends the program by itself.
unsafe extern "system" fn at_ctrl_c(_: u32) -> BOOL {
    give_back();
    BOOL(0)
}

/// For as long as it lives the user can select and copy again.
pub struct Lent;

pub fn lend() -> Lent {
    if let Some(console) = &*taken() {
        console.set(console.theirs);
    }
    Lent
}

impl Drop for Lent {
    fn drop(&mut self) {
        // Not if they were given back meanwhile.
        if let Some(console) = &*taken() {
            console.set(without_clicks(console.theirs));
        }
    }
}
