//! The window manager, which gets a click before the app does: it brings the
//! window to the front and then lets the click through. The keys after the
//! click do not wait for that. While it is busy, as after each change of the
//! keyboard, when it reads all of its shortcuts anew, they come first.

use std::thread;
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, Window, WindowClass,
};
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT};

use super::{X11, e};

/// One that takes longer hangs, and then the keys wait no more.
const ANSWERS_WITHIN: Duration = Duration::from_secs(1);
const LOOKS_AGAIN: Duration = Duration::from_millis(5);

/// It takes one thing after the other. So once it has answered a question, all
/// that came before is done. The question is one that every window may ask
/// before it opens: how wide its frame would be.
pub struct Manager {
    /// Never on the screen.
    window: Window,
    supported: u32,
    question: u32,
    answer: u32,
}

impl Manager {
    pub fn of(x: &X11) -> Result<Manager, String> {
        let window = x.conn.generate_id().map_err(e)?;
        let sent = x.conn.create_window(
            COPY_DEPTH_FROM_PARENT,
            window,
            x.root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        );
        sent.map(drop).map_err(e)?;
        Ok(Manager {
            window,
            supported: x.atom("_NET_SUPPORTED")?,
            question: x.atom("_NET_REQUEST_FRAME_EXTENTS")?,
            answer: x.atom("_NET_FRAME_EXTENTS")?,
        })
    }

    /// Does not wait where there is none, or one that does not know the question.
    pub fn is_through(&self, x: &X11) -> Result<(), String> {
        let known = x.prop32(x.root, self.supported, AtomEnum::ATOM, 1024);
        if !known.contains(&self.question) {
            return Ok(());
        }
        x.conn.delete_property(self.window, self.answer).map_err(e)?;
        let question = ClientMessageEvent::new(32, self.window, self.question, [0_u32; 5]);
        let to_it = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        x.conn.send_event(false, x.root, to_it, question).map_err(e)?;
        let too_late = Instant::now() + ANSWERS_WITHIN;
        while x.prop32(self.window, self.answer, AtomEnum::CARDINAL, 4).is_empty() && Instant::now() < too_late {
            thread::sleep(LOOKS_AGAIN);
        }
        Ok(())
    }
}
