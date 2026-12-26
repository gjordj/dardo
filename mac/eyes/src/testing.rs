//! For tests of the whole program: what they draw goes the way of the real screen, from its pixels to the picture that
//! leaves.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use dardo_system::{Desk, Mapping, OwnWindows, Point};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::aim::Aim;
use crate::audience::Audience;
use crate::camera::{Camera, Live, Pixels, Refused};
use crate::pace::Pace;
use crate::pixels::{Plane, Planes};
use crate::plan::View;
use crate::secrets::played::{Errands, Played, run};
use crate::seen::{Seen, Sight};
use crate::watcher::{Event, Watcher};

/// In a second, while nobody works.
const PICTURES: u32 = 4;
const QUALITY: u8 = 91;
/// Neither blue nor red.
const GREY: u8 = 128;

pub struct Screen {
    watcher: Watcher<Easel, Played>,
    desk: Arc<dyn Desk>,
    errands: Errands,
    on: Rc<On>,
}

/// What the camera is told, for whoever draws.
struct On {
    now: Cell<Instant>,
    shows: Cell<Option<Mapping>>,
}

struct Easel(Rc<On>);

struct Drawn {
    width: usize,
    height: usize,
    light: Vec<u8>,
    colours: Vec<u8>,
}

impl Screen {
    /// And what leaves of it. The longer side of a picture has at most `longest` pixels.
    pub fn new(sight: Sight, longest: u32, desk: Arc<dyn Desk>, now: Instant) -> (Screen, UnboundedReceiver<Seen>) {
        let (told, seen) = unbounded_channel();
        let audience = Audience {
            seen: told,
            is_gone: Arc::new(AtomicBool::new(false)),
        };
        let on = Rc::new(On {
            now: Cell::new(now),
            shows: Cell::default(),
        });
        let looker = Played {
            desk: desk.clone(),
            errands: Errands::default(),
        };
        let errands = looker.errands.clone();
        let aim = Aim::new(sight, longest, desk.clone(), OwnWindows::default(), Easel(on.clone()));
        let pace = Pace::new(PICTURES, Box::new(|| None));
        let screen = Screen {
            watcher: Watcher::new(aim, pace, looker, desk.clone(), audience, QUALITY, now),
            desk,
            errands,
            on,
        };
        (screen, seen)
    }

    /// `light`: how bright it is at each place now.
    pub fn shows(&mut self, light: impl Fn(Point) -> u8, now: Instant) {
        self.on.now.set(now);
        // How it ends is told to whoever sees the pictures.
        let _ = self.watcher.wake(now);
        self.runs_errands(now);
        let Some(mapping) = self.on.shows.get() else { return };
        let picture = Event::Picture {
            pixels: Drawn::new(mapping, light),
            at: now,
            is_new: true,
        };
        let _ = self.watcher.take(picture, now);
        self.runs_errands(now);
    }

    fn runs_errands(&mut self, now: Instant) {
        let errands = self.errands.take();
        for found in errands.into_iter().flat_map(|errand| run(errand, &*self.desk)) {
            let _ = self.watcher.take(Event::Found(found, now), now);
        }
    }
}

impl Camera for Easel {
    type Pixels = Drawn;

    fn show(&mut self, view: &View) -> Result<Live, Refused> {
        self.0.shows.set(Some(view.mapping));
        Ok(Live {
            since: self.0.now.get(),
            hides_us: true,
        })
    }

    /// The next one comes by itself.
    fn snap(&mut self, _: Instant) {}
}

impl Drawn {
    fn new(mapping: Mapping, light: impl Fn(Point) -> u8) -> Drawn {
        let (width, height) = (mapping.width as usize, mapping.height as usize);
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (x as f64 + 0.5, y as f64 + 0.5)));
        Drawn {
            width,
            height,
            light: places.map(|(x, y)| light(mapping.on_screen(x, y))).collect(),
            colours: vec![GREY; width.next_multiple_of(2) * height.div_ceil(2)],
        }
    }
}

impl Pixels for Drawn {
    fn read<T>(&self, read: impl FnOnce(Planes) -> T) -> Option<T> {
        let plane = |bytes, stride| Plane { bytes, stride };
        Some(read(Planes {
            width: self.width,
            height: self.height,
            light: plane(&self.light, self.width),
            colours: plane(&self.colours, self.width.next_multiple_of(2)),
        }))
    }
}
