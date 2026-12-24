//! The user's mouse and keyboard, through XTest. What goes out, and when, is
//! for the `hands`.

use std::thread;
use std::time::Duration;

use x11rb::connection::RequestConnection;
use x11rb::protocol::xinput::{DeviceType, XIDeviceInfo};
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{self, ConnectionExt as _, ModMask};
use x11rb::protocol::xtest::{self, ConnectionExt as _};
use x11rb::wrapper::ConnectionExt as _;

use super::manager::Manager;
use super::{X11, e, is_of_xtest};
use crate::hands::keyboard::{Keyboard, free_on_all};
use crate::hands::{Locks, Place, Server};
use crate::monitor::Touched;

/// The one that all keyboards are together.
const THE_KEYBOARD: u16 = 256;
const CAPS: ModMask = ModMask::LOCK;

/// Where somebody sits: the mouse, the keyboard and the windows.
pub struct Seat {
    pub(super) x: X11,
    /// The keyboard of XTest: what its keys type is what the apps get.
    keyboard: XIDeviceInfo,
    manager: Manager,
    touched: Touched,
    /// The window that the environment says Dardo runs in (`WINDOWID`).
    pub(super) terminal: Option<u32>,
}

impl Seat {
    pub fn new(x: X11, touched: Touched, terminal: Option<u32>) -> Result<Seat, String> {
        x.conn
            .extension_information(xtest::X11_EXTENSION_NAME)
            .map_err(e)?
            .ok_or("the X server lacks XTest")?;
        let version = x.conn.xkb_use_extension(1, 0).map_err(e)?;
        if !version.reply().map_err(e)?.supported {
            return Err("the X server lacks XKB".into());
        }
        let is_it = |device: &XIDeviceInfo| is_of_xtest(device) && is_a_keyboard(device);
        let keyboard = x.devices()?.into_iter().find(is_it);
        Ok(Seat {
            manager: Manager::of(&x)?,
            x,
            keyboard: keyboard.ok_or("the X server has no keyboard for XTest")?,
            touched,
            terminal,
        })
    }

    fn fake(&self, kind: u8, detail: u8, (x, y): Place) -> Result<(), String> {
        let sent = self.x.conn.xtest_fake_input(kind, detail, 0, self.x.root, x, y, 0);
        sent.map(drop).map_err(e)
    }
}

fn is_a_keyboard(device: &XIDeviceInfo) -> bool {
    [DeviceType::MASTER_KEYBOARD, DeviceType::SLAVE_KEYBOARD].contains(&device.type_)
}

impl Server for Seat {
    fn key(&mut self, key: u8, down: bool) -> Result<(), String> {
        let kind = match down {
            true => xproto::KEY_PRESS_EVENT,
            false => xproto::KEY_RELEASE_EVENT,
        };
        self.fake(kind, key, (0, 0))
    }

    fn button(&mut self, button: u8, down: bool) -> Result<(), String> {
        let kind = match down {
            true => xproto::BUTTON_PRESS_EVENT,
            false => xproto::BUTTON_RELEASE_EVENT,
        };
        self.fake(kind, button, (0, 0))
    }

    fn point_at(&mut self, place: Place) -> Result<(), String> {
        self.fake(xproto::MOTION_NOTIFY_EVENT, 0, place)
    }

    fn pointer(&mut self) -> Result<Place, String> {
        self.x.pointer()
    }

    fn keyboard(&mut self) -> Result<Keyboard, String> {
        self.x.keyboard(&self.keyboard)
    }

    fn free_keys(&mut self) -> Result<Vec<u8>, String> {
        let devices = self.x.devices()?;
        let keyboards = devices.iter().filter(|device| is_a_keyboard(device));
        let known: Vec<Keyboard> = keyboards.filter_map(|device| self.x.keyboard(device).ok()).collect();
        Ok(free_on_all(&known))
    }

    fn set_key(&mut self, key: u8, symbol: u32) -> Result<(), String> {
        // Twice: a letter that is there once types its small one without Shift.
        let set = self.x.conn.change_keyboard_mapping(1, key, 2, &[symbol, symbol]);
        set.map_err(e)?.check().map_err(e)
    }

    fn locks(&mut self) -> Result<Locks, String> {
        let state = self.x.conn.xkb_get_state(THE_KEYBOARD).map_err(e)?;
        let state = state.reply().map_err(e)?;
        Ok(Locks {
            layout: state.locked_group.into(),
            caps: state.locked_mods.contains(CAPS),
        })
    }

    fn set_locks(&mut self, Locks { layout, caps }: Locks) -> Result<(), String> {
        let (none, locked) = (ModMask::from(0u16), if caps { CAPS } else { ModMask::from(0u16) });
        let set = self.x.conn.xkb_latch_lock_state(
            THE_KEYBOARD,
            CAPS,
            locked,
            true,
            xkb::Group::from(layout),
            none,
            false,
            0,
        );
        set.map(drop).map_err(e)
    }

    fn modifiers_down(&mut self) -> Result<Vec<u8>, String> {
        let modifiers = self.x.conn.get_modifier_mapping().map_err(e)?;
        let modifiers = modifiers.reply().map_err(e)?.keycodes;
        let down = self.x.conn.query_keymap().map_err(e)?.reply().map_err(e)?.keys;
        let is_down = |key: &u8| down[usize::from(key / 8)] & (1 << (key % 8)) != 0;
        // Shift, Lock, Ctrl and the five others. A finger on Caps Lock is none.
        let rows = modifiers.chunks((modifiers.len() / 8).max(1)).enumerate();
        let keys = rows.filter(|(row, _)| *row != 1).flat_map(|(_, keys)| keys);
        Ok(keys.copied().filter(|key| *key != 0 && is_down(key)).collect())
    }

    fn user_did_something(&mut self) -> bool {
        self.touched.take()
    }

    fn rest(&mut self, time: Duration) -> Result<(), String> {
        self.x.conn.sync().map_err(e)?;
        thread::sleep(time);
        Ok(())
    }

    fn manager_is_through(&mut self) -> Result<(), String> {
        self.manager.is_through(&self.x)
    }
}
