//! Opening an app, a folder, a file or a link. It is done once the app can be
//! used: until then a picture shows what was there before, and keys go astray.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use dardo_lines::links::{is_link, link_error};
use dardo_lines::paths::is_path;
use dardo_lines::quote;
use dardo_protocol::{Mode, NotDone};
use dardo_system::{Process, Window};

use super::Runner;
use super::send::LOOK;
use crate::address::is_page;
use crate::brake::Ticket;
use crate::order::{Done, Refusal, Scope, Target};
use crate::pages::Page;
use crate::places::{self, Place};
use crate::runs;
use crate::workspace::{Opened, Opening};

/// How long the Mac may take to say that something opens.
const PATIENCE: Duration = Duration::from_secs(5);

/// How long an app may take to show a window. Some have none.
pub(super) const SHOWS_WITHIN: Duration = Duration::from_secs(1);

/// The same for one that has just started, or has to show what lies at a path.
const STARTS_WITHIN: Duration = Duration::from_secs(5);

const NOTHING_THERE: &str = "nothing lies at that path";
const NOTHING_YET: &str = "nothing of it has come up yet: look before you say that it is open";

/// Whether an app can be used.
enum Shows {
    AtOnce,
    /// The last moment it could not, so no older picture shows it.
    Since(Instant),
    /// It does not get that far.
    NotYet,
}

impl Runner {
    /// `to_read`: a page that only the agent reads.
    pub(super) fn open(&mut self, name: &str, to_read: bool, scope: &Scope, ticket: &Ticket) -> Result<Done, Refusal> {
        let opening = match self.resolve(name, scope.app.as_ref()) {
            Err(refused) if is_unknown(&refused) => return self.open_a_tab_called(name, scope, ticket, refused),
            opening => opening?,
        };
        match (scope.mode, &opening) {
            (Mode::DryRun, _) => Ok(Done::since(Instant::now())),
            (Mode::Drive, Opening::Link { url, .. }) if is_page(url) => {
                self.open_page(&opening, url, to_read, scope, ticket)
            }
            (mode, _) => self
                .open_new(&opening, mode == Mode::Drive, ticket)
                .map(|(done, _)| done),
        }
    }

    /// And the process that it opened in.
    pub(super) fn open_new(
        &mut self,
        opening: &Opening,
        is_drive: bool,
        ticket: &Ticket,
    ) -> Result<(Done, i32), Refusal> {
        let asked = Instant::now();
        let mut done = Done::since(asked);
        let running = self.desk.apps();
        let opened = answer(&self.workspace.open(opening, is_drive)?, ticket)?;
        let app = self.desk.process(opened.pid);
        let starts = opened.in_dock && !running.iter().any(|app| app.pid == opened.pid);
        // An app by itself may have no window. For what lies at a path there is one.
        let has_to_show = opened.in_dock && matches!(opening, Opening::Place(Place::Folder(_) | Place::File(_)));
        let patience = if starts || has_to_show {
            STARTS_WITHIN
        } else {
            SHOWS_WITHIN
        };
        let page = match opening {
            Opening::Place(Place::Page(page)) => Some(page),
            _ => None,
        };
        let shows = |app| self.shows_up(app, opened.window, page, is_drive, patience, ticket);
        match app.map_or(Shows::NotYet, shows) {
            Shows::Since(not_yet) => done.at = not_yet,
            Shows::NotYet if has_to_show && ticket.holds() => {
                return Err(Refusal::saying(NotDone::OpenTimeout, NOTHING_YET).since(asked));
            }
            Shows::NotYet | Shows::AtOnce => {}
        }
        if ticket.holds() && page.is_some_and(|page| self.shows_another(opened.pid, page)) {
            return Err(Refusal::new(NotDone::OpenNotFound).since(asked));
        }
        done.stayed_behind = !is_drive && app.is_none_or(|app| !self.is_front(app));
        match opening {
            Opening::Place(Place::App(_) | Place::File(_) | Place::Page(_) | Place::Itself(_)) if is_drive => {
                done.opened = Some(opened.name);
            }
            // A folder is shown, and nobody types into it.
            Opening::Place(Place::Folder(_)) => {}
            // It stays behind, so nothing else says where the next keys go.
            _ if !is_drive => self.app = app,
            _ => {}
        }
        Ok((done, opened.pid))
    }

    /// The app that a line would open by this name. Nothing opens.
    pub fn finds(&self, name: &str, scope: &Scope) -> Option<String> {
        match self.resolve(name, scope.app.as_ref()).ok()? {
            Opening::Place(Place::App(path)) => Some(places::plain_name(&path)),
            Opening::Place(Place::Itself(_)) => Some(name.into()),
            _ => None,
        }
    }

    /// Waits until the app can be used: it has a window, that one if there is a
    /// `window`, shows the page and, where it comes to the front, has the keys,
    /// with no other of its windows over that one.
    fn shows_up(
        &self,
        app: Process,
        window: Option<u32>,
        page: Option<&Page>,
        in_front: bool,
        patience: Duration,
        ticket: &Ticket,
    ) -> Shows {
        let until = Instant::now() + patience;
        let mut shows = Shows::AtOnce;
        loop {
            let now = Instant::now();
            let is_there = (!in_front || self.is_front(app)) && self.has_window(app, window, in_front);
            if is_there && page.is_none_or(|page| self.shows(app.pid, page)) {
                return shows;
            }
            if now >= until || !self.is_running(app) || !ticket.rest(LOOK) {
                return Shows::NotYet;
            }
            shows = Shows::Since(now);
        }
    }

