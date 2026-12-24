//! Words with the user, in the terminal the program was started from.

#[cfg(windows)]
mod clicks;
#[cfg(any(windows, test))]
mod mode;
#[cfg(any(windows, test))]
mod typed;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::io::{IsTerminal, Write, stderr, stdin, stdout};
use std::mem;

#[cfg(unix)]
use self::unix::Keys;
#[cfg(windows)]
use self::windows::Keys;

pub trait Terminal {
    /// Before the first word: Dardo works from now on.
    fn begin(&mut self) {}
    /// After the last one, and all is as it was. The shell that Dardo was started from
    /// reads on here, and would run what the agent may have typed into this window.
    fn leave(&mut self) {
        self.forget();
    }
    /// Somebody is there who can answer.
    fn is_there(&self) -> bool;
    /// Somebody is there, but nothing that they type comes here: what they can do
    /// about it.
    fn unheard(&self) -> Option<&'static str> {
        None
    }
    /// Throws away what was typed and nobody has read yet.
    fn forget(&mut self);
    /// Waits for a line. `None`: nobody is there to write one.
    fn read(&mut self, prompt: &str) -> Option<String>;
    /// A line that they have ended with Return. It waits for none.
    fn typed(&mut self) -> Option<String>;
    fn tell(&mut self, words: &str);
    /// What stands now, in one line. The next one is written over it.
    fn show(&mut self, now: &str);

    /// Waits for the answer. What was typed before the question is none: it can
    /// even be of the agent, that wrote while this window was in front.
    fn ask(&mut self, question: &str) -> Option<String> {
        self.forget();
        self.read(question)
    }
}

/// For whoever ends the program while another thread has the terminal: what was
/// taken of it is the user's again. That is all. On Unix a program in the background
/// that throws away what was typed is halted, and never ends.
pub fn give_back() {
    #[cfg(windows)]
    clicks::give_back();
}

#[derive(Default)]
pub struct Console {
    keys: Keys,
    /// The letters of the line that stands now.
    shown: usize,
}

impl Terminal for Console {
    #[cfg(windows)]
    fn begin(&mut self) {
        clicks::take();
    }

    #[cfg(windows)]
    fn leave(&mut self) {
        self.forget();
        clicks::give_back();
    }

    fn is_there(&self) -> bool {
        stdin().is_terminal() && self.unheard().is_none()
    }

    #[cfg(windows)]
    fn unheard(&self) -> Option<&'static str> {
        self::windows::unheard()
    }

    fn forget(&mut self) {
        if self.is_there() {
            self.keys.forget();
        }
    }

    fn read(&mut self, prompt: &str) -> Option<String> {
        if !self.is_there() {
            return None;
        }
        self.leave_the_line();
        // Not among the words that another program may be reading.
        let _ = write!(stderr(), "{prompt} ");
        // Nothing goes on until they have written it.
        #[cfg(windows)]
        let _lent = clicks::lend();
        let mut line = String::new();
        let read = stdin().read_line(&mut line).ok()?;
        (read > 0).then(|| line.trim().into())
    }

    fn typed(&mut self) -> Option<String> {
        if !self.is_there() {
            return None;
        }
        let line = self.keys.line()?;
        // Their Return ended the line that stood there.
        self.shown = 0;
        Some(line.trim().into())
    }

    fn tell(&mut self, words: &str) {
        self.leave_the_line();
        // Whoever read them may be gone by now.
        let _ = writeln!(stdout(), "{words}");
    }

    fn show(&mut self, now: &str) {
        // With a bell for a new one: they look at another window.
        let bell = if self.shown == 0 { "\x07" } else { "" };
        let _ = write!(stderr(), "{bell}{}", over(self.shown, now));
        self.shown = now.chars().count();
    }
}

impl Console {
    fn leave_the_line(&mut self) {
        if mem::take(&mut self.shown) > 0 {
            let _ = writeln!(stderr());
        }
    }
}

/// From the beginning of the line, and nothing is left of the `before` letters
/// that stood there. What they type comes after it.
fn over(before: usize, now: &str) -> String {
    let left = before.saturating_sub(now.chars().count());
    format!("\r{now} {}{}", " ".repeat(left), "\x08".repeat(left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_leaves_nothing_of_the_one_before_it() {
        assert_eq!(over(0, "in 10 s"), "\rin 10 s ");
        assert_eq!(over(7, "in 9 s"), "\rin 9 s  \x08");
        assert_eq!(over(6, "¿qué?"), "\r¿qué?  \x08");
    }
}
