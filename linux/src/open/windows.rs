//! The windows on an X11 desktop, as its window manager tells them to every
//! program (Extended Window Manager Hints).

use std::{env, process};

use dardo_console::backend::{Window, Windows};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask};
use x11rb::rust_connection::RustConnection;

use super::{LinuxDesk, Stands};
use crate::display::DisplayServer;
use crate::hands::window_of_the_terminal;
use crate::proc;
use crate::x11::X11;

/// To bring a window forward as a pager does, and not as an app that wants to
/// be seen: that one is not always heard.
const AS_A_PAGER: u32 = 2;

/// Wayland tells no program of the windows.
pub fn desk(server: DisplayServer) -> Result<LinuxDesk, String> {
    let stands: Option<Box<dyn Stands>> = match server {
        DisplayServer::X11 => Some(Box::new(X11Windows::connect()?)),
        DisplayServer::Wayland => None,
    };
    Ok(LinuxDesk::new(&|name| env::var(name).ok(), stands))
}

struct X11Windows {
    /// It knows whose they are.
    x: X11,
    conn: RustConnection,
    root: u32,
    supported: u32,
    active: u32,
    list: u32,
    state: u32,
    skips_taskbar: u32,
    name: u32,
    utf8: u32,
}

impl X11Windows {
    fn connect() -> Result<X11Windows, String> {
        let (conn, screen) = RustConnection::connect(None).map_err(|why| format!("x11: {why}"))?;
        let root = conn.setup().roots[screen].root;
        let atom = |name: &str| {
            let asked = conn
                .intern_atom(false, name.as_bytes())
                .map_err(|why| format!("x11: {why}"))?;
            Ok::<u32, String>(asked.reply().map_err(|why| format!("x11: {why}"))?.atom)
        };
        let [supported, active, list, state, skips_taskbar, name, utf8] = [
            atom("_NET_SUPPORTED")?,
            atom("_NET_ACTIVE_WINDOW")?,
            atom("_NET_CLIENT_LIST_STACKING")?,
            atom("_NET_WM_STATE")?,
            atom("_NET_WM_STATE_SKIP_TASKBAR")?,
            atom("_NET_WM_NAME")?,
            atom("UTF8_STRING")?,
        ];
        Ok(X11Windows {
            x: X11::connect()?,
            conn,
            root,
            supported,
            active,
            list,
            state,
            skips_taskbar,
            name,
            utf8,
        })
    }

    fn window(&self, id: u32) -> Window {
        let class = self.bytes(id, AtomEnum::WM_CLASS.into(), AtomEnum::STRING.into());
        let names = class.split(|byte| *byte == 0).filter(|name| !name.is_empty());
        let mut title = self.bytes(id, self.name, self.utf8);
        if title.is_empty() {
            title = self.bytes(id, AtomEnum::WM_NAME.into(), AtomEnum::ANY.into());
        }
        Window {
            id: id.into(),
            program: names.map(|name| String::from_utf8_lossy(name).into_owned()).collect(),
            title: String::from_utf8_lossy(&title).into_owned(),
        }
    }

    /// The topmost first.
    fn all(&self) -> impl Iterator<Item = u32> {
        self.numbers(self.root, self.list, AtomEnum::WINDOW).into_iter().rev()
    }

    fn numbers(&self, of: u32, what: u32, kind: AtomEnum) -> Vec<u32> {
        let asked = self.conn.get_property(false, of, what, kind, 0, 4096).ok();
        let told = asked.and_then(|asked| asked.reply().ok());
        told.and_then(|told| told.value32().map(Iterator::collect))
            .unwrap_or_default()
    }

    fn bytes(&self, of: u32, what: u32, kind: u32) -> Vec<u8> {
        let asked = self.conn.get_property(false, of, what, kind, 0, 1024).ok();
        asked
            .and_then(|asked| asked.reply().ok())
            .map(|told| told.value)
            .unwrap_or_default()
    }
}

impl Stands for X11Windows {
    /// `None`: no window manager, or one that does not say which is in front.
    fn windows(&self) -> Option<Windows> {
        if !self
            .numbers(self.root, self.supported, AtomEnum::ATOM)
            .contains(&self.active)
        {
            return None;
        }
        let front = self.numbers(self.root, self.active, AtomEnum::WINDOW).first().copied();
        let stands = |id: &u32| {
            !self
                .numbers(*id, self.state, AtomEnum::ATOM)
                .contains(&self.skips_taskbar)
        };
        Some(Windows {
            front: front.filter(|id| *id != x11rb::NONE).map(u64::from),
            all: self.all().filter(stands).map(|id| self.window(id)).collect(),
        })
    }

    fn terminal(&self) -> Option<u64> {
        let above = proc::started_by(process::id())?;
        let known = self.x.list();
        let program = |id: u32| known.iter().find(|window| window.id == id)?.pid;
        let windows: Vec<(u32, u32)> = self.all().filter_map(|id| Some((id, program(id)?))).collect();
        let named = env::var("WINDOWID").ok().and_then(|id| id.parse().ok());
        window_of_the_terminal(&windows, &above, named).map(u64::from)
    }

    fn bring(&self, window: u64) {
        let Ok(window) = u32::try_from(window) else {
            return;
        };
        let asks = ClientMessageEvent::new(32, window, self.active, [AS_A_PAGER, x11rb::CURRENT_TIME, 0, 0, 0]);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        // Whether it came is seen afterwards.
        let _ = self.conn.send_event(false, self.root, mask, asks);
        let _ = self.conn.flush();
    }
}
