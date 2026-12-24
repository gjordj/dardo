//! Dardo's own windows on this Mac, with the hands and the eyes of the
//! program: they open by their names, the pictures show them, and a line clicks,
//! types and scrolls there as in any other app.
//!
//! `DARDO_MAC=1 cargo test -p dardo-mac --test own_windows`
//!
//! It needs the permissions of the app, for the terminal that runs it.

#[cfg(not(target_os = "macos"))]
fn main() {}

/// The very ones of the program.
#[cfg(target_os = "macos")]
#[allow(unused_imports)]
#[path = "../src/mac.rs"]
mod mac;

#[cfg(target_os = "macos")]
fn main() {
    dardo_system::testing::on_this_mac("it opens the windows of Dardo and works in them", own_windows::try_all);
}

#[cfg(target_os = "macos")]
mod own_windows {
    use std::collections::BTreeSet;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use std::{fs, process, thread};

    use dardo_app::{Mac as _, Places, Running, View, Wish, first_view};
    use dardo_eyes::{Scope as Whose, Seen, Shot, Sight, is_unanswered, search, under};
    use dardo_hands::{Action, Hands, Layout, Order, Scope};
    use dardo_lines::Button;
    use dardo_lines::itself::BUNDLE;
    use dardo_protocol::Mode;
    use dardo_protocol::brain::{self, AxElement, By, End};
    use dardo_system::{App, Desk, Mapping, OwnWindows, Point, Rect, ask_on_main};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
    use tokio::sync::watch;
    use tokio::time::sleep;

    use crate::mac::{self, Mac};

    const KEEP: &str = "Keep what I ask, what came of it and small pictures, for 14 days";
    const MUTE: &str = "Mute and unmute";

    /// Everything here takes less, also on a busy Mac.
    const PATIENCE: Duration = Duration::from_secs(8);
    /// macOS can take minutes to say that a recording has started.
    const ANSWERS_WITHIN: Duration = Duration::from_secs(300);

    pub fn try_all() {
        let main = MainThreadMarker::new().unwrap();
        let home = tempfile::tempdir().unwrap();
        let places = Places {
            app: home.path().join("Dardo.app"),
            folder: home.path().into(),
        };
        let own = OwnWindows::default();
        let (layout, _following) = Layout::follow(main);
        let (asks, asked) = unbounded_channel();
        let hands = mac::hands(layout, own.clone(), asks).unwrap();
        let (wishes, wished) = unbounded_channel();
        let (tell, view) = watch::channel(View {
            orders: Arc::new((0..60).map(order).collect()),
            ..first_view("0.0.0", &places)
        });
        let note = home.path().join("switched-on.json");
        // Without it the program ends by itself, and then all is well.
        let _runs = tell.clone();
        thread::spawn(move || {
            let _runs = _runs;
            let work = || {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
                runtime.unwrap().block_on(try_them(hands, own, note, wished, tell));
            };
            // Whatever comes of it, the eyes are closed after that.
            let is_well = catch_unwind(AssertUnwindSafe(work)).is_ok();
            wait_for_macos();
            process::exit(i32::from(!is_well));
        });
        dardo_ui::run(main, view, wishes, asked, || {});
    }

    /// It stops no recording that it has yet to answer for. Without this program
    /// nobody would stop it later, and it goes on until the Mac starts again.
    fn wait_for_macos() {
        // Nobody works in the windows any more, and this can take minutes.
        ask_on_main(PATIENCE, |main| NSApplication::sharedApplication(main).hide(None));
        let start = Instant::now();
        while is_unanswered() && start.elapsed() < ANSWERS_WITHIN {
            thread::sleep(Duration::from_millis(100));
        }
        let ends = if is_unanswered() {
            "goes on without us: macOS does not answer"
        } else {
            "has ended"
        };
        println!("{:>8.2?}  the recording {ends}", start.elapsed());
    }

