//! What the user does with the mouse and the keyboard, watched without
//! taking it away from the other apps.
//!
//! X11: XInput2 raw events on the root window (every key, button and motion,
//! whatever window has focus). In Drive mode Dardo posts through XTest, so what
//! comes from there is its own: it carries `EVENT_TAG` and the arbiter ignores
//! it. In any other mode it is a user who sits elsewhere (x11vnc and the like).
//!
//! Wayland: a client can not see global keys. The GlobalShortcuts portal
//! binds a stop shortcut the user confirms in the compositor; any activation
//! stops everything at once.
//!
//! The OS side runs on its own thread and sends here through a channel.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::Instant;

use dardo_console::safety::{EVENT_TAG, UserEvent, UserEventKind};
use dardo_console::session::{UNSEEN, UserMonitor};
use dardo_protocol::Mode;

/// XInput2 raw event types (XI2.h).
pub const XI_RAW_KEY_PRESS: u16 = 13;
pub const XI_RAW_KEY_RELEASE: u16 = 14;
pub const XI_RAW_BUTTON_PRESS: u16 = 15;
pub const XI_RAW_BUTTON_RELEASE: u16 = 16;
pub const XI_RAW_MOTION: u16 = 17;

/// Whether the user pressed or turned something, for the hands: in the middle
/// of a line nobody reads the channel.
#[derive(Debug, Clone, Default)]
pub struct Touched(Arc<AtomicBool>);

impl Touched {
    pub fn note(&self, event: &UserEvent) {
        let kind = event.kind;
        if event.tag != EVENT_TAG
            && matches!(
                kind,
                UserEventKind::KeyDown { .. } | UserEventKind::MouseDown | UserEventKind::Scroll
            )
        {
            self.stop();
        }
    }

    /// They pressed the shortcut, or end the program.
    pub fn stop(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Since this was last asked.
    pub fn take(&self) -> bool {
        self.0.swap(false, Ordering::Relaxed)
    }
}

/// One raw XI2 event to a user event. `escape` are the keycodes that carry
/// the Escape keysym; `own` the devices that only Dardo uses.
pub fn from_raw(evtype: u16, detail: u32, sourceid: u16, escape: &[u32], own: &[u16], t: f64) -> Option<UserEvent> {
    let kind = match evtype {
        XI_RAW_KEY_PRESS => UserEventKind::KeyDown {
            escape: escape.contains(&detail),
        },
        XI_RAW_KEY_RELEASE => UserEventKind::KeyUp,
        XI_RAW_BUTTON_PRESS if (4..=7).contains(&detail) => UserEventKind::Scroll,
        XI_RAW_BUTTON_PRESS => UserEventKind::MouseDown,
        XI_RAW_BUTTON_RELEASE if (4..=7).contains(&detail) => return None,
        XI_RAW_BUTTON_RELEASE => UserEventKind::MouseUp,
        XI_RAW_MOTION => UserEventKind::MouseMove,
        _ => return None,
    };
    let tag = if own.contains(&sourceid) { EVENT_TAG } else { 0 };
    Some(UserEvent { kind, tag, t })
}

/// XTest devices are named "Virtual core XTEST pointer" / "... keyboard".
pub fn is_xtest_device(name: &str) -> bool {
    name.contains("XTEST")
}

/// Shortcut id bound through the GlobalShortcuts portal.
pub const STOP_SHORTCUT_ID: &str = "dardo-stop";
/// What Dardo proposes: Super+Backspace. It has to be free. GNOME keeps Super+Escape
/// and Super+Shift+Escape for itself, and its portal says all the same that they
/// are bound: they would stop nothing.
pub const STOP_SHORTCUT_TRIGGER: &str = "LOGO+BackSpace";

/// What the OS side sends to the session.
#[derive(Debug, Clone, PartialEq)]
pub enum Signal {
    /// A key, button or pointer event: Esc twice and user takeover are the
    /// core arbiter's call.
    User(UserEvent),
    /// The stop shortcut: stop everything at once.
    Stop,
}

/// What the session is told of a shortcut. The hands stop at once.
pub fn shortcut_activated(id: &str, hands: &Touched) -> Option<Signal> {
    if id != STOP_SHORTCUT_ID {
        return None;
    }
    hands.stop();
    Some(Signal::Stop)
}

/// The stop shortcut only counts when the compositor says which keys trigger
/// it (`trigger_description` from BindShortcuts): a binding the user never
/// confirmed, or one with no keys, is no way to stop the agent.
pub fn bound_trigger(shortcuts: &[(String, String)]) -> Result<String, String> {
    shortcuts
        .iter()
        .find(|(id, trigger)| id == STOP_SHORTCUT_ID && !trigger.trim().is_empty())
        .map(|(_, trigger)| trigger.trim().to_string())
        .ok_or_else(|| "the compositor bound no keys to the stop shortcut".into())
}

/// The app id Dardo registers with the portal before binding the stop
/// shortcut: GNOME refuses BindShortcuts from an unregistered host app with
/// "An app id is required". The portal accepts an id only when
/// a `.desktop` file of that basename is installed, and what it starts too.
/// That is the one in `packaging/`; DARDO_APP_ID names another one (for
/// example the id a package manager gave the AppImage).
pub const DEFAULT_APP_ID: &str = "ai.dardo.app";

pub fn app_id(env: Option<String>) -> String {
    env.map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_APP_ID.into())
}

