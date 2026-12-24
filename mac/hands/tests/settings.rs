//! Pages of System Settings, opened by their names on this Mac, behind
//! everything else. It changes nothing in them and closes them again.
//!
//! `FREEFALL_MAC=1 cargo test -p freefall-hands --test settings`
//!
//! It needs the permissions of the app, for the terminal that runs it.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    freefall_system::testing::on_this_mac("it opens System Settings for a moment", settings::try_all);
}

#[cfg(target_os = "macos")]
mod settings {
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use freefall_hands::testing::NoWindows;
    use freefall_hands::{Brake, Layout, MacWorkspace, Order, Quartz, Runner, Scope};
    use freefall_protocol::Mode;
    use freefall_system::{Desk, Mac, OwnWindows, Process};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSRunningApplication;

    const SETTINGS: &str = "com.apple.systempreferences";

    /// Quit again, whatever happens.
    struct Settings(Arc<dyn Desk>);

    impl Drop for Settings {
        fn drop(&mut self) {
            let Some(settings) = self.0.app(SETTINGS).and_then(|app| Process::of(app.pid)) else {
                return;
            };
            let app = NSRunningApplication::runningApplicationWithProcessIdentifier(settings.pid);
            app.map(|app| app.terminate());
            // They hear of it only while whoever asks is still there.
            let start = Instant::now();
            while settings.is_running() && start.elapsed() < Duration::from_secs(5) {
                thread::sleep(Duration::from_millis(50));
            }
        }
    }

    pub fn try_all() {
        let desk: Arc<dyn Desk> = Arc::new(Mac);
        assert_eq!(desk.app(SETTINGS), None, "somebody uses them");
        let settings = Settings(desk.clone());
        let (layout, _following) = Layout::follow(MainThreadMarker::new().unwrap());
        let mut runner = Runner::new(
            desk.clone(),
            OwnWindows::default(),
            Box::new(Quartz::new(desk.clone(), layout)),
            Box::new(MacWorkspace::new(desk.clone(), Box::new(NoWindows))),
        );
        let in_front = desk.front();
        let scope = Scope {
            mode: Mode::Background,
            app: None,
            own: false,
        };
        // The first one starts the app. The names in between are those of the
        // sidebar, of a page inside of another one, and in another language.
        let pages = [
            "Bluetooth settings",
            "Battery",
            "About settings",
            "Ajustes de Pantallas",
            "Login Items settings",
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
