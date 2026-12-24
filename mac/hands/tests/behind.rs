//! One click is one click also in a window behind: in two windows of its own, which
//! hear of none that only brings them to the front, as most. It says how long each
//! takes. For some seconds it has the pointer and the front, and then it gives them
//! back.
//!
//! `DARDO_MAC=1 cargo test -p dardo-hands --test behind`
//!
//! It needs the permissions of the app, for the terminal that runs it.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == pair::ARGUMENT) {
        pair::show();
    } else {
        dardo_system::testing::on_this_mac("it takes the pointer and the front for some seconds", ours::try_all);
    }
}

#[cfg(target_os = "macos")]
mod ours {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::sync::mpsc::{Receiver, channel};
    use std::thread;
    use std::time::{Duration, Instant};

    use dardo_hands::testing::real_runner;
    use dardo_hands::{Action, Brake, Layout, Order, Runner, Scope};
    use dardo_lines::Button;
    use dardo_protocol::Mode;
    use dardo_system::testing::Closing;
    use dardo_system::{Attribute, Desk, Handle, Mac, Point, Rect};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use objc2_foundation::{NSDate, NSRunLoop};

    /// For its windows to show, or to hear of a click.
    const PATIENCE: Duration = Duration::from_secs(3);

    pub fn try_all() {
        let main = MainThreadMarker::new().unwrap();
        // AppKit says nothing of the windows to a program that is no app.
        NSApplication::sharedApplication(main);
        let (layout, _following) = Layout::follow(main);
        // It hears which app is in front only while its main thread listens.
        let trying = thread::spawn(move || try_in(layout));
        while !trying.is_finished() {
            NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.01));
        }
        if let Err(why) = trying.join() {
            std::panic::resume_unwind(why);
        }
        println!("all of it works");
    }

    fn try_in(layout: Layout) {
        let desk: Arc<dyn Desk> = Arc::new(Mac);
        let (front, pointer) = (desk.front().expect("some app"), desk.pointer());
        let mut world = World::open(desk.clone(), layout);
        world.click(world.page("Right"), "into an app behind");
        assert_eq!(world.next().as_deref(), Some("Right 1"));
        world.writes("Left", "a", "into another window of the app in front");
        world.writes("Right", "b", "and back");
        assert_eq!(world.field("Left").value().as_deref(), Some("a"), "it stays as it was");
        world.click(world.page("Right"), "into the window with the keys");
        assert_eq!(world.next().as_deref(), Some("Right 2"), "each click was one");
        world.click(world.page("Left"), "into the other one");
        assert_eq!(world.next().as_deref(), Some("Left 1"));
        world.act(Action::Move(pointer));
        desk.elements(front.pid).set("AXFrontmost", Attribute::Flag(true));
    }

    struct World {
        desk: Arc<dyn Desk>,
        program: Closing,
        says: Receiver<String>,
        runner: Runner,
        brake: Brake,
    }

    impl World {
        fn open(desk: Arc<dyn Desk>, layout: Layout) -> World {
            let mut program = Command::new(std::env::current_exe().unwrap());
            let program = program.arg(crate::pair::ARGUMENT).stdout(Stdio::piped());
            let mut program = Closing(program.spawn().unwrap());
            let lines = BufReader::new(program.0.stdout.take().unwrap()).lines();
            let (told, says) = channel();
            thread::spawn(move || lines.map_while(Result::ok).try_for_each(|line| told.send(line)));
            let world = World {
                runner: real_runner(desk.clone(), layout),
                brake: Brake::default(),
                desk,
                program,
                says,
            };
            assert_eq!(world.next().as_deref(), Some("there"));
            world
        }

        fn next(&self) -> Option<String> {
            self.says.recv_timeout(PATIENCE).ok()
        }

        fn pid(&self) -> i32 {
            self.program.0.id() as i32
        }

        fn window(&self, name: &str) -> Handle {
            let mut windows = self.desk.elements(self.pid()).windows().into_iter();
            let is_it = |window: &Handle| window.text("AXTitle").as_deref() == Some(name);
            windows.find(is_it).expect(name)
        }

        fn field(&self, name: &str) -> Handle {
            let mut inside = self.window(name).children().into_iter();
            let is_it = |element: &Handle| element.text("AXRole").as_deref() == Some("AXTextField");
            inside.find(is_it).expect("its field")
        }

        /// Below its field.
        fn page(&self, name: &str) -> Point {
            let Rect { x, y, w, h } = area_of(&self.window(name));
            Point::new(x + w * 0.5, y + h * 0.75)
        }

        fn act(&mut self, action: Action) {
            let scope = Scope {
                mode: Mode::Drive,
                app: None,
                own: false,
            };
            let done = self.runner.run(&Order::Act(action), &scope, &self.brake.ticket());
            assert!(done.is_ok(), "{done:?}");
        }

        fn click(&mut self, at: Point, what: &str) {
            let (button, count) = (Button::Left, 1);
            let start = Instant::now();
            self.act(Action::Click { at, button, count });
            println!("{:>8.2?}  {what}", start.elapsed());
        }

        /// As soon as the click is done.
        fn writes(&mut self, name: &str, text: &str, what: &str) {
            let field = self.field(name);
            self.click(area_of(&field).center(), what);
            let front = self.desk.active().map(|app| app.pid);
            assert_eq!(
                front,
                Some(self.pid()),
                "or the user would have it in what they work in"
            );
            self.act(Action::Type(text.into()));
            let since = Instant::now();
            while field.value().as_deref() != Some(text) {
                assert!(since.elapsed() < PATIENCE, "{name} has {:?}", field.value());
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    fn area_of(element: &Handle) -> Rect {
        let facts = element.facts().expect("it is there");
        facts.area.expect("it shows")
    }
}

/// Two windows side by side, each with a field over a page that says how often it was
/// clicked.
#[cfg(target_os = "macos")]
mod pair {
    use std::cell::Cell;
    use std::io::Write;
    use std::time::Duration;

    use dardo_system::testing::{app_behind, later};
    use objc2::rc::Retained;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSEvent, NSTextField, NSView, NSWindow,
        NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, ns_string};

    pub const ARGUMENT: &str = "--pair";

    /// So long after its start it can have a place in the Dock and stay behind.
    const STARTED: Duration = Duration::from_millis(800);

    struct Clicks {
        name: &'static str,
        times: Cell<u32>,
    }

    define_class!(
        // SAFETY: a view may have subclasses, and this one is not dropped in a
        // way of its own.
        #[unsafe(super(NSView))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Clicks]
        struct Page;

        impl Page {
            #[unsafe(method(mouseDown:))]
            fn mouse_down(&self, _event: &NSEvent) {
                let Clicks { name, times } = self.ivars();
                times.set(times.get() + 1);
                say(&format!("{name} {}", times.get()));
            }
        }
    );

    pub fn show() {
        let main = MainThreadMarker::new().unwrap();
        let app = app_behind(main);
        let _windows = [window("Left", 20.0, main), window("Right", 360.0, main)];
        later(main, STARTED, move || {
            NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Regular);
            later(main, STARTED, || say("there"));
        });
        app.run();
    }

    fn window(name: &'static str, x: f64, main: MainThreadMarker) -> Retained<NSWindow> {
        // SAFETY: an ordinary window, released once by `Retained`.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(main),
                NSRect::new(NSPoint::new(x, 120.0), NSSize::new(320.0, 200.0)),
                NSWindowStyleMask::Titled,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.setTitle(&NSString::from_str(name));
        window.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces);
        let page = Page::alloc(main).set_ivars(Clicks {
            name,
            times: Cell::new(0),
        });
        // SAFETY: a view is made with its frame.
        let page: Retained<Page> = unsafe { msg_send![super(page), initWithFrame: NSRect::ZERO] };
        let field = NSTextField::textFieldWithString(ns_string!(""), main);
        field.setFrame(NSRect::new(NSPoint::new(20.0, 150.0), NSSize::new(180.0, 24.0)));
        page.addSubview(&field);
        window.setContentView(Some(&page));
        window.orderFrontRegardless();
        window
    }

    fn say(line: &str) {
        println!("{line}");
        let _ = std::io::stdout().flush();
    }
}
