//! What the user does with their own mouse and keyboard, through XInput 2.

use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{self, ConnectionExt as _};

use super::{X11, e, is_of_xtest};
use crate::keysyms;
use crate::monitor::{Signal, Touched, from_raw};

/// Start the XInput2 raw-event monitor on its own connection and thread.
/// `drives`: what comes through XTest is Dardo's own.
pub fn start_monitor(tx: Sender<Signal>, touched: Touched, drives: bool) -> Result<(), String> {
    let x = X11::connect()?;
    let devices = x.devices()?;
    let keyboards = devices.iter().filter_map(|device| x.keyboard(device).ok());
    let strokes = keyboards.flat_map(|keyboard| keyboard.strokes(keysyms::ESCAPE));
    let escape: Vec<u32> = strokes.map(|stroke| stroke.key.into()).collect();
    if escape.is_empty() {
        return Err("no keyboard here has the key Esc".into());
    }
    let xtest = devices.iter().filter(|device| drives && is_of_xtest(device));
    let own: Vec<u16> = xtest.map(|device| device.deviceid).collect();
    let mask = xinput::XIEventMask::RAW_KEY_PRESS
        | xinput::XIEventMask::RAW_KEY_RELEASE
        | xinput::XIEventMask::RAW_BUTTON_PRESS
        | xinput::XIEventMask::RAW_BUTTON_RELEASE
        | xinput::XIEventMask::RAW_MOTION;
    // Raw events are selected on the root for all master devices (id 1).
    x.conn
        .xinput_xi_select_events(
            x.root,
            &[xinput::EventMask {
                deviceid: 1,
                mask: vec![mask],
            }],
        )
        .map_err(e)?
        .check()
        .map_err(e)?;
    thread::Builder::new()
        .name("dardo-xi2-monitor".into())
        .spawn(move || {
            let start = Instant::now();
            loop {
                let Ok(event) = x.conn.wait_for_event() else { return };
                let t = start.elapsed().as_secs_f64();
                let raw = match event {
                    Event::XinputRawKeyPress(r) | Event::XinputRawKeyRelease(r) => {
                        Some((r.event_type, r.detail, r.sourceid))
                    }
                    Event::XinputRawButtonPress(r) | Event::XinputRawButtonRelease(r) | Event::XinputRawMotion(r) => {
                        Some((r.event_type, r.detail, r.sourceid))
                    }
                    _ => None,
                };
                let user = raw.and_then(|(kind, detail, source)| from_raw(kind, detail, source, &escape, &own, t));
                if let Some(user) = user {
                    touched.note(&user);
                    if tx.send(Signal::User(user)).is_err() {
                        return; // the session ended
                    }
                }
            }
        })
        .map_err(|err| format!("monitor thread: {err}"))?;
    Ok(())
}
