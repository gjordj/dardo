//! What an app asks goes away, in dialogs that nobody sees. A window that asks
//! nothing gets no key, and one to pick a file in is told by its button. The user
//! keeps their pointer and their keys.
//!
//! `FREEFALL_MAC=1 cargo test -p freefall-hands --test cancels`
//!
//! It needs the permissions of the app, for the terminal that runs it.

#[cfg(target_os = "macos")]
mod dialogs;

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    let mut args = std::env::args().skip_while(|arg| arg != dialogs::ARGUMENT);
    match args.nth(1) {
        Some(scene) => dialogs::show(&scene),
        None => freefall_system::testing::on_this_mac("it opens dialogs that nobody sees", ours::try_all),
    }
}

#[cfg(target_os = "macos")]
mod ours {
    use std::io::{BufRead, BufReader, Lines};
    use std::process::{Child, ChildStdout, Command, Stdio};
    use std::sync::Arc;
    use std::time::Instant;

    use freefall_hands::testing::NoWindows;
    use freefall_hands::{
        Action, Brake, Following, Layout, MacWorkspace, Order, Quartz, Runner, Scope, Target, asked_by,
    };
    use freefall_lines::Button;
    use freefall_protocol::Mode;
    use freefall_system::{Answer, App, Desk, Display, Facts, Handle, Mac, OwnWindows, Point, Process, Window};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use tempfile::TempDir;

    struct Closing(Child);

    impl Drop for Closing {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// The Mac as it is, but with that app in front. It never is, for the user
    /// works in another one.
    struct Behind(i32);

    impl Desk for Behind {
        fn front(&self) -> Option<App> {
            Some(App {
                pid: self.0,
                name: "the window of the test".into(),
                bundle: None,
                path: None,
                program: None,
                in_dock: false,
            })
        }

        fn displays(&self) -> Vec<Display> {
            Mac.displays()
        }

        fn pointer(&self) -> Point {
            Mac.pointer()
        }

        fn windows(&self) -> Vec<Window> {
            Mac.windows()
        }

        fn hit(&self, at: Point) -> Option<u32> {
            Mac.hit(at)
        }

        fn in_menu_bar(&self, at: Point) -> Option<i32> {
            Mac.in_menu_bar(at)
        }

        fn apps(&self) -> Vec<App> {
            Mac.apps()
        }

        fn typing(&self) -> Answer<i32> {
            Mac.typing()
        }

        fn types_in_secret(&self) -> bool {
            Mac.types_in_secret()
        }

        fn touches(&self) -> u32 {
            Mac.touches()
        }

        fn process(&self, pid: i32) -> Option<Process> {
            Mac.process(pid)
        }

        fn elements(&self, pid: i32) -> Handle {
            Mac.elements(pid)
        }

        fn glance(&self, pid: i32) -> Handle {
            Mac.glance(pid)
        }
    }

    /// A program of ours that shows something, as the hands see it.
    struct Shown {
        scene: &'static str,
        app: Handle,
        scope: Scope,
        runner: Runner,
        brake: Brake,
        says: Lines<BufReader<ChildStdout>>,
        _program: Closing,
        _following: Following,
        /// It works in there, and picks its files there.
        _folder: TempDir,
    }

    impl Shown {
        fn new(scene: &'static str, main: MainThreadMarker) -> Shown {
            let folder = tempfile::tempdir().unwrap();
            let mut program = Command::new(std::env::current_exe().unwrap());
            let program = program.args([crate::dialogs::ARGUMENT, scene]).current_dir(&folder);
            let mut program = Closing(program.stdout(Stdio::piped()).spawn().unwrap());
            let says = BufReader::new(program.0.stdout.take().unwrap()).lines();
            let (layout, following) = Layout::follow(main);
            let pid = program.0.id() as i32;
            let desk: Arc<dyn Desk> = Arc::new(Behind(pid));
            let mut shown = Shown {
                scene,
                app: desk.elements(pid),
                scope: Scope {
                    mode: Mode::Background,
                    app: Some(Target {
                        name: "the window of the test".into(),
                        shared: desk.process(pid),
                    }),
                    own: false,
                },
                runner: Runner::new(
                    desk.clone(),
                    OwnWindows::default(),
                    Box::new(Quartz::new(desk.clone(), layout)),
                    Box::new(MacWorkspace::new(desk, Box::new(NoWindows))),
                ),
                brake: Brake::default(),
                says,
                _program: program,
                _following: following,
                _folder: folder,
            };
            assert_eq!(shown.says().as_deref(), Some("there"));
            shown
        }

