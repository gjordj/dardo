//! What is listed of an app, and by which names: "press Save" looks there for what is
//! called so.

use std::thread;

use dardo_console::plan::PlannedEvent;
use dardo_console::privacy::{TargetBinding, element_table};
use dardo_protocol::brain::AxElement;
use dardo_windows::win::probe;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNOCANCEL, MessageBoxW, PostMessageW, WM_CLOSE,
};
use windows::core::w;

use crate::alone::Screen;
use crate::desktop::enabled;
use crate::opened::{Notepad, wait_for};

impl Screen {
    /// Waits until the app of this window has one of that kind and name in its list.
    fn lists(&mut self, window: HWND, kind: &str, name: &str) {
        let (pid, _) = probe::owner_of(window);
        let start_time = probe::start_time(pid).expect("its program");
        let app = TargetBinding { pid, start_time };
        wait_for(name, || {
            let all = self.backends.ax.tree(app, &self.picture).ok()?;
            let (rows, _) = element_table(&all, app, self.picture.frame);
            let is_it = |row: &AxElement| row.title.as_deref() == Some(name) && row.role == kind;
            rows.iter().any(is_it).then_some(())
        });
    }
}

/// Windows has "&Yes" for the button, and "Save" with the key beside it for the menu.
#[test]
fn a_button_and_a_menu_go_by_the_name_that_they_show() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let answered = thread::spawn(|| {
        let how = MB_YESNOCANCEL | MB_TOPMOST | MB_SETFOREGROUND;
        // SAFETY: a dialog of this test, until it is closed below.
        unsafe { MessageBoxW(None, w!("Keep the note?"), w!("dardo-dialog"), how) }
    });
    // SAFETY: a plain query.
    let dialog = wait_for("dialog", || {
        unsafe { FindWindowW(w!("#32770"), w!("dardo-dialog")) }.ok()
    });
    screen.lists(dialog, "button", "Yes");
    // SAFETY: closes the dialog of this test.
    unsafe { PostMessageW(Some(dialog), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    answered.join().unwrap();

    let notepad = Notepad::open();
    notepad.bring();
    screen.post(&[
        PlannedEvent::KeyDown { key: "option" },
        PlannedEvent::KeyDown { key: "f" },
        PlannedEvent::KeyUp { key: "f" },
        PlannedEvent::KeyUp { key: "option" },
    ]);
    screen.lists(probe::hwnd(notepad.window), "menuitem", "Save");
}
