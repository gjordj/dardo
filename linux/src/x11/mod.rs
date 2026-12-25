//! X11 (Linux only): one connection, and what it says of windows, monitors,
//! keys and pixels. What sees, acts and listens has a file of its own.
//!
//! Of the tests only the end-to-end one runs this: `linux/scripts/e2e.sh`, on
//! a virtual X server.

mod capture;
mod input;
mod manager;
mod monitor;
mod owners;

use std::collections::HashSet;

use dardo_console::privacy::{ProcessProbe, TargetBinding};
use dardo_picture::Picture;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _};
use x11rb::protocol::xinput::{ConnectionExt as _, XIDeviceInfo};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, ImageFormat, ImageOrder, MapState, Window};
use x11rb::rust_connection::RustConnection;

pub use self::capture::X11Capture;
pub use self::input::Seat;
pub use self::monitor::start_monitor;
use crate::hands::keyboard::Keyboard;
use crate::monitor::is_xtest_device;
use crate::pixels::{PixelFormat, x11_stride};
use crate::target::Candidate;
use crate::windows::X11Window;

fn e<E: std::fmt::Display>(err: E) -> String {
    format!("x11: {err}")
}

fn atom(conn: &RustConnection, name: &str) -> Result<u32, String> {
    let atom = conn.intern_atom(false, name.as_bytes()).map_err(e)?;
    Ok(atom.reply().map_err(e)?.atom)
}

fn is_of_xtest(device: &XIDeviceInfo) -> bool {
    is_xtest_device(&String::from_utf8_lossy(&device.name))
}

struct Atoms {
    client_list_stacking: u32,
    client_list: u32,
    wm_pid: u32,
    wm_state: u32,
    wm_state_hidden: u32,
    /// The selection a compositor owns.
    compositor: u32,
    /// The shadow that an app draws around its window.
    shadow: u32,
}

/// One X connection with what every backend needs from it.
pub struct X11 {
    conn: RustConnection,
    screen: usize,
    root: Window,
    atoms: Atoms,
}

impl X11 {
    pub fn connect() -> Result<X11, String> {
        let (conn, screen) = RustConnection::connect(None).map_err(e)?;
        let root = conn.setup().roots[screen].root;
        let atoms = Atoms {
            client_list_stacking: atom(&conn, "_NET_CLIENT_LIST_STACKING")?,
            client_list: atom(&conn, "_NET_CLIENT_LIST")?,
            wm_pid: atom(&conn, "_NET_WM_PID")?,
            wm_state: atom(&conn, "_NET_WM_STATE")?,
            wm_state_hidden: atom(&conn, "_NET_WM_STATE_HIDDEN")?,
            compositor: atom(&conn, &format!("_NET_WM_CM_S{screen}"))?,
            shadow: atom(&conn, "_GTK_FRAME_EXTENTS")?,
        };
        Ok(X11 {
            conn,
            screen,
            root,
            atoms,
        })
    }

    fn atom(&self, name: &str) -> Result<u32, String> {
        atom(&self.conn, name)
    }

    fn prop32(&self, w: Window, prop: u32, kind: impl Into<u32>, max: u32) -> Vec<u32> {
        self.conn
            .get_property(false, w, prop, kind.into(), 0, max)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default()
    }

    /// Top-level ancestor (child of the root) of `w`.
    fn frame_of(&self, mut w: Window) -> Option<Window> {
        for _ in 0..32 {
            let tree = self.conn.query_tree(w).ok()?.reply().ok()?;
            if tree.parent == self.root || tree.parent == x11rb::NONE {
                return Some(w);
            }
            w = tree.parent;
        }
        None
    }

    /// Whose a window is. The server knows it; what the window says of itself
    /// counts for less, since an app in a sandbox (Flatpak) says a number that
    /// is another program's outside.
    fn pid(&self, id: Window) -> Option<u32> {
        let asked = [ClientIdSpec {
            client: id,
            mask: ClientIdMask::LOCAL_CLIENT_PID,
        }];
        let told = self.conn.res_query_client_ids(&asked).ok().and_then(|c| c.reply().ok());
        let known = told.and_then(|reply| reply.ids.first()?.value.first().copied());
        let said = || {
            self.prop32(id, self.atoms.wm_pid, AtomEnum::CARDINAL, 1)
                .first()
                .copied()
        };
        known.or_else(said).filter(|pid| *pid != 0)
    }

    fn describe(&self, id: Window) -> Option<X11Window> {
        let attrs = self.conn.get_window_attributes(id).ok()?.reply().ok()?;
        let geo = self.conn.get_geometry(id).ok()?.reply().ok()?;
        let at = self
            .conn
            .translate_coordinates(id, self.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        let frame = self.frame_of(id)?;
        let offset = if frame == id {
            [0, 0]
        } else {
            let o = self.conn.translate_coordinates(id, frame, 0, 0).ok()?.reply().ok()?;
            [o.dst_x as i32, o.dst_y as i32]
        };
        let pid = self.pid(id);
        let hidden = self
            .prop32(id, self.atoms.wm_state, AtomEnum::ATOM, 64)
            .contains(&self.atoms.wm_state_hidden);
        Some(X11Window {
            id,
            frame,
            pid,
            rect: [at.dst_x as i32, at.dst_y as i32, geo.width as i32, geo.height as i32],
            offset,
            viewable: attrs.map_state == MapState::VIEWABLE,
            hidden,
        })
    }

    /// Managed windows bottom to top (`_NET_CLIENT_LIST_STACKING`, else
    /// `_NET_CLIENT_LIST`), plus override-redirect top-levels (menus,
    /// tooltips) that carry a pid. Without a window manager: the root's
    /// mapped children that carry a pid.
    pub fn list(&self) -> Vec<X11Window> {
        let mut ids = self.prop32(self.root, self.atoms.client_list_stacking, AtomEnum::WINDOW, 4096);
        if ids.is_empty() {
            ids = self.prop32(self.root, self.atoms.client_list, AtomEnum::WINDOW, 4096);
        }
        let managed = !ids.is_empty();
        let children = self
            .conn
            .query_tree(self.root)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|t| t.children)
            .unwrap_or_default();
        let mut seen: HashSet<Window> = ids.iter().copied().collect();
        for c in children {
            if seen.contains(&c) {
                continue;
            }
            let extra = if managed {
                self.conn
                    .get_window_attributes(c)
                    .ok()
                    .and_then(|a| a.reply().ok())
                    .is_some_and(|a| a.override_redirect)
            } else {
                true
            };
            if extra {
                ids.push(c);
                seen.insert(c);
            }
        }
        ids.into_iter()
            .filter_map(|id| self.describe(id))
            .filter(|w| w.pid.is_some())
            .collect()
    }