    /// The last one is the first in the list.
    fn order(n: u32) -> brain::Order {
        brain::Order {
            at: 1_790_000_000.0 - 3600.0 * f64::from(n),
            said: format!("Book the train number {n}"),
            by: By::Voice,
            who: None,
            app: None,
            did: vec![],
            ended: End::Done,
            why: None,
            took_ms: 2400,
        }
    }

    /// Where a picture is another one than the one before, on the screens.
    fn change(shot: &Shot) -> Option<(Instant, Rect)> {
        let [x, y, w, h] = shot.changed?.map(|pixels| pixels as f64);
        let (from, to) = (shot.mapping.on_screen(x, y), shot.mapping.on_screen(x + w, y + h));
        Some((shot.captured, Rect::new(from.x, from.y, to.x - from.x, to.y - from.y)))
    }

    /// The app in front, when it has a window.
    fn with_a_window(world: &mut World) -> Option<App> {
        let front = world.desk.front()?;
        let mut windows = world.desk.windows().into_iter();
        windows
            .any(|window| window.is_ordinary() && window.pid == front.pid)
            .then_some(front)
    }

    struct World {
        mac: Mac,
        desk: Arc<dyn Desk>,
        _eyes: Running,
        seen: UnboundedReceiver<Seen>,
        wished: UnboundedReceiver<Wish>,
        view: watch::Sender<View>,
        /// The last picture.
        shot: Option<Shot>,
        /// What changed on the screen, and when.
        changes: Vec<(Instant, Rect)>,
    }

    async fn try_them(
        hands: Hands,
        own: OwnWindows,
        note: std::path::PathBuf,
        wished: UnboundedReceiver<Wish>,
        view: watch::Sender<View>,
    ) {
        let mac = Mac::new(hands, own, note);
        let desk = mac.desk();
        let (eyes, seen) = mac.watch(Sight::Screen(None));
        let mut world = World {
            mac,
            desk,
            _eyes: eyes,
            seen,
            wished,
            view,
            shot: None,
            changes: vec![],
        };
        world.until("a picture", |world| world.shot.as_ref().map(drop)).await;
        // The front goes back to an app with a window. On a Mac that nobody works
        // on there is none.
        if with_a_window(&mut world).is_none() {
            let _ = process::Command::new("open").arg("/Applications").status();
        }
        let before = Some(world.until("an app with a window", with_a_window).await);

        let start = Instant::now();
        world.open("Dardo settings", Mode::Drive).await;
        let window = world.in_front("General").await;
        world.shows(window, start).await;
        world.look("settings");
        let page = world.finds("Privacy").await;
        assert_eq!(world.click(&page, true).await, Ok(()));
        world.in_front("Privacy").await;
        println!("a click in the list opens a page");
        let switch = world.finds(KEEP).await;
        assert_eq!(
            world.owner(&switch).as_deref(),
            Some(BUNDLE),
            "the brain asks before it changes"
        );
        let was = world.view.borrow().settings.record;
        assert_eq!(world.click(&switch, false).await, Err("stale_target".into()));
        assert_eq!(world.click(&switch, true).await, Ok(()));
        world
            .until("the switch", |world| {
                let is_on = world.view.borrow().settings.record;
                (is_on != was).then_some(())
            })
            .await;
        println!("a click in the settings counts");

        let start = Instant::now();
        world.open("the history of Dardo", Mode::Drive).await;
        let window = world.in_front("History").await;
        world.shows(window, start).await;
        let first = world.finds("Book the train number 1").await;
        let down = Action::Scroll {
            at: world.place(&first),
            by: (0.0, 300.0),
            reach: None,
        };
        assert_eq!(world.act(down, true).await, Ok(()));
        world
            .until("the scrolling", |world| {
                let now = world.find("Book the train number 1");
                now.is_none_or(|now| now.y < first.y).then_some(())
            })
            .await;
        let field = world.finds("Search").await;
        assert_eq!(world.click(&field, true).await, Ok(()));
        assert_eq!(world.act(Action::Type("number 42".into()), true).await, Ok(()));
        world.finds("Book the train number 42").await;
        world.is_gone("Book the train number 2").await;
        world.look("history");
        println!("the history scrolls and searches");

        world.open("my words in Dardo", Mode::Drive).await;
        world.in_front("My words").await;
        let field = world.finds("Add a word").await;
        assert_eq!(world.click(&field, true).await, Ok(()));
        assert_eq!(world.act(Action::Type("Byron".into()), true).await, Ok(()));
        let enter = Action::Press(vec!["return"]);
        assert_eq!(world.act(enter, true).await, Ok(()));
        world.finds("Remove Byron").await;
        println!("a word comes to the others");

        world.open("the Dardo menu", Mode::Drive).await;
        let settings = world.finds("Open the settings").await;
        world.look("box");
        // While a menu is open the main thread does nothing else.
        let keys = world.finds(MUTE).await;
        assert_eq!(world.click(&keys, true).await, Ok(()));
        let other = world.finds("Other keys…").await;
        world.look("menu");
        assert_eq!(world.click(&other, true).await, Ok(()));
        world.finds("Press the keys").await;
        world.look("press");
        assert_eq!(world.run(Order::Cancel { any: false }, Mode::Drive, true).await, Ok(()));
        world.is_gone("Press the keys").await;
        let nothing = world.run(Order::Cancel { any: false }, Mode::Drive, true).await;
        assert_eq!(nothing, Err("nothing_to_cancel".into()));
        println!("a menu in the box opens, and cancel takes back what they ask");
        assert_eq!(world.click(&settings, true).await, Ok(()));
        // The page of the settings that they looked at last.
        world.in_front("Privacy").await;
        println!("the box under the icon opens and works");

        // All of them are one window.
        world.close("Privacy").await;
        world
            .until(&format!("the app from before, {before:?}"), |world| {
                (world.desk.front() == before).then_some(())
            })
            .await;
        world.open("Dardo settings", Mode::Background).await;
        assert_eq!(world.desk.front(), before, "in the background it stays behind");
        println!("all of it works");
    }

