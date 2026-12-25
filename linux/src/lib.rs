//! Dardo for Linux.
//!
//! What a session is comes from `dardo-console`, and the brain is part
//! of the program. This crate adds what only Linux has, on X11 (`x11`) and on
//! Wayland (the xdg-desktop-portal: [`portal`], `portal_dbus`, `pw`):
//!
//! - its screen. The whole of a display (the default): the root window, or a
//!   monitor the user shares in the dialog of the desktop, which PipeWire
//!   delivers ([`pixels`]). In Private mode the windows of one process (its
//!   number and the moment it was made): their own pixmaps on black, and only
//!   once the app has drawn into them ([`windows`]), or the one window the
//!   user picks in the dialog.
//! - its elements, with AT-SPI ([`atspi`]), and never what a password field
//!   holds. In Private mode all of them, only of the app's own connections to
//!   the bus, checked again for every name met on the way ([`ax`]). Of the whole
//!   screen the one that a click would press and the one that has the keys,
//!   without what is written in it ([`whole_screen`]).
//! - its hands ([`hands`]), which type nothing into the terminal that Dardo
//!   runs in. In Background mode the actions of AT-SPI, and nothing else:
//!   the pointer of the user never moves. In Drive mode XTest, or the
//!   RemoteDesktop portal ([`input`], [`keysyms`]).
//! - its apps and the pages of its settings, from their `.desktop` files, its
//!   folders, and on X11 the windows that are open ([`open`]).
//! - its user: Esc twice from the raw events of XInput2, or the shortcut the
//!   user confirms for the GlobalShortcuts portal ([`monitor`]). A mode that
//!   acts does not start without one of them.
//!
//! Whatever decides something is plain Rust and tested on any system. What
//! only calls Linux (`desktop` and what it uses) is compiled there.

pub mod atspi;
pub mod ax;
pub mod display;
pub mod hands;
pub mod input;
pub mod keysyms;
pub mod monitor;
pub mod open;
pub mod pixels;
pub mod portal;
pub mod proc;
pub mod target;
pub mod whole_screen;
pub mod windows;

#[cfg(target_os = "linux")]
pub mod atspi_dbus;
#[cfg(target_os = "linux")]
pub mod desktop;
#[cfg(target_os = "linux")]
pub mod portal_dbus;
#[cfg(all(target_os = "linux", feature = "pipewire"))]
pub mod pw;
#[cfg(target_os = "linux")]
pub mod x11;

use dardo_console::runner::{System, Words};
use dardo_protocol::brain::Platform;
#[cfg(target_os = "linux")]
use desktop::open;
use display::{DisplayServer, detect};

pub const LINUX: System = System {
    name: concat!("dardo-linux/", env!("CARGO_PKG_VERSION")),
    platform: Platform::Linux,
    words: |env| match detect(&|name| env.get(name).map(String::from)) {
        Some(DisplayServer::Wayland) => Words {
            which_screen: "Your desktop asks you which screen it may see.",
            which_window: Some(
                "Your desktop asks you for a window: pick one of that app. Dardo sees the one that you pick.",
            ),
            to_allow: Some(
                "Your desktop asks you about that, too. If it has a switch \"Allow Remote Interaction\", turn it on.",
            ),
            // It cannot know whether they do.
            how_to_stop: "Super+Backspace stops it (Super is the Windows key). The first time your desktop asks you \
                          about these keys, and you can choose others there. If they do nothing, press Ctrl+C in this \
                          window, close it, or end the sharing of your screen: each of these ends Dardo. Esc does not \
                          stop it: on Wayland no program sees what you press.",
        },
        _ => Words::USUAL,
    },
    open,
};

#[cfg(not(target_os = "linux"))]
fn open(_: &dardo_console::args::Args) -> Result<dardo_console::runner::Opened, String> {
    Err("this program sees and uses the screen of Linux only; with --fake it runs here too".into())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use dardo_console::testing::env;

    use super::*;

    /// Whoever reads that Esc stops it relies on it.
    #[test]
    fn it_says_what_stops_it_on_the_desktop_that_it_runs_on() {
        let words = |name| (LINUX.words)(&env(Path::new("/home"), &[(name, "0")]));
        assert_eq!(words("DISPLAY").how_to_stop, "Esc twice stops it.");
        let wayland = words("WAYLAND_DISPLAY");
        let stops = wayland.how_to_stop;
        assert!(stops.starts_with("Super+Backspace ") && !stops.contains("Esc twice"));
        // Nobody tells Dardo whether these keys work.
        assert!(
            ["Ctrl+C", "close it", "end the sharing"]
                .iter()
                .all(|other| stops.contains(other))
        );
        assert_ne!(wayland.which_screen, words("DISPLAY").which_screen);
        assert!(wayland.which_window.is_some() && wayland.to_allow.is_some());
    }
}
