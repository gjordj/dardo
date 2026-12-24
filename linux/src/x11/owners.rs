//! Whose the windows are, and which one gets the clicks and the keys.

use std::process;

use dardo_console::privacy::{ProcessProbe, TargetBinding};
use x11rb::NONE;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};

use super::{Seat, X11, e};
use crate::atspi::Shown;
use crate::hands::{Owners, Place};
use crate::proc::{self, ProcProbe};
use crate::whole_screen::Windows;
use crate::windows::without_shadow;

/// Instead of a window: `PointerRoot`, as it is without a window manager.
const WHERE_THE_POINTER_IS: u32 = 1;

impl X11 {
    fn top_at(&self, (x, y): Place) -> Result<Window, String> {
        let at = self.conn.translate_coordinates(self.root, self.root, x, y).map_err(e)?;
        Ok(at.reply().map_err(e)?.child)
    }

    fn front(&self) -> Result<Window, String> {
        let focus = self.conn.get_input_focus().map_err(e)?;
        match focus.reply().map_err(e)?.focus {
            NONE => Ok(NONE),
            WHERE_THE_POINTER_IS => self.top_at(self.pointer()?),
            // It can go away in the meantime.
            window => Ok(self.frame_of(window).unwrap_or(NONE)),
        }
    }

    fn shown(&self, frame: Window) -> Option<Shown> {
        let window = self.list().into_iter().find(|listed| listed.frame == frame)?;
        let pid = window.pid?;
        let start_time = ProcProbe.start_time(pid)?;
        let geometry = self.conn.get_geometry(frame).ok()?.reply().ok()?;
        let border = 2 * i32::from(geometry.border_width);
        let [w, h] = [geometry.width, geometry.height].map(|side| i32::from(side) + border);
        let shadow = self.prop32(window.id, self.atoms.shadow, AtomEnum::CARDINAL, 4);
        Some(Shown {
            owner: TargetBinding { pid, start_time },
            inside: without_shadow(window.rect, &shadow),
            whole: [geometry.x.into(), geometry.y.into(), w, h],
        })
    }
}

impl Windows for X11 {
    fn window_at(&mut self, [x, y]: [i32; 2]) -> Option<Shown> {
        let there = (i16::try_from(x).ok()?, i16::try_from(y).ok()?);
        self.shown(self.top_at(there).ok()?)
    }

    fn window_in_front(&mut self) -> Option<Shown> {
        self.shown(self.front().ok()?)
    }
}

impl Owners for Seat {
    fn window_at(&mut self, place: Place) -> Result<u32, String> {
        self.x.top_at(place)
    }

    fn window_in_front(&mut self) -> Result<u32, String> {
        self.x.front()
    }

    fn owner(&mut self, window: u32) -> Option<TargetBinding> {
        let pid = self.x.list().into_iter().find(|listed| listed.frame == window)?.pid?;
        let start_time = ProcProbe.start_time(pid)?;
        Some(TargetBinding { pid, start_time })
    }

    fn has_a_window(&mut self, pid: u32) -> bool {
        self.x.list().iter().any(|window| window.pid == Some(pid))
    }

    fn may_be_a_terminal(&mut self, window: u32) -> bool {
        self.owner(window)
            .is_none_or(|owner| proc::may_be_a_terminal(owner.pid))
    }

    fn started_by(&mut self) -> Option<Vec<u32>> {
        proc::started_by(process::id())
    }

    fn named(&mut self) -> Option<u32> {
        self.x.frame_of(self.terminal?)
    }
}
