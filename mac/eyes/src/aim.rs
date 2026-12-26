//! Keeps the camera on what the pictures should show, while windows move,
//! displays change and Dardo's own windows come and go.

use std::collections::BTreeSet;
use std::process;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dardo_system::{App, Desk, OwnWindows, Process, Rect, Window};

use crate::audience::End;
use crate::camera::{Camera, Live, Refused};
use crate::closed::{Closed, seen_of};
use crate::pixels::windows_in;
use crate::plan::{Subject, View, display_of, windows_of};
use crate::seen::{Lost, Sight};

/// From one change to the next while there is always another one: each costs
/// pictures.
pub(crate) const PAUSE: Duration = Duration::from_secs(1);
/// A window that stays where it is for so long has arrived. One that opens
/// grows until then.
const RESTS: Duration = Duration::from_millis(40);

pub(crate) struct Aim<C> {
    sight: Sight,
    longest: u32,
    desk: Arc<dyn Desk>,
    own: OwnWindows,
    closed: Closed,
    camera: C,
    shown: Option<Shown>,
}

struct Shown {
    view: View,
    /// This run of the app, and no other one with its id.
    app: Option<Process>,
    /// `None`: the camera could not follow, and nobody knows what it shows.
    live: Option<Live>,
    /// When it was last told what to show.
    told: Instant,
    moving: Option<Moving>,
}

/// The windows of the app are not where the camera looks.
struct Moving {
    to: View,
    /// Since when they are there.
    there: Instant,
    /// Since when they are on their way.
    since: Instant,
}

impl Moving {
    fn on(before: Option<Moving>, to: &View, now: Instant) -> Moving {
        let since = before.as_ref().map_or(now, |before| before.since);
        let same = before.filter(|before| before.to == *to);
        Moving {
            to: to.clone(),
            there: same.map_or(now, |same| same.there),
            since,
        }
    }

    /// When to look there: they have arrived by then, or it takes too long.
    fn ends(&self) -> Instant {
        (self.there + RESTS).min(self.since + PAUSE)
    }
}

pub(crate) enum Start {
    Screen,
    App(App, Process),
    /// The app has no window yet.
    Nothing,
}

pub(crate) enum Aimed {
    /// Pictures show this.
    At(Box<Target>),
    /// They will: those taken so far do not.
    Soon,
    /// It is too early to change them again.
    Later,
    /// The camera did not take it.
    Refused,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Target {
    pub view: View,
    pub app: Option<Process>,
    /// Those of the app. `None`: everything on the display may be seen.
    pub windows: Option<Vec<Rect>>,
    /// What there is to see of the apps that Dardo does not look into.
    pub closed: Vec<Rect>,
    /// The windows of all others in a picture of the screen, the front one first. One of an app alone has none.
    pub others: Vec<Window>,
    /// Older pictures can be of something else.
    pub since: Instant,
}

impl Target {
    /// No window of the app is there to see.
    pub fn is_empty(&self) -> bool {
        let windows = self.windows.as_ref();
        windows.is_some_and(|windows| windows_in(windows, self.view.mapping).is_empty())
    }
}

impl<C: Camera> Aim<C> {
    pub fn new(sight: Sight, longest: u32, desk: Arc<dyn Desk>, own: OwnWindows, camera: C) -> Aim<C> {
        Aim {
            sight,
            longest,
            desk,
            own,
            closed: Closed::default(),
            camera,
            shown: None,
        }
    }

    pub fn is_set(&self) -> bool {
        self.shown.is_some()
    }

    #[cfg(test)]
    pub fn camera(&mut self) -> &mut C {
        &mut self.camera
    }

    /// One picture of what is shown, whatever the stream does.
    pub fn snap(&mut self, now: Instant) {
        self.camera.snap(now);
    }

    /// Looks for what to show, and shows it.
    pub fn find(&mut self, now: Instant) -> Result<Start, Refused> {
        let target = self.target(now);
        let (view, app) = match (&self.sight, target) {
            (_, Some(target)) => target,
            (Sight::App(_), None) => return Ok(Start::Nothing),
            (Sight::Screen(_), None) => return Err(Refused::Gone),
        };
        let live = match self.camera.show(&view) {
            Ok(live) => live,
            // Its window closed just now.
            Err(Refused::Gone) if app.is_some() => return Ok(Start::Nothing),
            Err(why) => return Err(why),
        };
        self.shown = Some(Shown {
            view,
            app: app.as_ref().map(|(_, process)| *process),
            live: Some(live),
            told: now,
            moving: None,
        });
        Ok(app.map_or(Start::Screen, |(app, process)| Start::App(app, process)))
    }

    fn target(&mut self, now: Instant) -> Option<(View, Option<(App, Process)>)> {
        let displays = self.desk.displays();
        let main = displays.first().copied();
        match &self.sight {
            Sight::Screen(id) => {
                let wanted = |id| displays.iter().find(|display| display.id == id).copied();
                let display = id.map_or(main, wanted)?;
                let all = self.desk.windows();
                let closed = self.closed.among(&all, &*self.desk, now);
                let view = View::of_screen(display, shown_of_us(&self.own, &all), self.longest);
                Some((view.but_apps(closed), None))
            }
            Sight::App(name) => {
                let app = match process_id(name) {
                    Some(pid) => self.desk.running(pid),
                    None => self.desk.app(name),
                }?;
                let process = self.desk.process(app.pid)?;
                let all = self.desk.windows();
                let windows = windows_of(app.pid, &all);
                let display = display_of(&windows, &displays).or(main)?;
                let view = View::of_app(app.pid, &windows, display, self.longest)?;
                Some((view.without(over_the_screen(app.pid, &all)), Some((app, process))))
            }
        }
    }

