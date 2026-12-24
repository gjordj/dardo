//! The desktop a session runs on, X11 or Wayland: what looks at its screen,
//! reads and uses its elements, and hears its user.

use std::rc::Rc;
use std::time::Duration;
use std::{env, future, process, thread};

use dardo_console::args::Args;
use dardo_console::backend::{Accessibility, Backends, Capture, Input};
use dardo_console::plan::Mapping;
use dardo_console::privacy::{ProcessProbe, TargetBinding};
use dardo_console::runner::Opened;
use dardo_console::session::UserMonitor;
use dardo_protocol::Mode;
use zbus::zvariant::OwnedFd;

use crate::atspi_dbus::DbusSource;
use crate::ax::AtspiAx;
use crate::display::{self, DisplayServer};
use crate::hands::{BlindHands, Hands, InTheTerminal, is_the_terminal};
use crate::input::ElementsOnly;
use crate::monitor::{self, Monitor, Touched};
use crate::open::windows::desk;
use crate::portal_dbus::{self, FrameSource, Portal, PortalCapture, PortalSession, RemoteInput};
use crate::proc::{self, ProcProbe};
use crate::target::{self, Candidate};
use crate::whole_screen::{Reader, TELLS_WITHIN, WholeScreen, Windows};
use crate::x11::{self, Seat, X11, X11Capture};

/// How long `--private NAME` waits for the app to register on the AT-SPI bus
/// after `DbusSource::connect` turned accessibility on, and how often it looks
/// (see [`target::resolve_waiting`]).
const REGISTER_WAIT: Duration = Duration::from_secs(5);
const REGISTER_POLL: Duration = Duration::from_millis(250);
/// How long an app has to answer about one of all its elements.
const LISTS_WITHIN: Duration = Duration::from_millis(1500);

pub fn open(args: &Args) -> Result<Opened, String> {
    let server = display::detect(&|name| env::var(name).ok())
        .ok_or("there is no desktop to look at: neither WAYLAND_DISPLAY nor DISPLAY is set")?;
    let x = match server {
        DisplayServer::X11 => Some(X11::connect()?),
        DisplayServer::Wayland => None,
    };
    let mut bus = match args.private {
        Some(_) => Some(
            DbusSource::connect(LISTS_WITHIN)
                .map_err(|why| format!("--private needs the accessibility bus of the desktop (at-spi2-core): {why}"))?,
        ),
        None => None,
    };
    let target = match (&args.private, &mut bus) {
        (Some(name), Some(bus)) => Some(target::resolve_waiting(name, REGISTER_WAIT, REGISTER_POLL, || {
            let mut candidates = on_the_bus(bus);
            candidates.extend(x.iter().flat_map(|x| x.candidates(&ProcProbe)));
            candidates
        })?),
        _ => None,
    };
    let (capture, input, user) = match x {
        Some(x) => with_x11(x, args.mode, target)?,
        None => with_portal(args.mode, target)?,
    };
    let ax: Box<dyn Accessibility> = match bus {
        Some(bus) => Box::new(AtspiAx::new(bus, Box::new(ProcProbe))),
        None => Box::new(whole_screen(server)),
    };
    Ok(Opened {
        backends: Backends {
            capture,
            ax,
            input,
            probe: Box::new(ProcProbe),
            desk: Box::new(desk(server)?),
        },
        target,
        user,
    })
}

/// What looks, what acts, and what watches the user.
type Parts = (Box<dyn Capture>, Box<dyn Input>, UserMonitor);

fn with_x11(x: X11, mode: Mode, target: Option<TargetBinding>) -> Result<Parts, String> {
    let touched = Touched::default();
    let input: Box<dyn Input> = match mode {
        Mode::Drive => {
            stop_with_the_program(touched.clone())?;
            let terminal = env::var("WINDOWID").ok().and_then(|id| id.parse().ok());
            Box::new(Hands::new(Seat::new(X11::connect()?, touched.clone(), terminal)?)?)
        }
        _ => Box::new(ElementsOnly),
    };
    let capture = X11Capture::new(x, target)?;
    let monitor = Monitor::start(|sender| x11::start_monitor(sender, touched, mode == Mode::Drive));
    Ok((Box::new(capture), input, monitor::user(mode, monitor)?))
}

