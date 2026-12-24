//! Drive mode: SendInput, every record marked as the agent's own. When and what
//! is sent is decided in [`crate::keys::Hands`].

use std::thread;
use std::time::Duration;

use dardo_console::privacy::TargetBinding;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS,
    KEYBDINPUT, MOUSE_EVENT_FLAGS, MOUSEINPUT, SendInput, VIRTUAL_KEY, VkKeyScanExW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowThreadProcessId, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WindowFromPoint,
};

use super::owned_by;
use crate::keys::{Desktop, EXTRA_INFO, Record, VirtualScreen};
use crate::win::{monitor, probe, terminal};

fn input(r: &Record) -> Option<INPUT> {
    Some(match *r {
        Record::Mouse { dx, dy, data, flags } => INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: data as u32,
                    dwFlags: MOUSE_EVENT_FLAGS(flags),
                    time: 0,
                    dwExtraInfo: EXTRA_INFO,
                },
            },
        },
        Record::Key { vk, scan, flags } => INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: scan,
                    dwFlags: KEYBD_EVENT_FLAGS(flags),
                    time: 0,
                    dwExtraInfo: EXTRA_INFO,
                },
            },
        },
        Record::Sleep { .. } => return None,
    })
}

/// The computer that this program runs on.
#[derive(Default)]
pub(super) struct Real;

impl Desktop for Real {
    fn is_down(&self, vk: u16) -> bool {
        // SAFETY: only reads the state of a key.
        let state = unsafe { GetAsyncKeyState(vk.into()) };
        // Its highest bit.
        state < 0
    }

    fn front(&self) -> isize {
        // SAFETY: a plain read.
        unsafe { GetForegroundWindow() }.0 as isize
    }

    fn is_our_terminal(&self, window: isize) -> bool {
        terminal::is_ours(probe::hwnd(window))
    }

    fn pointer(&self) -> (f64, f64) {
        let mut at = POINT::default();
        // SAFETY: a plain read into a point of ours.
        let _ = unsafe { GetCursorPos(&mut at) };
        (at.x.into(), at.y.into())
    }

    fn window_at(&self, x: f64, y: f64) -> isize {
        let point = POINT {
            x: x.floor() as i32,
            y: y.floor() as i32,
        };
        // SAFETY: a plain query.
        unsafe { WindowFromPoint(point) }.0 as isize
    }

    fn is_of(&self, window: isize, target: TargetBinding) -> bool {
        owned_by(probe::hwnd(window), target)
    }

    fn above_us(&self, window: isize) -> Option<String> {
        probe::above_us(probe::pid_of(probe::hwnd(window)))
    }

    fn screen(&self) -> VirtualScreen {
        let sides = [
            SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
            SM_CXVIRTUALSCREEN,
            SM_CYVIRTUALSCREEN,
        ];
        // SAFETY: plain reads.
        sides.map(|side| unsafe { GetSystemMetrics(side) })
    }

    fn layout(&self, window: isize) -> isize {
        // SAFETY: plain reads. A window that is gone has the thread 0, and with that
        // the layout of this one.
        unsafe { GetKeyboardLayout(GetWindowThreadProcessId(probe::hwnd(window), None)) }.0 as isize
    }

    fn key_for(&self, c: char, layout: isize) -> Option<i16> {
        let mut units = [0u16; 2];
        // SAFETY: only looks it up in a layout that Windows gave.
        (c.encode_utf16(&mut units).len() == 1).then(|| unsafe { VkKeyScanExW(units[0], HKL(layout as *mut _)) })
    }

    fn user_input(&self) -> u64 {
        monitor::user_input_count()
    }

    fn send(&self, records: &[Record]) -> usize {
        let inputs: Vec<INPUT> = records.iter().filter_map(input).collect();
        if inputs.is_empty() {
            return records.len();
        }
        // SAFETY: a slice of fully initialized INPUT records.
        unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) as usize }
    }

    fn sleep(&self, ms: u64) {
        thread::sleep(Duration::from_millis(ms));
    }
}
