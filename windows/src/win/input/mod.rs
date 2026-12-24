//! Input: window messages in Background mode, `SendInput` in Drive mode. Both
//! check first that what they reach is the app that was chosen.

mod background;
mod drive;

use dardo_console::backend::Input;
use dardo_console::plan::PlannedEvent;
use dardo_console::privacy::TargetBinding;
use dardo_protocol::Mode;
use windows::Win32::Foundation::HWND;

use self::drive::Real;
use super::probe;
use crate::keys::Hands;

#[derive(Default)]
pub struct WinInput(Hands<Real>);

/// The window is the bound instance's (same pid, same start time).
fn owned_by(h: HWND, target: TargetBinding) -> bool {
    !h.0.is_null() && probe::pid_of(h) == target.pid && probe::start_time(target.pid) == Some(target.start_time)
}

impl Input for WinInput {
    fn post(&mut self, events: &[PlannedEvent], mode: Mode, target: Option<TargetBinding>) -> Result<(), String> {
        match mode {
            Mode::Background => background::send(events, target.ok_or("no_target_app")?),
            Mode::Drive => self.0.post(events, mode, target),
            Mode::DryRun | Mode::Guide => Err("bad_command: nothing is posted in this mode".into()),
        }
    }

    fn held(&self) -> Vec<String> {
        self.0.held()
    }

    fn release_all(&mut self) -> Result<Vec<String>, String> {
        self.0.release_all()
    }

    fn let_go(&mut self) -> Result<Vec<String>, String> {
        self.0.let_go()
    }
}
