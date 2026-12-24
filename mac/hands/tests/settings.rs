//! Pages of System Settings, opened by their names on this Mac, behind
//! everything else. It changes nothing in them and closes them again.
//!
//! `DARDO_MAC=1 cargo test -p dardo-hands --test settings`
//!
//! It needs the permissions of the app, for the terminal that runs it.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    dardo_system::testing::on_this_mac("it opens System Settings for a moment", settings::try_all);
}

#[cfg(target_os = "macos")]
mod settings {
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use dardo_hands::testing::real_runner;
    use dardo_hands::{Brake, Layout, Order, Scope};
    use dardo_protocol::Mode;
    use dardo_system::{Desk, Mac, Process};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSRunningApplication;
    use objc2_foundation::ns_string;

    const SETTINGS: &str = "com.apple.systempreferences";

    /// Quit again, whatever happens.
    struct Settings;

    impl Drop for Settings {
        fn drop(&mut self) {
            // The list of the desk changes only while the main thread waits for
            // events, and here it never does.
            let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(ns_string!(SETTINGS));
            for app in running {
                let settings = Process::of(app.processIdentifier());
                app.terminate();
                // They hear of it only while whoever asks is still there. A
                // Mac with a lot to do needs its time for it.
                let start = Instant::now();
                while settings.is_some_and(Process::is_running) {
                    if start.elapsed() > Duration::from_secs(60) {
                        println!("System Settings are still open");
                        break;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    pub fn try_all() {
        let desk: Arc<dyn Desk> = Arc::new(Mac);
        assert_eq!(desk.app(SETTINGS), None, "somebody uses them");
        let settings = Settings;
        let (layout, _following) = Layout::follow(MainThreadMarker::new().unwrap());
        let mut runner = real_runner(desk.clone(), layout);
        let in_front = desk.front();
        let scope = Scope {
            mode: Mode::Background,
            app: None,
            own: false,
        };
        // The first one starts the app. The names in between are those of the
        // sidebar, of a page inside of another one, and in another language. The
        // last ones are inside of the one for privacy.
        let pages = [
            "Bluetooth settings",
            "Battery",
            "About settings",
            "Ajustes de Pantallas",
            "Login Items settings",
            "Screen Recording settings",
            "Ajustes de Cámara",
            "Full Disk Access settings",
            "Input Monitoring settings",
            "Privacy > Accessibility settings",
            "Ajustes de Localización",
            "Ajustes de Privacidad y seguridad > Accesibilidad",
        ];
        let mut patience = Duration::from_secs(5);
        for page in pages {
            let start = Instant::now();
            let order = Order::Open(page.into());
            let done = runner.run(&order, &scope, &Brake::default().ticket());
            let took = start.elapsed();
            println!("{took:>8.2?}  {page}");
            done.unwrap_or_else(|refused| panic!("{page}: {refused:?}"));
            assert!(took < patience, "the window does not say that it shows {page}");
            patience = Duration::from_secs(1);
        }
        assert_eq!(desk.front(), in_front, "they stayed behind");
        drop(settings);
        println!("all of it works");
    }
}
