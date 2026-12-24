//! The real program as somebody starts it, in the terminals that Windows has.

use std::fs::File;
use std::io::Read;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::{self, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use dardo_console::testing::Computer;
use dardo_windows::win;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
use windows::Win32::System::Console::{
    AllocConsole, CONSOLE_MODE, CTRL_C_EVENT, FreeConsole, GenerateConsoleCtrlEvent, GetConsoleMode,
    SetConsoleCtrlHandler, SetConsoleMode,
};
use windows::Win32::System::Pipes::{CreateNamedPipeW, PIPE_TYPE_BYTE};
use windows::core::{BOOL, HSTRING};

use crate::desktop::enabled;
use crate::home;
use crate::opened::{Fixture, Notepad, wait_for};

/// As in VS Code or Alacritty, whose console shows no window. Returns what they read.
fn run_in_a_hidden_console(replies: &[&str]) -> String {
    let home = home(replies);
    let folder = home.claude.ancestors().nth(3).expect("where they have their files");
    let mut console = Command::new("conhost.exe")
        .args(["--headless", "--width", "200", "--height", "50", "--"])
        .arg(env!("CARGO_BIN_EXE_dardo-windows"))
        .args(["--yes", "--decider", "local", "--max-width", "7680"])
        .args(["--seconds", "60", "--text", "try it"])
        .envs([("HOME", folder), ("USERPROFILE", folder)])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("a console");
    // Until the end: a terminal that is gone takes the program with it.
    let _keys = console.stdin.take();
    let mut told = vec![];
    let read = console.stdout.take().unwrap().read_to_end(&mut told);
    read.and_then(|_| console.wait()).expect("its end");
    String::from_utf8_lossy(&told).into()
}

#[test]
fn the_window_that_it_was_started_in_gets_no_click() {
    if !enabled() {
        return;
    }
    win::init().unwrap();
    let (notepad, fixture) = (Notepad::open(), Fixture::open());
    let presses = || {
        let told = run_in_a_hidden_console(&[&format!("click {}", Fixture::BUTTON), "done \"Pressed\""]);
        (fixture.said.recv_timeout(Duration::from_secs(1)).is_ok(), told)
    };
    notepad.bring();
    let (pressed, told) = presses();
    assert!(pressed, "{told}");
    fixture.bring();
    let (pressed, told) = presses();
    assert!(!pressed, "{told}");
}

/// On a screen that is none.
fn program(computer: &Computer, more: &[&str]) -> Command {
    let home = computer.home.path();
    let script = home.join("script");
    let mut program = Command::new(env!("CARGO_BIN_EXE_dardo-windows"));
    program
        .args(["--fake", "--decider", "local", "--provider", "fake:script"])
        .args(more)
        .envs([("HOME", home), ("USERPROFILE", home)])
        .env("DARDO_FAKE_SCRIPT_FILE", script);
    program
}

/// As the console of `cmd` has it: a click begins to select text.
const USUAL: CONSOLE_MODE = CONSOLE_MODE(0x1F7);
/// The same, but no program has asked for all of it yet.
const UNTOLD: CONSOLE_MODE = CONSOLE_MODE(0x17);
const QUICK_EDIT: u32 = 0x40;
const EXTENDED: u32 = 0x80;

/// A console for this process and what it starts, and Ctrl+C there ends only the
/// others.
pub fn console() -> File {
    unsafe extern "system" fn lives_on(_: u32) -> BOOL {
        BOOL(1)
    }
    // SAFETY: they take nothing but a function of ours.
    unsafe {
        // Only one at a time, and there may be none.
        let _ = FreeConsole();
        AllocConsole().unwrap();
        // Whoever started this may have said that Ctrl+C is for nobody below it.
        SetConsoleCtrlHandler(None, false).unwrap();
        SetConsoleCtrlHandler(Some(lives_on), true).unwrap();
    }
    File::options().read(true).write(true).open("CONIN$").unwrap()
}

fn mode(console: &File) -> CONSOLE_MODE {
    let mut mode = CONSOLE_MODE::default();
    // SAFETY: an open handle, and a mode that lives as long as the call.
    unsafe { GetConsoleMode(HANDLE(console.as_raw_handle()), &raw mut mode) }.unwrap();
    mode
}

#[test]
fn while_it_works_a_click_into_the_console_selects_nothing() {
    if !enabled() {
        return;
    }
    let console = console();
    let computer = Computer::new(&["done \"All set\""]);
    // Before its brain runs, and while that thinks.
    let [early, late] = [0, 1000].map(Duration::from_millis);
    for (before, ctrl_c) in [(USUAL, None), (USUAL, Some(early)), (USUAL, Some(late)), (UNTOLD, None)] {
        // SAFETY: an open handle, and a number.
        unsafe { SetConsoleMode(HANDLE(console.as_raw_handle()), before) }.unwrap();
        let mut started = program(&computer, &["--text", "try it"])
            // It thinks for so long.
            .env("DARDO_FAKE_TTFT_MS", "2000")
            .stdin(console.try_clone().unwrap())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        wait_for("console where a click selects nothing", || {
            (mode(&console).0 & (EXTENDED | QUICK_EDIT) == EXTENDED).then_some(())
        });
        if let Some(after) = ctrl_c {
            sleep(after);
            // SAFETY: two numbers. It is for all in this console.
            unsafe { GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0) }.unwrap();
        }
        let end = started.wait().unwrap();
        assert_eq!(end.success(), ctrl_c.is_none(), "{end}");
        assert_eq!(mode(&console), USUAL, "{before:?}, Ctrl+C after {ctrl_c:?}");
    }
}

/// The window of Git Bash hands a program what they type through a pipe, and by its
/// name all know it for a terminal.
#[test]
fn where_nobody_is_heard_it_says_how_to_start_it() {
    let name = format!(r"\\.\pipe\msys-{:016x}-pty0-from-master", process::id());
    // SAFETY: a name that ends with a zero, and numbers. The pipe is nobody else's.
    let _window = unsafe {
        let pipe = CreateNamedPipeW(
            &HSTRING::from(&name),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_BYTE,
            1,
            0,
            0,
            0,
            None,
        );
        OwnedHandle::from_raw_handle(pipe.0)
    };
    let typed = File::open(&name).unwrap();
    let computer = Computer::new(&["done \"All set\""]);
    let tells = |more: &[&str]| {
        let mut started = program(&computer, more)
            .stdin(typed.try_clone().unwrap())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait_for("end", || started.try_wait().unwrap());
        let told = started.wait_with_output().unwrap();
        [told.stdout, told.stderr].map(|words| String::from_utf8_lossy(&words).into_owned())
    };
    let how = "Dardo cannot read what you type in this window. Start it from Windows Terminal, or with: winpty dardo";
    let [told, error] = tells(&[]);
    assert_eq!((told.trim(), error.trim()), ("", &*format!("error: {how}")));
    let [told, _] = tells(&["--text", "try it"]);
    assert!(told.starts_with(how) && told.contains("All set"), "{told}");
}