    fn has_window(&self, app: Process, wanted: Option<u32>, on_top: bool) -> bool {
        let to_work_in = |window: &Window| window.pid == app.pid && !window.is_overlay() && !window.is_icon();
        let mut windows = self.desk.windows().into_iter().filter(to_work_in);
        match wanted {
            Some(wanted) if on_top => windows.next().is_some_and(|window| window.id == wanted),
            Some(wanted) => windows.any(|window| window.id == wanted),
            None => windows.any(|window| window.is_ordinary()),
        }
    }

    /// The settings call their window as the page in it.
    fn shows(&self, settings: i32, page: &Page) -> bool {
        let mut titles = self.titles(settings);
        titles.any(|title| page.is_called(&title))
    }

    /// Not every Mac has every page. A title that is no page says nothing: the
    /// one for the account may be called as the user. Nor does that of a page
    /// with this one in it, or the other way round.
    fn shows_another(&self, settings: i32, page: &Page) -> bool {
        let is_another = |title: String| match self.workspace.find(&format!("{title} settings")) {
            Some(Place::Page(named)) => named != *page && !named.holds(page) && !page.holds(&named),
            _ => false,
        };
        !self.shows(settings, page) && self.titles(settings).any(is_another)
    }

    fn titles(&self, app: i32) -> impl Iterator<Item = String> {
        let windows = self.desk.glance(app).windows().into_iter();
        windows.filter_map(|window| window.text("AXTitle"))
    }

    /// With an app to act in, only that app opens, and links in it.
    fn resolve(&self, name: &str, app: Option<&Target>) -> Result<Opening, Refusal> {
        let not_allowed = || Refusal::new(NotDone::OffTargetApp);
        if is_link(name) {
            if let Some(error) = link_error(name) {
                return Err(Refusal::told(error));
            }
            let is_mail = name.trim_start().to_lowercase().starts_with("mailto:");
            let with = match app {
                None => None,
                Some(app) => {
                    let path = self
                        .running(app)
                        .filter(|path| !is_mail && self.workspace.is_browser(path));
                    Some(path.ok_or_else(not_allowed)?)
                }
            };
            let url = name.into();
            return Ok(Opening::Link { url, with });
        }
        let place = self.workspace.find(name);
        let place = place.ok_or_else(|| self.not_found(name, app))?;
        let is_allowed = match (&place, app) {
            (_, None) => true,
            (Place::App(path), Some(app)) => self.is_that(path, app),
            (Place::Page(_), Some(app)) => self.is_that(Path::new(places::SETTINGS), app),
            (Place::Folder(_) | Place::File(_) | Place::Program(_) | Place::Itself(_), Some(_)) => false,
        };
        match place {
            _ if !is_allowed => Err(not_allowed()),
            Place::Program(_) => Err(runs::refused()),
            place => Ok(Opening::Place(place)),
        }
    }

    /// With what a model can choose from, and so that it does not take that for
    /// what is missing. One that may use a single app hears of no other.
    fn not_found(&self, name: &str, app: Option<&Target>) -> Refusal {
        if is_path(name) {
            return Refusal::saying(NotDone::OpenNotFound, NOTHING_THERE);
        }
        let like = match app {
            Some(_) => vec![],
            None => self.workspace.like(name),
        };
        if like.is_empty() {
            return Refusal::new(NotDone::OpenNotFound);
        }
        let names: Vec<_> = like.iter().map(|name| quote(name)).collect();
        let has = format_args!("but this computer has {}", names.join(", "));
        Refusal::saying(NotDone::OpenNotFound, has)
    }

    /// Where the app to act in runs from.
    fn running(&self, app: &Target) -> Option<PathBuf> {
        let process = self.process_of(app)?;
        self.desk.running(process.pid)?.path
    }

    fn is_that(&self, path: &Path, app: &Target) -> bool {
        let is_its_name = |name: String| name.to_lowercase() == app.name.to_lowercase();
        self.running(app).is_some_and(|running| places::is_same(&running, path))
            || is_its_name(places::plain_name(path))
            || self.workspace.bundle_id(path).is_some_and(is_its_name)
    }
}

/// Nothing that opens is called so, not even nearly.
fn is_unknown(refused: &Refusal) -> bool {
    refused.error == NotDone::OpenNotFound.as_str()
}

/// What the Mac says about it.
fn answer(opened: &Receiver<Option<Opened>>, ticket: &Ticket) -> Result<Opened, Refusal> {
    let asked = Instant::now();
    let may_still_open = |why| Err(Refusal::new(why).since(asked));
    loop {
        match opened.recv_timeout(LOOK) {
            Ok(Some(opened)) => return Ok(opened),
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return Err(Refusal::new(NotDone::OpenFailed)),
            Err(RecvTimeoutError::Timeout) if !ticket.holds() => return may_still_open(NotDone::Interrupted),
            Err(RecvTimeoutError::Timeout) if asked.elapsed() >= PATIENCE => {
                return may_still_open(NotDone::OpenTimeout);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}