fn with_portal(mode: Mode, target: Option<TargetBinding>) -> Result<Parts, String> {
    // First of all: where nothing could stop Dardo, nobody has to pick a screen.
    let stopped = Touched::default();
    let monitor = Monitor::start(|sender| portal_dbus::start_shortcut_monitor(sender, stopped.clone()));
    let user = monitor::user(mode, monitor)?;
    let mut session = Portal::connect()?.start(target.is_some(), mode == Mode::Drive)?;
    let remote = session.fd.take().ok_or("no PipeWire remote")?;
    let session = Rc::new(session);
    let frames = frames(remote, session.clone())?;
    let input: Box<dyn Input> = match mode {
        Mode::Drive => {
            stop_with_the_program(stopped.clone())?;
            let remote = RemoteInput::new(session.clone());
            Box::new(BlindHands::new(remote, stopped, in_the_terminal(target)))
        }
        _ => Box::new(ElementsOnly),
    };
    let capture = PortalCapture::new(session.stream.clone(), frames, target);
    Ok((Box::new(capture), input, user))
}

/// Whoever closes the terminal in the middle of a text ends the text, too: there
/// is a moment left to let go of the keys and to give back those that were lent.
fn stop_with_the_program(hands: Touched) -> Result<(), String> {
    let wait = move || {
        if let Ok(None) = dardo::runtime::run(future::pending::<()>()) {
            hands.stop();
        }
    };
    let thread = thread::Builder::new().name("dardo-end".into()).spawn(wait);
    thread.map(drop).map_err(|why| format!("no thread for the end: {why}"))
}

/// With one app to see nobody asks another one anything.
fn in_the_terminal(target: Option<TargetBinding>) -> InTheTerminal {
    if target.is_some() {
        return Box::new(|| None);
    }
    let Some(above) = proc::started_by(process::id()) else {
        return Box::new(|| Some(false));
    };
    let mut elements = whole_screen(DisplayServer::Wayland);
    // Where it is on the screen nobody asks here.
    let nowhere = Mapping {
        region: [0.0, 0.0, 1.0, 1.0],
        frame: [1, 1],
    };
    Box::new(move || {
        let program = elements.focus(&nowhere).ok()??.owner?.pid;
        is_the_terminal(program, &above, proc::may_be_a_terminal(program))
    })
}

#[cfg(feature = "pipewire")]
fn frames(remote: OwnedFd, session: Rc<PortalSession>) -> Result<Box<dyn FrameSource>, String> {
    Ok(Box::new(crate::pw::PipeWireFrames::start(remote, session)?))
}

#[cfg(not(feature = "pipewire"))]
fn frames(_: OwnedFd, _: Rc<PortalSession>) -> Result<Box<dyn FrameSource>, String> {
    Err("this build cannot look at a Wayland screen: it was made without the feature pipewire".into())
}

fn on_the_bus(bus: &mut DbusSource) -> Vec<Candidate> {
    let candidate = |(pid, name)| {
        let start_time = ProcProbe.start_time(pid)?;
        let mut names = proc::names(pid);
        names.push(name);
        Some(Candidate {
            binding: TargetBinding { pid, start_time },
            names,
        })
    };
    bus.app_names().into_iter().filter_map(candidate).collect()
}

/// What a click would press and what has the keys, whichever app it is of. To
/// connect turns accessibility on for all of them. It is done at the start: some
/// tell nothing before.
pub fn whole_screen(server: DisplayServer) -> WholeScreen {
    WholeScreen::start(move || reader(server))
}

fn reader(server: DisplayServer) -> Result<Reader, String> {
    let bus = DbusSource::connect(TELLS_WITHIN)?;
    bus.follow_the_keys()?;
    let windows: Option<Box<dyn Windows>> = match server {
        DisplayServer::X11 => Some(Box::new(X11::connect()?)),
        DisplayServer::Wayland => None,
    };
    Ok(Reader {
        src: Box::new(bus),
        windows,
        probe: Box::new(ProcProbe),
    })
}