    /// Monitors from RandR, primary first; the whole screen without RandR.
    pub fn monitors(&self) -> Vec<[f64; 4]> {
        let mut out: Vec<(bool, [f64; 4])> = self
            .conn
            .randr_get_monitors(self.root, true)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| {
                r.monitors
                    .iter()
                    .map(|m| (m.primary, [m.x as f64, m.y as f64, m.width as f64, m.height as f64]))
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by_key(|(primary, _)| !*primary);
        if out.is_empty() {
            let s = &self.conn.setup().roots[self.screen];
            out.push((true, [0.0, 0.0, s.width_in_pixels as f64, s.height_in_pixels as f64]));
        }
        out.into_iter().map(|(_, r)| r).collect()
    }

    fn format(&self, depth: u8, visual: u32) -> Result<PixelFormat, String> {
        let setup = self.conn.setup();
        let pf = setup
            .pixmap_formats
            .iter()
            .find(|f| f.depth == depth)
            .ok_or("no pixmap format for the depth")?;
        let v = setup
            .roots
            .iter()
            .flat_map(|s| s.allowed_depths.iter())
            .flat_map(|d| d.visuals.iter())
            .find(|v| v.visual_id == visual)
            .ok_or("unknown visual")?;
        Ok(PixelFormat {
            bits_per_pixel: pf.bits_per_pixel,
            red_mask: v.red_mask,
            green_mask: v.green_mask,
            blue_mask: v.blue_mask,
            lsb_first: setup.image_byte_order == ImageOrder::LSB_FIRST,
        })
    }

    fn scanline_pad(&self, depth: u8) -> u8 {
        self.conn
            .setup()
            .pixmap_formats
            .iter()
            .find(|f| f.depth == depth)
            .map(|f| f.scanline_pad)
            .unwrap_or(32)
    }

    /// One rectangle of a drawable.
    fn image(&self, drawable: u32, visual: u32, x: i16, y: i16, w: u16, h: u16) -> Result<Picture, String> {
        let r = self
            .conn
            .get_image(ImageFormat::Z_PIXMAP, drawable, x, y, w, h, !0)
            .map_err(e)?
            .reply()
            .map_err(e)?;
        let visual = if r.visual != x11rb::NONE { r.visual } else { visual };
        let f = self.format(r.depth, visual)?;
        let stride = x11_stride(w as u32, f.bits_per_pixel, self.scanline_pad(r.depth));
        f.read([w.into(), h.into()], stride, &r.data)
    }

    /// Every mouse and keyboard, and those of XTest.
    fn devices(&self) -> Result<Vec<XIDeviceInfo>, String> {
        let version = self.conn.xinput_xi_query_version(2, 2).map_err(e)?;
        if version.reply().map_err(e)?.major_version < 2 {
            return Err("the X server lacks XInput 2".into());
        }
        const ALL: u16 = 0;
        let devices = self.conn.xinput_xi_query_device(ALL).map_err(e)?;
        Ok(devices.reply().map_err(e)?.infos)
    }

    /// What the keys of a device type. An error: it has none.
    fn keyboard(&self, device: &XIDeviceInfo) -> Result<Keyboard, String> {
        let id = u8::try_from(device.deviceid).map_err(e)?;
        let (first, last) = (self.conn.setup().min_keycode, self.conn.setup().max_keycode);
        let keys = self
            .conn
            .xinput_get_device_key_mapping(id, first, last - first + 1)
            .map_err(e)?
            .reply()
            .map_err(e)?;
        Ok(Keyboard {
            first,
            width: keys.keysyms_per_keycode.into(),
            symbols: keys.keysyms,
        })
    }

    /// The pointer position in root coordinates.
    pub fn pointer(&self) -> Result<(i16, i16), String> {
        let p = self.conn.query_pointer(self.root).map_err(e)?.reply().map_err(e)?;
        Ok((p.root_x, p.root_y))
    }

    /// Candidates for `--private`: every process that owns a window, by
    /// /proc name, executable and WM_CLASS.
    pub fn candidates(&self, probe: &dyn ProcessProbe) -> Vec<Candidate> {
        let mut out = Vec::new();
        for w in self.list() {
            let Some(pid) = w.pid else { continue };
            let Some(start_time) = probe.start_time(pid) else {
                continue;
            };
            let mut names = crate::proc::names(pid);
            let class = self
                .conn
                .get_property(false, w.id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)
                .ok()
                .and_then(|c| c.reply().ok())
                .map(|r| r.value)
                .unwrap_or_default();
            names.extend(
                class
                    .split(|b| *b == 0)
                    .filter(|s| !s.is_empty())
                    .map(|s| String::from_utf8_lossy(s).into_owned()),
            );
            out.push(Candidate {
                binding: TargetBinding { pid, start_time },
                names,
            });
        }
        out
    }
}
