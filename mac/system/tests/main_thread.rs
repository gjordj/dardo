//! What runs on the main thread beside its loop. libtest runs no test there,
//! so this is a program of its own.

#[cfg(target_os = "macos")]
fn main() {
    let mtm = objc2::MainThreadMarker::new().expect("a program begins on its main thread");
    main_thread::one_starts_another(mtm);
    main_thread::another_thread_asks(mtm);
    main_thread::dardo_tells_of_its_own_windows();
    main_thread::while_it_is_busy_nobody_waits_for_long();
    println!("what runs on the main thread: ok");
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod main_thread {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use dardo_system::testing::FakeElement;
    use dardo_system::{
        Attribute, Desk, Element, Handle, Mac, OVERLAY_ID, Ours, Point, Rect, Unanswered, ask_on_main, spawn_on_main,
    };
    use objc2::MainThreadMarker;
    use objc2_core_foundation::{CFRunLoop, kCFRunLoopDefaultMode};
    use tokio::sync::mpsc::unbounded_channel;

    const LONG: Duration = Duration::from_secs(5);
    const SHORT: Duration = Duration::from_millis(20);

    /// What another thread has done while this one ran its loop.
    fn beside<T: Send + 'static>(does: impl FnOnce() -> T + Send + 'static) -> T {
        let other = thread::spawn(does);
        while !other.is_finished() {
            CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, 0.05, true);
        }
        other.join().unwrap()
    }

    pub fn one_starts_another(mtm: MainThreadMarker) {
        let (tell, mut told) = unbounded_channel();
        let (back, mut heard) = unbounded_channel();
        spawn_on_main(mtm, async move {
            while let Some(number) = told.recv().await {
                assert!(MainThreadMarker::new().is_some());
                let back = back.clone();
                spawn_on_main(mtm, async move { back.send(number * 2).unwrap() });
            }
        });
        thread::spawn(move || {
            for number in 1..=3 {
                tell.send(number).unwrap();
                thread::sleep(Duration::from_millis(5));
            }
        });
        let mut got = vec![];
        let end = Instant::now() + LONG;
        while !heard.is_closed() && Instant::now() < end {
            CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, 0.05, true);
            got.extend(std::iter::from_fn(|| heard.try_recv().ok()));
        }
        // It ended with whoever told it, and let go of what it had.
        assert_eq!((got, heard.is_closed()), (vec![2, 4, 6], true));
    }

    pub fn another_thread_asks(_: MainThreadMarker) {
        let asks = |within| move || ask_on_main(within, |_| thread::current().id());
        assert_eq!(beside(asks(LONG)), Some(thread::current().id()));
        // This one waits for the answer, so it does not come to it.
        assert_eq!(thread::spawn(asks(SHORT)).join().unwrap(), None);
    }

    /// The settings, and over them a question of ours with its Yes.
    struct Windows {
        app: Arc<FakeElement>,
        field: Arc<FakeElement>,
        button: Arc<FakeElement>,
        yes: Arc<FakeElement>,
        /// How often one of them was asked on another thread.
        elsewhere: Arc<AtomicUsize>,
    }

    fn windows() -> Windows {
        let elsewhere = Arc::new(AtomicUsize::new(0));
        let new = |role: &str| {
            let elsewhere = elsewhere.clone();
            FakeElement::new(role).meanwhile(move || {
                if MainThreadMarker::new().is_none() {
                    elsewhere.fetch_add(1, Ordering::Relaxed);
                }
            })
        };
        let field = new("AXTextField").placed(Rect::new(10.0, 60.0, 100.0, 20.0)).writing();
        let button = new("AXButton").titled("My words").doing(&["AXPress"]);
        let button = button.placed(Rect::new(10.0, 10.0, 100.0, 20.0));
        let settings = new("AXWindow")
            .titled("Settings")
            .placed(Rect::new(0.0, 0.0, 300.0, 300.0));
        let settings = settings.around(&[field.clone(), button.clone()]);
        let yes = new("AXButton").titled("Yes").doing(&["AXPress"]);
        let yes = yes.placed(Rect::new(10.0, 10.0, 60.0, 20.0));
        let over = new("AXWindow").placed(Rect::new(0.0, 0.0, 300.0, 300.0));
        let over = over.with("AXIdentifier", Attribute::Text(OVERLAY_ID.into()));
        let over = over.around(std::slice::from_ref(&yes));
        let app = new("AXApplication").placed(Rect::new(0.0, 0.0, 300.0, 300.0));
        let listed = Attribute::Elements(vec![over.clone(), settings.clone()]);
        let app = app.around(&[settings.clone(), over.clone()]).with("AXWindows", listed);
        let app = app.with("AXMainWindow", Attribute::Element(settings));
        let app = app.with("AXFocusedWindow", Attribute::Element(over));
        let app = app.with("AXFocusedUIElement", Attribute::Element(yes.clone()));
        Windows {
            app,
            field,
            button,
            yes,
            elsewhere,
        }
    }

    fn ours(app: &Arc<FakeElement>, patience: Duration) -> Handle {
        Arc::new(Ours::new(app.clone(), patience))
    }

    fn titles(windows: &[Handle]) -> Vec<String> {
        windows
            .iter()
            .map(|window| window.text("AXTitle").unwrap_or_default())
            .collect()
    }

    const ON_BOTH: Point = Point::new(15.0, 15.0);

    pub fn dardo_tells_of_its_own_windows() {
        let all = windows();
        let (app, button) = (ours(&all.app, LONG), all.button.clone());
        beside(move || {
            // Where the user says yes is none of the agent's business.
            assert_eq!(titles(&app.windows()), ["Settings"]);
            assert_eq!(titles(&app.children()), ["Settings"]);
            assert!(app.focused().is_none() && app.element("AXFocusedWindow").is_none());
            assert!(app.at(ON_BOTH).is_none());
            let under = app.under(ON_BOTH).expect("what is beneath it");
            assert!(under.is(&*button) && button.is(&*under));

            // Each is one of ours, however it was found.
            let window = app.windows().remove(0);
            for found in [
                window.children().remove(1),
                under.clone(),
                under.parent().unwrap().children().remove(1),
            ] {
                assert!(found.is(&*button));
                assert!(
                    !found.can("AXPress") && !found.perform("AXPress"),
                    "that is for the user"
                );
            }
            assert_eq!(
                titles(&under.parent().unwrap().parent().unwrap().windows()),
                ["Settings"]
            );

            let found = window.children().remove(0);
            assert!(found.can_set("AXSelectedText") && !found.can_set("AXTitle"));
            assert!(found.set("AXSelectedText", Attribute::Text("Krisp".into())));
            assert!(!found.set("AXTitle", Attribute::Text("Krisp".into())));
            assert_eq!(found.value().as_deref(), Some("Krisp"));
        });
        assert_eq!(
            all.elsewhere.load(Ordering::Relaxed),
            0,
            "only this thread tells of them"
        );
        assert_eq!(all.field.done(), ["AXSelectedText = \"Krisp\""]);
        assert!(all.button.done().is_empty() && all.yes.done().is_empty());

        // It need not wait for itself.
        let app = ours(&all.app, LONG);
        assert_eq!(titles(&app.windows()), ["Settings"]);
        assert!(app.at(Point::new(15.0, 65.0)).is_none() && app.under(Point::new(15.0, 65.0)).unwrap().is(&*all.field));
    }

    pub fn while_it_is_busy_nobody_waits_for_long() {
        let all = windows();
        let (app, field) = (ours(&all.app, SHORT), ours(&all.field, SHORT));
        let asked = thread::spawn(move || {
            assert!(matches!(
                app.ask(&["AXRole", "AXTitle"])[..],
                [Err(Unanswered::NoReply), Err(Unanswered::NoReply)]
            ));
            assert!(app.at(ON_BOTH).is_none() && !field.can_set("AXValue"));
            assert!(
                field.set("AXValue", Attribute::Text("late".into())),
                "it comes all the same"
            );
        });
        asked.join().unwrap();
        let field = all.field.clone();
        beside(move || {
            let end = Instant::now() + LONG;
            while field.done().is_empty() && Instant::now() < end {
                thread::sleep(SHORT);
            }
        });
        assert_eq!(all.field.done(), ["AXValue = \"late\""]);

        // The desk of this Mac knows which app it is itself.
        let began = Instant::now();
        let me = std::process::id() as i32;
        thread::spawn(move || Mac.elements(me).text("AXRole")).join().unwrap();
        assert!(began.elapsed() >= Duration::from_secs(1), "it waited for this thread");
    }
}
