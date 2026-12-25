//! The mouse and the keyboard in Drive mode, which the user allowed in the
//! compositor's dialog. What goes out, and when, is for the `hands`.

use std::rc::Rc;
use std::thread;
use std::time::Duration;

use zbus::zvariant::ObjectPath;

use super::{Options, PortalSession};
use crate::hands::Remote;
use crate::input::Op;
use crate::keysyms::evdev_button;

/// The RemoteDesktop portal.
pub struct RemoteInput {
    session: Rc<PortalSession>,
}

impl RemoteInput {
    pub fn new(session: Rc<PortalSession>) -> Self {
        RemoteInput { session }
    }
}

impl Remote for RemoteInput {
    fn send(&mut self, op: &Op) -> Result<(), String> {
        let s = &self.session;
        let handle = ObjectPath::from(&s.handle);
        let options = Options::new();
        match *op {
            Op::Motion { x, y } => {
                let [left, top] = s.stream.position.unwrap_or([0, 0]).map(f64::from);
                let to = (&handle, options, s.stream.node, x - left, y - top);
                s.notify("NotifyPointerMotionAbsolute", &to)
            }
            Op::Button { button, press } => s.notify(
                "NotifyPointerButton",
                &(&handle, options, evdev_button(button), u32::from(press)),
            ),
            Op::Scroll { x_button, count } => {
                let axis: u32 = if x_button >= 6 { 1 } else { 0 };
                let steps = if x_button == 4 || x_button == 6 {
                    -(count as i32)
                } else {
                    count as i32
                };
                s.notify("NotifyPointerAxisDiscrete", &(&handle, options, axis, steps))
            }
            Op::Key { keysym, press } => s.notify(
                "NotifyKeyboardKeysym",
                &(&handle, options, keysym as i32, u32::from(press)),
            ),
            Op::Sleep { ms } => {
                thread::sleep(Duration::from_millis(ms));
                Ok(())
            }
        }
    }
}