    impl World {
        /// What came since the last time, as the app takes it.
        fn catch_up(&mut self) {
            while let Ok(seen) = self.seen.try_recv() {
                match seen {
                    Seen::Shot(shot) => {
                        self.changes.extend(change(&shot));
                        self.shot = Some(shot);
                    }
                    Seen::Lost { why, .. } => panic!("the eyes are gone: {why}"),
                    Seen::Held(why) => println!("held: {why:?}"),
                    Seen::Bound(..) => {}
                }
            }
            while let Ok(wish) = self.wished.try_recv() {
                if let Wish::Change(change) = wish {
                    self.view.send_modify(|view| change(Arc::make_mut(&mut view.settings)));
                }
            }
        }

        async fn until<T>(&mut self, what: &str, mut is_so: impl FnMut(&mut World) -> Option<T>) -> T {
            let start = Instant::now();
            loop {
                self.catch_up();
                if let Some(found) = is_so(self) {
                    println!("{:>8.2?}  {what}", start.elapsed());
                    return found;
                }
                if start.elapsed() > PATIENCE {
                    self.look("missing");
                    let front = self.desk.front();
                    panic!("{what} does not come, {front:?} is in front: {:?}", self.names());
                }
                sleep(Duration::from_millis(20)).await;
            }
        }

        async fn run(&mut self, order: Order, mode: Mode, own: bool) -> Result<(), String> {
            let scope = Scope { mode, app: None, own };
            let done = self.mac.hands().run(order, scope).await;
            self.catch_up();
            done.map(drop).map_err(|refused| refused.error.into())
        }

        async fn act(&mut self, action: Action, own: bool) -> Result<(), String> {
            self.run(Order::Act(action), Mode::Drive, own).await
        }

        async fn click(&mut self, element: &AxElement, own: bool) -> Result<(), String> {
            let click = Action::Click {
                at: self.place(element),
                button: Button::Left,
                count: 1,
            };
            self.act(click, own).await
        }

        async fn open(&mut self, name: &str, mode: Mode) {
            let start = Instant::now();
            assert_eq!(self.run(Order::Open(name.into()), mode, true).await, Ok(()), "{name}");
            println!("{:>8.2?}  open \"{name}\"", start.elapsed());
        }

