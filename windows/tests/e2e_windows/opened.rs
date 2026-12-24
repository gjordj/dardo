//! What the tests on a real desktop open there, in front of everything else and
//! beside each other: a window of our own, and Notepad.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use dardo_console::privacy::TargetBinding;
use dardo_windows::win;
use dardo_windows::win::probe;
use tempfile::TempDir;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, PostMessageW, SWP_SHOWWINDOW, SetWindowPos, WM_CLOSE, WM_COMMAND,
};

pub const NAME: &str = "dardo-fixture";

/// Whatever it is, it should be there soon.
pub fn wait_for<T>(what: &str, mut look: impl FnMut() -> Option<T>) -> T {
    let too_late = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(Instant::now() < too_late, "still no {what}");
        sleep(Duration::from_millis(20));
    }
}

/// `[left, top, width, height]` in pixels.
fn put_in_front(window: isize, [left, top, width, height]: [i32; 4]) {
    let window = probe::hwnd(window);
    // SAFETY: moves a window that a test opened.
    unsafe { SetWindowPos(window, Some(HWND_TOPMOST), left, top, width, height, SWP_SHOWWINDOW) }.unwrap();
}

/// It has the keyboard then, as after a click of the user.
pub fn bring(window: isize) {
    let mut desk = win::backends(None).unwrap().desk;
    desk.bring(window as u64);
    wait_for("window in front", || {
        (desk.windows()?.front == Some(window as u64)).then_some(())
    });
}

fn post(window: isize, message: u32, what: usize) -> windows::core::Result<()> {
    // SAFETY: two numbers, for a window that a test opened.
    unsafe { PostMessageW(Some(probe::hwnd(window)), message, WPARAM(what), LPARAM(0)) }
}

/// Our window: a name, a password and a button.
pub struct Fixture {
    process: Child,
    window: isize,
    pub said: Receiver<String>,
    pub target: TargetBinding,
}

impl Fixture {
    /// Where the middle of its field and of its button is.
    pub const FIELD: &str = "371 146";
    pub const BUTTON: &str = "291 248";
    pub const SIZE: [i32; 2] = [440, 200];

    pub fn open() -> Fixture {
        let mut process = Command::new(env!("CARGO_BIN_EXE_dardo-fixture"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the window's program");
        let out = process.stdout.take().unwrap();
        let (tell, said) = channel();
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if tell.send(line).is_err() {
                    break;
                }
            }
        });
        let ready = said.recv_timeout(Duration::from_secs(10)).expect("a window");
        assert_eq!(ready, format!("ready pid={}", process.id()));
        let target = wait_for("target", || win::find_target(NAME).ok());
        assert_eq!(target.pid, process.id());
        let window = wait_for("window", || {
            let mut all = probe::windows().into_iter();
            all.find(|(_, window)| window.owner == target).map(|(window, _)| window)
        });
        let fixture = Fixture {
            process,
            window,
            said,
            target,
        };
        fixture.put_at([120, 120]);
        fixture
    }

    /// Its left and its upper side.
    pub fn put_at(&self, [left, top]: [i32; 2]) {
        let [width, height] = Fixture::SIZE;
        put_in_front(self.window, [left, top, width, height]);
    }

    pub fn bring(&self) {
        bring(self.window);
    }

    /// What is in its field: it says so whenever its button is pressed.
    pub fn name(&self) -> String {
        const BUTTON_ID: usize = 3;
        post(self.window, WM_COMMAND, BUTTON_ID).unwrap();
        let said = self.said.recv_timeout(Duration::from_secs(5)).expect("what is in it");
        said.strip_prefix("pressed name=").expect(&said).into()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The Notepad of this Windows, with a file of the test's own.
pub struct Notepad {
    /// The one of Windows 11 only hands the file to another one and ends.
    process: Child,
    pub window: isize,
    file: PathBuf,
    _folder: TempDir,
}

impl Notepad {
    /// Somewhere in its text.
    pub const TEXT: &str = "800 350";

    pub fn open() -> Notepad {
        const FILE: &str = "dardo-e2e.txt";
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(FILE);
        fs::write(&file, "").unwrap();
        let process = Command::new("notepad.exe").arg(&file).spawn().expect("Notepad");
        let window = wait_for("Notepad", || {
            let mut all = probe::raw_windows().into_iter().map(|window| window.hwnd);
            all.find(|window| probe::title(*window).contains(FILE))
        });
        put_in_front(window, [600, 100, 400, 500]);
        Notepad {
            process,
            window,
            file,
            _folder: folder,
        }
    }

    pub fn bring(&self) {
        bring(self.window);
    }

    pub fn saved(&self) -> String {
        wait_for("text in the file", || {
            fs::read_to_string(&self.file).ok().filter(|text| !text.is_empty())
        })
    }
}

impl Drop for Notepad {
    fn drop(&mut self) {
        let _ = post(self.window, WM_CLOSE, 0);
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