/// Registering is best-effort: portals before xdg-desktop-portal 1.19 have
/// no Registry, and KDE and wlroots bind shortcuts without one. Only when
/// binding then fails does the registration error matter, so it is added
/// to the bind error instead of stopping the monitor on its own.
pub fn bind_error(err: String, app_id: &str, registered: &Result<(), String>) -> String {
    match registered {
        Ok(()) => err,
        Err(why) => format!(
            "{err}; registering the portal app id {app_id:?} failed ({why}): install {app_id}.desktop \
             or set DARDO_APP_ID to the id of an installed .desktop file"
        ),
    }
}

/// Two Escape presses at the same instant: the core arbiter's "Esc twice",
/// which stops everything. How a stop reaches the session.
fn stop_events(t: f64) -> [UserEvent; 2] {
    let esc = UserEvent {
        kind: UserEventKind::KeyDown { escape: true },
        tag: 0,
        t,
    };
    [esc, esc]
}

/// The session's end of the monitor thread.
#[derive(Debug)]
pub struct Monitor {
    signals: Receiver<Signal>,
    start: Instant,
}

impl Monitor {
    /// `watch` starts the side of the system, which sends what it sees.
    pub fn start(watch: impl FnOnce(Sender<Signal>) -> Result<(), String>) -> Result<Monitor, String> {
        let (sender, signals) = channel();
        watch(sender)?;
        Ok(Monitor {
            signals,
            start: Instant::now(),
        })
    }

    /// What the user did since the last call. Never blocks. An error: the
    /// thread is gone (lost X connection, portal closed).
    pub fn drain(&mut self) -> Result<Vec<UserEvent>, String> {
        let mut out = Vec::new();
        loop {
            match self.signals.try_recv() {
                Ok(Signal::User(e)) => out.push(e),
                Ok(Signal::Stop) => out.extend(stop_events(self.start.elapsed().as_secs_f64())),
                Err(TryRecvError::Empty) => return Ok(out),
                Err(TryRecvError::Disconnected) => return Err(UNSEEN.into()),
            }
        }
    }
}

