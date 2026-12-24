//! One element told alone on a real desktop: what a click there would press,
//! and what has the keys.

use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use dardo_console::backend::Backends;
use dardo_console::plan::{Button, Mapping, PlannedEvent};
use dardo_console::privacy::AxNode;
use dardo_protocol::Mode;
use dardo_windows::win;
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, ES_MULTILINE, FindWindowW, GetDlgItem, GetMessageW,
    GetWindowRect, IDOK, MB_OKCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MSG, MessageBoxW, PostMessageW, TranslateMessage,
    WINDOW_STYLE, WM_CLOSE, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

use crate::desktop::{SECRET, enabled};
use crate::opened::{Fixture, bring, wait_for};

/// In the window of the test: the middle of its fields and of its button, and
/// of a text that takes no click.
const FIELD: [f64; 2] = [371.0, 146.0];
const PASSWORD: [f64; 2] = [371.0, 186.0];
const BUTTON: [f64; 2] = [291.0, 248.0];
const TEXT: [f64; 2] = [173.0, 147.0];

/// The main display, in a picture of half its size. Places are its own pixels.
pub struct Screen {
    pub backends: Backends,
    pub picture: Mapping,
}

impl Screen {
    pub fn open() -> Screen {
        win::init().unwrap();
        let backends = win::backends(None).unwrap();
        let region = backends.capture.displays()[0];
        let frame = [region[2], region[3]].map(|side| (side / 2.0) as u32);
        let picture = Mapping { region, frame };
        Screen { backends, picture }
    }

    pub fn at(&mut self, place: [f64; 2]) -> Option<AxNode> {
        let place = place.map(|side| side / 2.0);
        self.backends.ax.at(place, &self.picture).unwrap()
    }

    pub fn focus(&mut self) -> Option<AxNode> {
        self.backends.ax.focus(&self.picture).unwrap()
    }

    pub fn post(&mut self, events: &[PlannedEvent]) {
        self.backends.input.post(events, Mode::Drive, None).unwrap();
    }

    pub fn click(&mut self, [x, y]: [f64; 2]) {
        let button = Button::Left;
        self.post(&[
            PlannedEvent::MouseMove { x, y },
            PlannedEvent::MouseDown { button },
            PlannedEvent::MouseUp { button },
        ]);
    }
}

#[test]
fn a_click_is_told_by_what_it_would_press() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let _fixture = Fixture::open();
    let button = wait_for("button", || screen.at(BUTTON));
    assert_eq!((&*button.role, button.title.as_deref()), ("button", Some("Press me")));
    // Half of 221, 231, 140 and 34.
    assert_eq!(button.rect, [111, 116, 70, 17]);
    assert_eq!((button.enabled, button.in_dialog), (true, None));

    assert_eq!(screen.at(TEXT), None);
    let password = wait_for("password", || screen.at(PASSWORD));
    assert!(password.secure && password.value.is_none(), "{password:?}");
    assert!(!format!("{password:?}").contains(SECRET), "{password:?}");
}

#[test]
fn what_has_the_keys_is_told_without_what_is_written_there() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let _fixture = Fixture::open();
    screen.click(FIELD);
    screen.post(&[PlannedEvent::Unicode { text: "trains".into() }]);
    let is_plain = |node: &AxNode| node.role == "field" && !node.secure;
    let field = wait_for("field with the keys", || screen.focus().filter(is_plain));
    assert!(!format!("{field:?}").contains("trains"), "{field:?}");

    screen.click(PASSWORD);
    let password = wait_for("password with the keys", || screen.focus().filter(|node| node.secure));
    assert!(!format!("{password:?}").contains(SECRET), "{password:?}");
}

/// As WordPad has it, and the Notepad of Windows 11.
#[test]
fn a_rich_text_says_that_a_text_goes_into_it() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let (tell, opened) = channel();
    thread::spawn(move || {
        let style = WS_POPUP | WS_VISIBLE | WINDOW_STYLE(ES_MULTILINE as u32);
        // SAFETY: a window of this thread, which looks at its messages until the test ends.
        unsafe {
            LoadLibraryW(w!("Msftedit.dll")).unwrap();
            let (class, text) = (w!("RICHEDIT50W"), w!("Trains"));
            CreateWindowExW(
                WS_EX_TOPMOST,
                class,
                text,
                style,
                600,
                500,
                300,
                100,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            tell.send(()).unwrap();
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    });
    opened.recv().unwrap();
    let place = [700.0, 530.0];
    screen.click(place);
    let is_there = |node: &AxNode| node.role == "document";
    let keys = wait_for("text with the keys", || screen.focus().filter(is_there));
    assert_eq!(keys.takes_text, Some(true), "{keys:?}");
    assert_eq!(screen.at(place), Some(keys));
}

#[test]
fn the_ok_of_a_dialog_is_told_with_what_it_asks() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let answered = thread::spawn(|| {
        let how = MB_OKCANCEL | MB_TOPMOST | MB_SETFOREGROUND;
        // SAFETY: a dialog of this test, until it is closed below.
        unsafe { MessageBoxW(None, w!("This cannot be undone."), w!("Delete the note?"), how) }
    });
    // SAFETY: a plain query.
    let dialog = wait_for("dialog", || {
        unsafe { FindWindowW(w!("#32770"), w!("Delete the note?")) }.ok()
    });
    // Once somebody has clicked, Windows leaves what another program opens behind.
    bring(dialog.0 as isize);
    let ok = wait_for("OK", || {
        let mut area = RECT::default();
        // SAFETY: plain queries. The rectangle outlives them.
        unsafe { GetWindowRect(GetDlgItem(Some(dialog), IDOK.0).ok()?, &mut area) }.ok()?;
        let middle = [area.left + area.right, area.top + area.bottom].map(|both| f64::from(both / 2));
        screen.at(middle).filter(|node| node.title.as_deref() == Some("OK"))
    });
    assert_eq!(ok.role, "button");
    assert_eq!(ok.in_dialog.as_deref(), Some("Delete the note? This cannot be undone."));
    // SAFETY: closes the dialog of this test.
    unsafe { PostMessageW(Some(dialog), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    answered.join().unwrap();
}

#[test]
fn nobody_waits_for_an_app_that_hangs() {
    if !enabled() {
        return;
    }
    let mut screen = Screen::open();
    let (tell, hangs) = channel();
    let (end, ends) = channel::<()>();
    let app = thread::spawn(move || {
        let (class, name, style) = (w!("BUTTON"), w!("Delete"), WS_POPUP | WS_VISIBLE);
        // SAFETY: a window of this thread, which looks at none of its messages.
        unsafe {
            let window = CreateWindowExW(
                WS_EX_TOPMOST,
                class,
                name,
                style,
                600,
                500,
                200,
                60,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            tell.send(()).unwrap();
            let _ = ends.recv();
            DestroyWindow(window).unwrap();
        }
    });
    hangs.recv().unwrap();
    let asked = Instant::now();
    assert_eq!(screen.at([700.0, 530.0]), None);
    let waited = asked.elapsed();
    assert!(waited < Duration::from_secs(1), "{waited:?}");
    drop(end);
    app.join().unwrap();
}