        fn picture(&self) -> Mapping {
            self.shot.as_ref().unwrap().mapping
        }

        /// The middle of an element.
        fn place(&self, element: &AxElement) -> Point {
            let (x, y) = (element.x + element.w / 2, element.y + element.h / 2);
            self.picture().on_screen(x as f64, y as f64)
        }

        fn whose(&self) -> Whose {
            let front = self.desk.front().map(|app| app.pid);
            Whose::Screen { front }
        }

        fn listed(&self) -> Vec<AxElement> {
            search(&*self.desk, self.whose(), self.picture(), false).0
        }

        /// The app that gets a click there.
        fn owner(&self, element: &AxElement) -> Option<String> {
            under(&*self.desk, self.whose(), self.place(element), self.picture())?.app
        }

        /// Of our own, for whoever reads why something is missing.
        fn names(&self) -> BTreeSet<String> {
            let ours = Whose::App(process::id() as i32);
            let (listed, _) = search(&*self.desk, ours, self.picture(), false);
            listed.into_iter().filter_map(|one| one.title.or(one.label)).collect()
        }

        fn find(&self, name: &str) -> Option<AxElement> {
            let is_it = |one: &AxElement| {
                [&one.title, &one.label, &one.placeholder, &one.value]
                    .into_iter()
                    .flatten()
                    .any(|words| words.starts_with(name))
            };
            // The control and not its label, which has the same words.
            let mut found: Vec<_> = self.listed().into_iter().filter(is_it).collect();
            found.sort_by_key(|one| one.role == "AXStaticText");
            found.into_iter().next()
        }

        async fn finds(&mut self, name: &str) -> AxElement {
            self.until(name, |world| world.find(name)).await
        }

        async fn is_gone(&mut self, name: &str) {
            let gone = format!("no more of \"{name}\"");
            self.until(&gone, |world| world.find(name).is_none().then_some(()))
                .await;
        }

        /// The title of the window of ours that gets the keys when we have them.
        fn focused(&self) -> Option<String> {
            let us = process::id() as i32;
            self.desk.elements(us).element("AXFocusedWindow")?.text("AXTitle")
        }

        /// The window of ours that has the keys.
        async fn in_front(&mut self, title: &str) -> Rect {
            let us = process::id() as i32;
            self.until(title, |world| {
                let windows = world.desk.windows();
                let first = windows.iter().find(|window| window.is_ordinary())?;
                let has_keys = world.desk.front().is_some_and(|app| app.pid == us);
                (first.pid == us && has_keys && world.focused()? == title).then_some(first.area)
            })
            .await
        }

        /// A picture has changed where the window came up.
        async fn shows(&mut self, window: Rect, start: Instant) {
            let is_it = |(at, place): &(Instant, Rect)| *at > start && place.contains(window.center());
            self.until("in the picture", |world| world.changes.iter().any(is_it).then_some(()))
                .await;
        }

        async fn close(&mut self, title: &str) {
            let red = self
                .until("its red button", |world| {
                    let us = process::id() as i32;
                    let window = world.desk.elements(us).element("AXFocusedWindow")?;
                    window.element("AXCloseButton")?.facts()?.area
                })
                .await;
            let at = red.center();
            let click = Action::Click {
                at,
                button: Button::Left,
                count: 1,
            };
            assert_eq!(self.act(click, true).await, Ok(()));
            // The next one could open before the button has come up again.
            let is_closed = |world: &mut World| (world.focused().as_deref() != Some(title)).then_some(());
            self.until("it is closed", is_closed).await;
        }

        /// For a person to look at, in the folder that they name.
        fn look(&self, name: &str) {
            let folder = std::env::var_os("DARDO_PICTURES");
            if let (Some(folder), Some(shot)) = (folder, &self.shot) {
                let _ = fs::write(std::path::Path::new(&folder).join(format!("{name}.jpg")), &shot.jpeg);
            }
        }
    }
}