    /// When to follow again: no picture tells that a window has arrived.
    pub fn due(&self) -> Option<Instant> {
        self.shown.as_ref()?.moving.as_ref().map(Moving::ends)
    }

    /// Points the camera anew when it has to.
    pub fn follow(&mut self, now: Instant) -> Result<Aimed, End> {
        self.app_runs()?;
        let Some(shown) = &mut self.shown else {
            return Ok(Aimed::Later);
        };
        let before = shown.moving.take();
        let displays = self.desk.displays();
        if displays.is_empty() {
            // They are asleep, and wake up as they were.
            return Ok(Aimed::Later);
        }
        let all = self.desk.windows();
        let closed = self.closed.among(&all, &*self.desk, now);
        let (wanted, windows) = match shown.app {
            Some(app) => {
                let windows = windows_of(app.pid, &all);
                let view = shown.view.follow(app.pid, &windows, &displays, self.longest);
                (view.without(over_the_screen(app.pid, &all)), Some(windows))
            }
            None => {
                let same = displays.iter().find(|display| display.id == shown.view.display.id);
                let display = *same.ok_or(Refused::Gone)?;
                let view = View::of_screen(display, shown_of_us(&self.own, &all), self.longest);
                (view.but_apps(closed.clone()), None)
            }
        };
        let hides_us = shown.live.is_some_and(|live| live.hides_us) || !shows_us(&wanted, &*self.desk);
        // Of the same thing, though maybe not all of it.
        let is_fine = |_: &Live| hides_us && wanted.of == shown.view.of && wanted.display == shown.view.display;
        if let Some(live) = shown.live.filter(is_fine) {
            if wanted != shown.view {
                shown.moving = Some(Moving::on(before, &wanted, now)).filter(|moving| now < moving.ends());
            }
            if wanted == shown.view || shown.moving.is_some() {
                let (is_alone, display) = (shown.app.is_some(), shown.view.display.area);
                let is_another = |window: &Window| {
                    !is_alone && !closed.contains(&window.pid) && window.area.common(display).is_some()
                };
                return Ok(Aimed::At(Box::new(Target {
                    view: shown.view.clone(),
                    app: shown.app,
                    closed: match shown.app {
                        Some(app) if !closed.contains(&app.pid) => vec![],
                        Some(_) => windows.clone().unwrap_or_default(),
                        None => seen_of(&closed, &all),
                    },
                    others: all.into_iter().filter(is_another).collect(),
                    windows,
                    since: live.since,
                })));
            }
        } else if now < shown.told + PAUSE {
            return Ok(Aimed::Later);
        }
        shown.told = now;
        shown.live = match self.camera.show(&wanted) {
            Ok(live) => Some(live),
            Err(Refused::NotAllowed) => return Err(Refused::NotAllowed.into()),
            Err(Refused::Gone | Refused::Failed) => None,
        };
        if shown.live.is_none() {
            return Ok(Aimed::Refused);
        }
        shown.view = wanted;
        Ok(Aimed::Soon)
    }

    pub fn app_runs(&self) -> Result<(), End> {
        let app = self.shown.as_ref().and_then(|shown| shown.app);
        if app.is_none_or(|app| self.desk.process(app.pid) == Some(app)) {
            return Ok(());
        }
        // Its name can be found again. Its process id would be somebody else.
        let is_by_name = matches!(&self.sight, Sight::App(name) if process_id(name).is_none());
        Err(End::lost(Lost::AppEnded, is_by_name))
    }
}

fn process_id(name: &str) -> Option<i32> {
    name.parse().ok()
}

/// What a picture of the screen has of Dardo itself: the drawings that the
/// agent may see, and every window that is one like those of any other app.
fn shown_of_us(own: &OwnWindows, windows: &[Window]) -> BTreeSet<u32> {
    let us = process::id() as i32;
    let windows = windows.iter().filter(|window| window.pid == us);
    let like_any_other = windows.filter(|window| !window.is_overlay() && !window.is_icon());
    let drawings = own.drawings().into_iter();
    drawings.chain(like_any_other.map(|window| window.id)).collect()
}

/// What a picture of that app alone does not have: when it is Dardo itself, all
/// that it shows over the screen.
fn over_the_screen(pid: i32, windows: &[Window]) -> BTreeSet<u32> {
    let its_own = windows.iter().filter(|window| window.pid == pid);
    let over = its_own.filter(|window| window.is_overlay());
    over.map(|window| window.id).collect()
}

/// Whether a window of Dardo itself is open that this view should not have.
fn shows_us(view: &View, desk: &dyn Desk) -> bool {
    let Subject::Screen { but_show, .. } = &view.of else {
        return false;
    };
    let us = process::id() as i32;
    let windows = desk.windows();
    windows
        .iter()
        .any(|window| window.pid == us && !but_show.contains(&window.id))
}