/// What the user does, as a session asks for it. A mode that acts needs a way
/// for the user to stop it.
pub fn user(mode: Mode, monitor: Result<Monitor, String>) -> Result<UserMonitor, String> {
    match monitor {
        Ok(mut monitor) => Ok(Box::new(move || monitor.drain())),
        Err(_) if mode.posts_nothing() => Ok(Box::new(|| Ok(vec![]))),
        Err(why) => Err(format!(
            "{} mode needs a way to stop Dardo: Esc twice on X11, or on Wayland the shortcut that you confirm, which \
             GNOME has since version 48. {}",
            mode.as_str(),
            instead(&why)
        )),
    }
}

/// What whoever cannot use this desktop as it is can do.
pub fn instead(why: &str) -> String {
    format!(
        "There is none here. Log in to a session with X11 (Xorg), or watch first with --mode dry-run. What the \
         desktop says: {why}"
    )
}

#[cfg(test)]
mod tests {
    use dardo_console::safety::{Decision, InputArbiter};

    use super::*;

    #[test]
    fn the_portal_app_id_defaults_and_can_be_overridden() {
        assert_eq!(app_id(None), DEFAULT_APP_ID);
        assert_eq!(app_id(Some("  ".into())), DEFAULT_APP_ID);
        assert_eq!(app_id(Some("io.example.Dardo".into())), "io.example.Dardo");
    }

    #[test]
    fn the_package_has_the_file_of_that_id() {
        let file = format!("{}/packaging/{DEFAULT_APP_ID}.desktop", env!("CARGO_MANIFEST_DIR"));
        let starts = std::fs::read_to_string(&file).expect(&file);
        assert!(starts.lines().any(|line| line == "Exec=dardo"), "{starts}");
    }

    #[test]
    fn a_failed_registration_is_named_only_when_binding_fails() {
        let bind = "An app id is required".to_string();
        assert_eq!(bind_error(bind.clone(), DEFAULT_APP_ID, &Ok(())), bind);
        let e = bind_error(bind, "ai.dardo.app", &Err("App info not found".into()));
        assert!(e.starts_with("An app id is required; registering"), "{e}");
        assert!(e.contains("ai.dardo.app.desktop") && e.contains("DARDO_APP_ID"), "{e}");
    }

    #[test]
    fn raw_events_map_and_xtest_is_tagged() {
        let esc = [9];
        let key = from_raw(XI_RAW_KEY_PRESS, 9, 3, &esc, &[4, 5], 1.0).unwrap();
        assert_eq!((key.kind, key.tag), (UserEventKind::KeyDown { escape: true }, 0));
        let ours = from_raw(XI_RAW_KEY_PRESS, 9, 5, &esc, &[4, 5], 1.0).unwrap();
        assert_eq!(ours.tag, EVENT_TAG);
        assert_eq!(
            from_raw(XI_RAW_KEY_PRESS, 38, 3, &esc, &[], 1.0).unwrap().kind,
            UserEventKind::KeyDown { escape: false }
        );
        assert_eq!(
            from_raw(XI_RAW_BUTTON_PRESS, 4, 3, &esc, &[], 1.0).unwrap().kind,
            UserEventKind::Scroll
        );
        assert_eq!(from_raw(XI_RAW_BUTTON_RELEASE, 5, 3, &esc, &[], 1.0), None);
        assert_eq!(
            from_raw(XI_RAW_BUTTON_PRESS, 1, 3, &esc, &[], 1.0).unwrap().kind,
            UserEventKind::MouseDown
        );
        assert_eq!(
            from_raw(XI_RAW_MOTION, 0, 3, &esc, &[], 1.0).unwrap().kind,
            UserEventKind::MouseMove
        );
        assert_eq!(from_raw(2, 0, 3, &esc, &[], 1.0), None);
        assert!(is_xtest_device("Virtual core XTEST keyboard"));
        assert!(!is_xtest_device("AT Translated Set 2 keyboard"));
    }

