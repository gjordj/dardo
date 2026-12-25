//! The app and a brain of this program, with a Mac, a model and a user that
//! the tests play.

mod asked;
mod interrupted;
mod marked;
mod spoken;
mod theirs;
mod typed;
mod voice;
mod world;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dardo_app::testing::{FakeMac, FakeSound, LEFT};
use dardo_app::{Brains, Places, Ports, Settings, View, Wish, first_view};
use dardo_eyes::{Seen, Shot, Sight};
use dardo_hands::{Input, To};
use dardo_kernel::Job;
use dardo_kernel::config::Env;
use dardo_picture::Picture;
use dardo_protocol::brain::{Order, OrderLine};
use dardo_stage::testing::Read;
use dardo_stage::{Choices, Scene, Stage, Touch};
use dardo_system::testing::FakeElement;
use dardo_system::{Attribute, Desk as _, Mapping, Point, Rect};
use dardo_update::testing::FakeUpdates;
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::watch;
use tokio::time::sleep;

use crate::diary::Diary;

const EDITOR: i32 = 10;
const CHAT: i32 = 11;
const TERMINAL: i32 = 12;
const NOTES: i32 = 13;
const SCREEN: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);

/// Dardo as it runs, and what the user sees of it.
struct App {
    mac: Rc<FakeMac>,
    sound: Rc<FakeSound>,
    updates: Rc<FakeUpdates>,
    wishes: UnboundedSender<Wish>,
    touches: UnboundedSender<Touch>,
    view: watch::Receiver<View>,
    scene: watch::Receiver<Scene>,
    /// There is a tick where the model points in these tests.
    is_ticked: Rc<Cell<bool>>,
    _runs: Job<()>,
    /// What the screen shows.
    film: RefCell<Job<()>>,
    home: TempDir,
}

impl App {
    /// It is ready, and an editor with this button is in front.
    async fn start(settings: Settings, button: &str, brains: Rc<dyn Brains>, (home, env): (TempDir, Env)) -> App {
        let mac = Rc::new(FakeMac::with_two_displays());
        mac.desk.open_app(EDITOR, "Editor", "org.example.editor");
        mac.desk.open_window(1, EDITOR, SCREEN);
        mac.desk.describe(EDITOR, editor(button));
        let (sound, updates) = (Rc::<FakeSound>::default(), Rc::<FakeUpdates>::default());
        let ports = Ports {
            brains,
            mac: mac.clone(),
            sound: sound.clone(),
            updates: updates.clone(),
            diary: Rc::new(Diary::new(diary(&home))),
            places: Places {
                app: PathBuf::from("/Applications/Dardo.app"),
                folder: home.path().join("app"),
            },
            env,
        };
        let first = View {
            settings: Arc::new(settings),
            ..first_view("1.2.3", &ports.places)
        };
        let (wishes, wished) = unbounded_channel();
        let (touches, touched) = unbounded_channel();
        let (seen, view) = watch::channel(first);
        let (stage, scene) = Stage::new(Choices::default(), now());
        let runs = Job::spawn(dardo_app::run(ports, wished, seen, stage, touched));
        let is_ticked = Rc::<Cell<bool>>::default();
        let screen = Job::spawn(film(mac.clone(), is_ticked.clone()));
        let app = App {
            mac,
            sound,
            updates,
            wishes,
            touches,
            view,
            scene,
            is_ticked,
            _runs: runs,
            film: screen.into(),
            home,
        };
        app.until(|view| view.asks).await;
        app.wishes.send(Wish::Agree(true)).unwrap();
        app.until(|view| view.doing.is_some()).await;
        app
    }

    /// However long that takes on a busy Mac. Cargo names a test that waits for
    /// what never comes.
    async fn until(&self, is_so: impl FnMut(&View) -> bool) -> View {
        let mut view = self.view.clone();
        view.wait_for(is_so).await.expect("the app runs").clone()
    }

    async fn is_asked(&self) {
        self.sees(|read| read.asks.is_some()).await;
    }

    /// Something is about to happen by itself.
    async fn is_told(&self) {
        self.sees(|read| read.notice.is_some()).await;
    }

