//! A line that opens something. It is done once that is in front: until then a
//! picture shows what was there before, and keys go astray.
//!
//! A call or an update can come up meanwhile. So only a window that says what
//! it is of counts at once. After any other the brain has to look first: a line
//! that it wrote before that does not run.

use std::time::{Duration, Instant};

use dardo_lines::Command;
use dardo_picture::Picture;
use dardo_protocol::brain::AxElement;
use dardo_protocol::{Mode, NotDone, WireCommand};
use serde_json::{Map, Value};

use super::Client;
use super::looking::LOOK_AGAIN;
use crate::backend::{Window, Windows};
use crate::places::Place;

/// How long an app may take to come to the front. The brain waits for longer.
pub(super) const STARTS_WITHIN: Duration = Duration::from_secs(10);

/// How long to look for a link, a folder or a page of the settings. The window
/// that shows it can have been in front already, and then nothing tells. And how
/// long any other new window waits for that of an app.
pub(super) const SHOWS_WITHIN: Duration = Duration::from_secs(2);

pub(super) struct Opening {
    pub cmd_id: String,
    pub line: Command,
    place: Place,
    /// What stood there before. `None`: this system tells nobody.
    before: Option<Windows>,
    /// And how it looked.
    looked: Option<Picture>,
    /// It came up behind another one, and was brought to the front.
    brought: Option<u64>,
    since: Instant,
    /// When to look for it next.
    pub next: Instant,
}

/// How far it has got.
#[derive(Debug, PartialEq)]
enum Step {
    There,
    NotYet,
    Behind(u64),
}

impl Client {
    /// Its answer is that of [`Client::heed_the_opening`], but for what never
    /// gets that far.
    pub(super) fn open(&mut self, name: &str, line: &Command, order: &WireCommand) -> Result<(), String> {
        let app = self.terms.scope.app();
        let is_it = |name: &str| app.is_none_or(|app| program(app) == program(name));
        let places = self.backends.desk.places();
        let place = match places.find(name) {
            Ok(Place::App(found)) if found.names.iter().chain(&found.also).any(|name| is_it(name)) => Place::App(found),
            Ok(place) if app.is_none() => place,
            Err(why) if app.is_none() => return Err(why),
            // Whoever may use a single app hears of no other.
            _ if !is_it(name) => return Err(NotDone::OffTargetApp.as_str().into()),
            // It runs, whatever this computer calls it.
            _ => return Ok(()),
        };
        // In the background it stays where it is.
        if self.terms.mode != Mode::Drive {
            return Ok(());
        }
        let before = self.backends.desk.windows();
        let running = before
            .as_ref()
            .and_then(|now| now.all.iter().find(|window| is_of(window, &place)));
        match running {
            Some(window) => self.backends.desk.bring(window.id),
            None => self
                .backends
                .desk
                .start(&place)
                .map_err(|why| NotDone::OpenFailed.saying(why))?,
        }
        self.opening = Some(Opening {
            cmd_id: order.cmd_id.clone(),
            line: line.clone(),
            place,
            brought: running.map(|window| window.id),
            before,
            looked: self.seen.clone(),
            since: self.link.now(),
            next: self.link.now(),
        });
        Ok(())
    }

    /// The app that `open` finds by this name. Nothing opens.
    pub(super) fn app_called(&mut self, name: &str) -> Option<AxElement> {
        let Ok(Place::App(app)) = self.backends.desk.places().find(name) else {
            return None;
        };
        Some(AxElement {
            role: "app".into(),
            title: Some(app.name().into()),
            ..AxElement::default()
        })
    }