    #[test]
    fn a_press_of_the_user_is_known_in_the_middle_of_a_line() {
        let touched = Touched::default();
        let hands = touched.clone();
        for (event, source, is_one) in [
            (XI_RAW_KEY_PRESS, 3, true),
            (XI_RAW_BUTTON_PRESS, 3, true),
            // The agent's own, a finger that goes up, and a nudge.
            (XI_RAW_KEY_PRESS, 5, false),
            (XI_RAW_KEY_RELEASE, 3, false),
            (XI_RAW_MOTION, 3, false),
        ] {
            touched.note(&from_raw(event, 38, source, &[], &[5], 0.0).unwrap());
            assert_eq!((hands.take(), hands.take()), (is_one, false), "{event} of {source}");
        }
    }

    fn started() -> (Monitor, Sender<Signal>) {
        let mut system = None;
        let monitor = Monitor::start(|sender| {
            system = Some(sender);
            Ok(())
        });
        (monitor.unwrap(), system.unwrap())
    }

    fn stops(events: Vec<UserEvent>) -> bool {
        let mut arbiter = InputArbiter::default();
        events
            .into_iter()
            .any(|event| arbiter.observe(event, true) == Decision::StopAll)
    }

    #[test]
    fn a_stop_is_esc_twice_to_the_core_and_the_end_of_the_watch_an_error() {
        let (mut monitor, system) = started();
        assert_eq!(monitor.drain(), Ok(vec![]));
        let key = from_raw(XI_RAW_KEY_PRESS, 38, 3, &[9], &[], 0.1).unwrap();
        system.send(Signal::User(key)).unwrap();
        assert_eq!(monitor.drain(), Ok(vec![key]));
        let hands = Touched::default();
        assert_eq!((shortcut_activated("other", &hands), hands.take()), (None, false));
        system
            .send(shortcut_activated(STOP_SHORTCUT_ID, &hands).unwrap())
            .unwrap();
        assert!(hands.take(), "they stop in the middle of a line");
        assert!(stops(monitor.drain().unwrap()));
        drop(system);
        assert_eq!(
            [monitor.drain(), monitor.drain()],
            [Err(UNSEEN.into()), Err(UNSEEN.into())]
        );
    }

    #[test]
    fn only_a_mode_that_acts_needs_a_way_to_stop_it() {
        let none = || Monitor::start(|_| Err("An app id is required".into()));
        for mode in [Mode::DryRun, Mode::Guide] {
            let mut user = user(mode, none()).unwrap();
            assert!((0..5).all(|_| user() == Ok(vec![])), "nobody stopped it");
        }
        let why = user(Mode::Background, none()).err().unwrap();
        assert!(why.starts_with("background mode needs a way to stop"), "{why}");
        assert!(
            why.contains("--mode dry-run") && why.ends_with(": An app id is required"),
            "{why}"
        );
        let (monitor, system) = started();
        let mut user = user(Mode::Background, Ok(monitor)).unwrap();
        system.send(Signal::Stop).unwrap();
        assert!(stops(user().unwrap()) && user() == Ok(vec![]));
    }

    /// And whoever reads the guides knows them.
    #[test]
    fn the_keys_that_stop_it_are_none_that_a_desktop_keeps_for_itself() {
        assert!(!STOP_SHORTCUT_TRIGGER.ends_with("Escape"), "{STOP_SHORTCUT_TRIGGER}");
        let guides = [include_str!("../README.md"), include_str!("../packaging/README.txt")];
        assert!(guides.iter().all(|guide| guide.contains("Super+Backspace")));
    }

    #[test]
    fn the_stop_shortcut_needs_keys_the_compositor_bound() {
        let s = |id: &str, t: &str| (id.to_string(), t.to_string());
        assert_eq!(
            bound_trigger(&[s(STOP_SHORTCUT_ID, "Press <super>BackSpace")]),
            Ok("Press <super>BackSpace".into())
        );
        assert!(bound_trigger(&[s(STOP_SHORTCUT_ID, "  ")]).is_err());
        assert!(bound_trigger(&[s("other", "Ctrl+Q")]).is_err());
        assert!(bound_trigger(&[]).is_err());
    }
}