    async fn sees(&self, that: fn(&Read) -> bool) {
        let mut scene = self.scene.clone();
        let that = |scene: &Scene| that(&scene.read(now()));
        // Whoever holds the scene that it finds holds up the stage.
        drop(scene.wait_for(that).await.expect("the app runs"));
    }

    /// An app comes to the front, and what has the keys in it is such an
    /// element.
    fn brings(&self, pid: i32, name: &str, bundle: &str, focused: &str) {
        let desk = &self.mac.desk;
        let focused = Attribute::Element(FakeElement::new(focused).of(pid).titled(name));
        let app = FakeElement::new("AXApplication").of(pid);
        desk.open_app(pid, name, bundle);
        desk.open_window(pid as u32, pid, SCREEN);
        desk.describe(pid, app.with("AXFocusedUIElement", focused));
    }

    /// What it typed, and the keys that it pressed.
    fn keys(&self) -> Vec<String> {
        let sent = self.mac.sent.sent().into_iter();
        let keys = sent.filter_map(|(input, _)| match input {
            Input::Text(text) => Some(text),
            Input::KeyDown(key) => Some(key.into()),
            _ => None,
        });
        keys.collect()
    }

    /// Where it clicked, and what for: `To::Nowhere` in a dry run.
    fn clicks(&self) -> Vec<(Point, To)> {
        let sent = self.mac.sent.sent().into_iter();
        let presses = sent.filter_map(|(input, to)| match input {
            Input::Down { at, .. } => Some((at, to)),
            _ => None,
        });
        presses.collect()
    }
}

/// By the clock of the app, which stands still in some of these tests.
fn now() -> Instant {
    tokio::time::Instant::now().into_std()
}

/// The lines that ran.
fn done(order: &Order) -> Vec<&str> {
    let ran = order.did.iter().filter(|did| did.how == OrderLine::OK);
    ran.map(|did| &*did.line).collect()
}

fn diary(home: &TempDir) -> PathBuf {
    home.path().join("app/diary.txt")
}

/// An editor whose only button says this.
fn editor(button: &str) -> Arc<FakeElement> {
    let element = |role| FakeElement::new(role).of(EDITOR);
    let area = Rect::new(40.0, 30.0, 80.0, 20.0);
    let button = element("AXButton").titled(button).placed(area).doing(&["AXPress"]);
    let window = element("AXWindow").placed(SCREEN).around(&[button]);
    element("AXApplication").with("AXWindows", Attribute::Elements(vec![window]))
}

/// The windows of the editor, half as large, and never twice the same: as with
/// a clock in a corner. Where the model clicks nothing changes, until they tick
/// something there.
async fn film(mac: Rc<FakeMac>, is_ticked: Rc<Cell<bool>>) {
    let mapping = Mapping {
        width: 200,
        height: 100,
        display: LEFT,
        area: SCREEN,
    };
    let pictures = [false, true].map(|is_ticked| {
        [90, 200].map(|clock| {
            let mut picture = Picture {
                width: 200,
                height: 100,
                rgb: vec![90; 200 * 100 * 3],
            };
            picture.rgb[90 * 200 * 3..].fill(clock);
            if is_ticked {
                (16..24).for_each(|y| picture.rgb[(y * 200 + 36) * 3..][..8 * 3].fill(250));
            }
            picture.to_jpeg(80)
        })
    });
    let (editor, process) = (mac.desk.apps().remove(0), mac.desk.process(EDITOR).unwrap());
    let mut watches = 0;
    for clock in [0, 1].into_iter().cycle() {
        let looks_at = mac.looks_at();
        if mac.looked() > watches {
            watches = mac.looked();
            if matches!(looks_at, Some(Sight::App(_))) {
                mac.see(Seen::Bound(editor.clone(), process));
            }
        }
        if looks_at.is_some() {
            mac.see(Seen::Shot(Shot {
                jpeg: pictures[usize::from(is_ticked.get())][clock].clone(),
                mapping,
                windows: None,
                changed: None,
                captured: now(),
            }));
        }
        sleep(Duration::from_millis(20)).await;
    }
}
