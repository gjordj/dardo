//! What is typed in a terminal on Windows. It puts lines together only while
//! somebody waits for one, and nobody can take back such a wait: so the keys
//! are read one by one.

use std::io::{IsTerminal, Write, stderr, stdin};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Console::{
    CONSOLE_MODE, FlushConsoleInputBuffer, GetConsoleMode, GetNumberOfConsoleInputEvents, GetStdHandle, INPUT_RECORD,
    KEY_EVENT, ReadConsoleInputW, STD_INPUT_HANDLE,
};

use super::typed::Typed;

#[derive(Default)]
pub struct Keys(Typed);

impl Keys {
    /// Also a line that has no end yet.
    pub fn forget(&mut self) {
        self.0 = Typed::default();
        if let Some(input) = input() {
            // SAFETY: the input of this process. Without a terminal it fails, and does nothing.
            let _ = unsafe { FlushConsoleInputBuffer(input) };
        }
    }

    pub fn line(&mut self) -> Option<String> {
        let input = input()?;
        while let Some(record) = next(input) {
            for key in keys(&record) {
                let (shown, line) = self.0.key(key);
                let _ = write!(stderr(), "{shown}");
                if line.is_some() {
                    return line;
                }
            }
        }
        None
    }
}

/// The window of Git Bash is a terminal, and Rust knows it as one. But it is no
/// console: all that a program of Windows has of it is a pipe.
pub fn unheard() -> Option<&'static str> {
    let mut mode = CONSOLE_MODE::default();
    // SAFETY: it writes to what lives as long as the call, and fails without a console.
    let is_console = input().is_some_and(|input| unsafe { GetConsoleMode(input, &raw mut mode) }.is_ok());
    (stdin().is_terminal() && !is_console).then_some(
        "Dardo cannot read what you type in this window. Start it from Windows Terminal, or with: winpty dardo",
    )
}

fn input() -> Option<HANDLE> {
    // SAFETY: it takes a number. The handle stays that of the process.
    unsafe { GetStdHandle(STD_INPUT_HANDLE) }.ok()
}

/// What happened in the terminal, if something did: to read it waits otherwise.
fn next(input: HANDLE) -> Option<INPUT_RECORD> {
    let mut many = 0;
    let mut record = [INPUT_RECORD::default()];
    // SAFETY: both write to what lives as long as the call.
    unsafe {
        GetNumberOfConsoleInputEvents(input, &raw mut many).ok()?;
        if many == 0 {
            return None;
        }
        ReadConsoleInputW(input, &mut record, &raw mut many).ok()?;
    }
    (many > 0).then_some(record[0])
}

/// The letter of a key that went down, as often as it repeats.
fn keys(record: &INPUT_RECORD) -> impl Iterator<Item = char> + use<> {
    let (letter, times) = match u32::from(record.EventType) {
        // SAFETY: the type says which of them it is, and the letter is one of UTF-16.
        KEY_EVENT => unsafe {
            let key = record.Event.KeyEvent;
            let times = if key.bKeyDown.as_bool() { key.wRepeatCount } else { 0 };
            (key.uChar.UnicodeChar, times)
        },
        _ => (0, 0),
    };
    let letter = char::from_u32(letter.into()).filter(|letter| *letter != '\0');
    letter
        .into_iter()
        .flat_map(move |letter| std::iter::repeat_n(letter, times.into()))
}
