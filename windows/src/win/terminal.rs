//! The window that this program was started from. What the agent types there would
//! answer our own questions, so nothing of it goes to that one, and with a question
//! it comes to the front.

use std::io::{IsTerminal, stderr, stdin, stdout};
use std::sync::OnceLock;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Console::GetConsoleWindow;
use windows::Win32::UI::WindowsAndMessaging::{GA_ROOTOWNER, GetAncestor, GetForegroundWindow, IsWindowVisible};

use super::probe;

/// The one in front as this program started.
static BEGAN_IN: OnceLock<isize> = OnceLock::new();

/// Before anything else that the program does: until a model is found and the screen
/// is open the user can have gone to their browser, and that is no terminal.
pub fn remember() {
    // Another program can have started it, with nobody who types.
    if stdin().is_terminal() || stdout().is_terminal() || stderr().is_terminal() {
        // SAFETY: it only reads which one it is.
        let front = unsafe { GetForegroundWindow() };
        let _ = BEGAN_IN.set(front.0 as isize);
    }
}

/// A console has a window. Windows Terminal draws one that is hidden, and owns it: so
/// it is asked each time, as that can begin after the program. Others hide it too, as
/// VS Code, JetBrains, Alacritty and WezTerm, and nobody tells whose it is: then it is
/// the window where the user wrote the name of this program.
pub fn window() -> Option<HWND> {
    // SAFETY: a plain read. Without a console it answers none.
    let console = whole(unsafe { GetConsoleWindow() });
    let began_in = BEGAN_IN.get().map(|window| probe::hwnd(*window));
    // SAFETY: a plain read. One that is none, or gone, is not visible.
    let is_visible = |window: &HWND| unsafe { IsWindowVisible(*window) }.as_bool();
    [Some(console), began_in].into_iter().flatten().find(is_visible)
}

/// Whether it is that one, or a part or a dialog of the same.
pub fn is_ours(window: HWND) -> bool {
    self::window().is_some_and(|ours| whole(ours) == whole(window))
}

/// The one that it belongs to in the end.
fn whole(window: HWND) -> HWND {
    // SAFETY: a plain read. None belongs to none.
    unsafe { GetAncestor(window, GA_ROOTOWNER) }
}