    /// Whether what a line opens is there by now.
    pub(super) fn heed_the_opening(&mut self) -> Result<(), String> {
        let now = self.link.now();
        let Some(mut opening) = self.opening.take_if(|opening| opening.next <= now) else {
            return Ok(());
        };
        opening.next = now + LOOK_AGAIN;
        let waited = now.saturating_duration_since(opening.since);
        let is_app = matches!(opening.place, Place::App(_));
        let windows = self.backends.desk.windows();
        let step = match &windows {
            Some(now) => opening.step(now, waited >= SHOWS_WITHIN),
            // The picture is all there is to go by.
            None if self.seen != opening.looked => Step::There,
            None => Step::NotYet,
        };
        let done = match (step, self.backends.desk.trouble()) {
            (Step::There, _) => Ok(()),
            (_, Some(why)) => Err(NotDone::OpenFailed.saying(why)),
            // The system took it, and that is all it says.
            _ if !is_app && waited >= SHOWS_WITHIN => Ok(()),
            _ if waited >= STARTS_WITHIN => Err(NotDone::OpenTimeout.as_str().into()),
            (step, None) => {
                if let Step::Behind(window) = step
                    && opening.brought.replace(window) != Some(window)
                {
                    self.backends.desk.bring(window);
                }
                self.opening = Some(opening);
                return Ok(());
            }
        };
        let is_it = opening.is_in(windows.as_ref());
        if done.is_ok() && !is_it {
            // Whatever is in front now is in the next picture, and in none before it.
            self.unknown = self.shown.last_number();
            self.show_at_once()?;
        }
        let observed = opening.observed(done.is_ok() && is_it);
        self.expect_a_change();
        self.tell(&opening.line, &done);
        self.report(opening.cmd_id, done, observed);
        Ok(())
    }
}

impl Opening {
    /// The app is in front, by what its window says.
    fn is_in(&self, windows: Option<&Windows>) -> bool {
        let front = windows.and_then(Windows::in_front);
        front.is_some_and(|front| is_of(front, &self.place))
    }

    /// For the brain: that this app is in front now, and whether it was before.
    /// Then no picture changes, and nobody has to wait for that.
    fn observed(&self, is_it: bool) -> Map<String, Value> {
        let Place::App(app) = &self.place else {
            return Map::new();
        };
        let was_open = self.is_in(self.before.as_ref());
        let was_open = was_open.then(|| ("was_open".to_owned(), true.into()));
        let app = [("opened_app".to_owned(), app.name().into())];
        app.into_iter().chain(was_open).filter(|_| is_it).collect()
    }

    /// `is_late`: a window of the app itself would be there by now.
    fn step(&self, now: &Windows, is_late: bool) -> Step {
        let before = self.before.as_ref();
        let was = |id: u64| before.and_then(|before| before.all.iter().find(|window| window.id == id));
        let Some(front) = now.in_front() else {
            return Step::NotYet;
        };
        let is_app = matches!(self.place, Place::App(_));
        // Also another page in the window that was in front already.
        let is_another = before.is_some_and(|before| before.front != now.front) || was(front.id) != Some(front);
        if is_of(front, &self.place) || (!is_app && is_another) {
            return Step::There;
        }
        if let Some(own) = now.all.iter().find(|window| is_of(window, &self.place)) {
            return Step::Behind(own.id);
        }
        // Not every app says by its window what it is called.
        let may_be_it = |window: &Window| (is_late || !is_app) && was(window.id).is_none();
        if may_be_it(front) {
            return Step::There;
        }
        let behind = now.all.iter().find(|window| may_be_it(window));
        behind.map_or(Step::NotYet, |window| Step::Behind(window.id))
    }
}

/// A window says what it is of by its program, or at the end of its title, as
/// "Untitled - Editor".
fn is_of(window: &Window, place: &Place) -> bool {
    let Place::App(app) = place else {
        return false;
    };
    let ends = [" - ", " – ", " — "]
        .into_iter()
        .filter_map(|dash| window.title.rsplit(dash).next());
    let mut names = window.program.iter().map(String::as_str).chain(ends);
    names.any(|name| app.is_called(name))
}

/// As `--private` and the names of apps are compared.
fn program(name: &str) -> String {
    name.trim().to_lowercase().trim_end_matches(".exe").to_owned()
}