        fn says(&mut self) -> Option<String> {
            self.says.next().map(Result::unwrap)
        }

        fn window(&self) -> Handle {
            let window = self.app.element("AXFocusedWindow");
            window.or_else(|| self.app.element("AXMainWindow")).expect(self.scene)
        }

        fn kind(&self) -> Option<String> {
            let window = self.window();
            window.text("AXSubrole").or_else(|| window.text("AXRole"))
        }

        /// What came back. Empty: it is done.
        fn run(&mut self, order: Order) -> String {
            let start = Instant::now();
            let done = self.runner.run(&order, &self.scope, &self.brake.ticket());
            let came = done.err().map_or(String::new(), |refused| refused.error.into_owned());
            println!("{:>8.2?} {} {came}", start.elapsed(), self.scene);
            came
        }
    }

    pub fn try_all() {
        let main = MainThreadMarker::new().unwrap();
        // AppKit says nothing of the windows to a program that is no app.
        NSApplication::sharedApplication(main);
        try_questions(main);
        try_files(main);
        println!("all of it works");
    }

    fn try_questions(main: MainThreadMarker) {
        // Nothing is said of one that has gone.
        const NO: &str = "nothing_to_cancel";
        const WRITTEN: &str = "nothing_to_cancel: there is something to write in what it asks";
        for (scene, front, came, says) in [
            ("sheet", "AXSheet", &[""][..], "answered 1001"),
            ("alert", "AXDialog", &[""], "answered 1001"),
            // The app does not say which button is for that.
            ("no key", "AXSheet", &[""], "answered 1001"),
            ("field", "AXSheet", &[WRITTEN, ""], "answered 1001"),
            // There is none, and it goes with an Escape.
            ("no button", "AXSheet", &[""], "escape"),
            // The next key is the first that they get.
            ("window", "AXStandardWindow", &[NO, NO], "tab"),
            // It says so, as some without a title bar do, and has no such button.
            ("like a dialog", "AXDialog", &[NO, NO], "tab"),
        ] {
            let mut shown = Shown::new(scene, main);
            assert_eq!(shown.kind().as_deref(), Some(front), "{scene}");
            // So the app looks for one after its last line.
            let start = Instant::now();
            let asks = asked_by(&Mac.glance(shown.app.pid())).is_ok_and(|question| question.is_some());
            println!("{:>8.2?} {scene} is looked at", start.elapsed());
            assert_eq!(asks, came[0] != NO, "{scene}");
            for (any, came) in [false, true].into_iter().zip(came) {
                assert_eq!(shown.run(Order::Cancel { any }), *came, "{scene}");
            }
            if says == "tab" {
                assert_eq!(shown.run(press("tab")), "");
            }
            assert_eq!(shown.says().as_deref(), Some(says), "{scene}");
        }
    }

    /// The Mac draws these in another process, and what is sent to ours does nothing
    /// in it. So a key that did get there would be the first thing the program says.
    fn try_files(main: MainThreadMarker) {
        const DEAF: &str = "not_in_background: a window to pick a file in gets no keys and no clicks there; only its buttons can be pressed";
        for (scene, front, key, says) in [
            ("open on a window", "AXSheet", None, "answered 0"),
            ("open on a window", "AXSheet", Some("escape"), "answered 0"),
            ("open", "AXStandardWindow", None, "answered 0"),
            ("save", "AXStandardWindow", Some("escape"), "answered 0"),
            ("save", "AXStandardWindow", Some("return"), "answered 1"),
        ] {
            let mut shown = Shown::new(scene, main);
            assert_eq!(shown.kind().as_deref(), Some(front), "{scene}");
            assert_eq!(shown.run(press("tab")), DEAF);
            let order = key.map(press).unwrap_or_else(|| {
                let cancel = called("Cancel", &shown.window()).unwrap();
                click(cancel.area.unwrap().center())
            });
            assert_eq!(shown.run(order), "", "{scene}");
            assert_eq!(shown.says().as_deref(), Some(says), "{scene}");
        }
    }

    fn press(key: &'static str) -> Order {
        Order::Act(Action::Press(vec![key]))
    }

    fn click(at: Point) -> Order {
        let (button, count) = (Button::Left, 1);
        Order::Act(Action::Click { at, button, count })
    }

    fn called(name: &str, inside: &Handle) -> Option<Facts> {
        let facts = inside.facts().filter(|facts| facts.title == name);
        facts.or_else(|| inside.children().iter().find_map(|child| called(name, child)))
    }
}
