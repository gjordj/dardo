//! A click into a window while another one has the keys. macOS gives the first one to
//! the window alone: it comes to the front, and its app hears of none. What is typed
//! next then goes to whatever had the keys in there. So the window comes first, and
//! one click does what one click means. A second one would be wrong: where the first
//! was heard, it turns a switch back or opens a file.

use std::process;

use dardo_protocol::NotDone;
use dardo_system::{Attribute, Handle, Window};

use super::Runner;
use super::apps::presses_in_front;
use super::menu::LAYER;
use super::send::{FORWARD, LOOK, is_so_within};
use crate::aim::{Look, goes_down};
use crate::brake::Ticket;
use crate::find::is_near;
use crate::order::{Order, Refusal, Scope};
use crate::plan::Event;
use crate::tabs::shown_by;

/// In points. What is lower has no field to type in: the address of a link that a
/// browser shows over its page.
const LOWEST: f64 = 40.0;

impl Runner {
    /// Before a button goes down. A window that does not come in time is clicked as
    /// it is.
    pub(super) fn bring_up(&mut self, events: &[Event], look: &Look, ticket: &Ticket) -> Result<(), Refusal> {
        if !goes_down(events) {
            return Ok(());
        }
        let front = self.desk.active().map(|app| app.pid);
        let Some(window) = behind(look, front) else {
            return Ok(());
        };
        let has_the_keys = self.raise(window, front == Some(window.pid), ticket);
        if is_over_theirs(look, window, front) {
            self.wait_for_its_word(window.pid, ticket);
        }
        // An app can have a question as soon as it is in front: that one stays.
        let is_as_it_was = is_so_within(FORWARD, ticket, || look.holds(&*self.desk));
        if !is_as_it_was && ticket.holds() {
            return Err(Refusal::new(NotDone::StaleTarget));
        }
        if !has_the_keys {
            self.late = Some(window.clone());
        }
        Ok(())
    }

    /// Whether it has the keys now, or nobody has to wait for them.
    fn raise(&self, window: &Window, is_app_in_front: bool, ticket: &Ticket) -> bool {
        // The program that shows the file panels cannot, and others without a place
        // in the Dock.
        let can_be_in_front = || self.desk.running(window.pid).is_some_and(|app| app.in_dock);
        if !is_app_in_front && !can_be_in_front() {
            return true;
        }
        let app = self.desk.glance(window.pid);
        let Some((told, is_main)) = told_of(&app, window) else {
            return false;
        };
        // What lies over it is its own, such as a popover.
        if is_app_in_front && is_main {
            return true;
        }
        let raise = || {
            let is_main = told.set("AXMain", Attribute::Flag(true));
            told.perform("AXRaise") || is_main
        };
        if !ticket.holds() || !raise() {
            return false;
        }
        let has_the_keys = || shown_by(&app).is_some_and(|shown| shown.is(&*told));
        if !is_app_in_front {
            // With this window alone, as after a click. To open the app would bring
            // all that it has, over what the agent has seen.
            let is_taken = app.set("AXFrontmost", Attribute::Flag(true));
            let is_in_front = || self.desk.active().is_some_and(|front| front.pid == window.pid);
            if !is_taken || !is_so_within(FORWARD, ticket, is_in_front) {
                return false;
            }
            // It can have given the keys to the window that had them last.
            if !has_the_keys() {
                raise();
            }
        }
        is_so_within(FORWARD, ticket, has_the_keys)
    }

    /// macOS says that an app is in front before the app hears of it. Around that
    /// moment, 20 ms before to 10 after, the windows of the one that was there can lie
    /// over its own for up to 35 ms. A look before that says nothing.
    fn wait_for_its_word(&self, app: i32, ticket: &Ticket) {
        let app = self.desk.glance(app);
        let is_waiting = || app.read(&["AXFrontmost"]).pop().flatten().and_then(Attribute::flag) == Some(false);
        if is_so_within(FORWARD, ticket, || !is_waiting()) {
            ticket.rest(LOOK);
        }
    }

    /// The last click went into a window that had not come to the front by then, and
    /// brings it there by itself. What is typed sooner would go to another.
    pub(super) fn follow_the_click(&mut self, order: &Order, scope: &Scope, ticket: &Ticket) {
        let clicked = self.late.take().filter(|_| presses_in_front(order, scope));
        let Some(clicked) = clicked else { return };
        let is_there = || {
            let look = Look {
                places: vec![],
                windows: self.desk.windows(),
                hits: vec![Some(clicked.id)],
            };
            behind(&look, self.desk.active().map(|app| app.pid)).is_none()
        };
        is_so_within(FORWARD, ticket, is_there);
    }
}

/// The window that a button goes down in, when that one has to come to the front
/// first. `front`: the app that is there.
fn behind(look: &Look, front: Option<i32>) -> Option<&Window> {
    let Look { places, windows, hits } = look;
    let hit = windows
        .iter()
        .position(|window| hits.first() == Some(&Some(window.id)))?;
    let (over, window) = (&windows[..hit], &windows[hit]);
    let is_one_to_raise = window.is_ordinary() && window.pid != process::id() as i32;
    let may_have_the_keys = |other: &Window| other.pid == window.pid && other.is_ordinary() && other.area.h >= LOWEST;
    let is_behind = front != Some(window.pid) || over.iter().any(may_have_the_keys);
    // It takes the click, wherever that goes, and closes.
    let is_menu = |other: &Window| other.layer == LAYER && Some(other.pid) == front && other.is_visible();
    // What is dragged out of it goes into the one in front.
    let would_cover = hits.last() != hits.first() && places.last().is_some_and(|end| window.area.contains(*end));
    (is_one_to_raise && is_behind && !would_cover && !windows.iter().any(is_menu)).then_some(window)
}

/// Whether the app in front, another one, has a window under it there.
fn is_over_theirs(look: &Look, window: &Window, front: Option<i32>) -> bool {
    let is_there = |other: &Window| look.places.first().is_some_and(|at| other.area.contains(*at));
    let is_theirs = |other: &Window| Some(other.pid) == front && other.is_visible() && is_there(other);
    front != Some(window.pid) && look.windows.iter().any(is_theirs)
}

/// The same window as its app tells of it, and whether that is its main one.
fn told_of(app: &Handle, window: &Window) -> Option<(Handle, bool)> {
    let told: [_; 2] = app.read(&["AXMainWindow", "AXWindows"]).try_into().ok()?;
    let [main, all] = told;
    let is_it = |told: &Handle| {
        let area = told.facts().and_then(|facts| facts.area);
        area.is_some_and(|area| is_near(area, window.area))
    };
    if let Some(main) = main.and_then(Attribute::element).filter(is_it) {
        return Some((main, true));
    }
    // The front one comes first, should two be in the same place.
    let mut all = all.and_then(Attribute::elements)?.into_iter();
    Some((all.find(is_it)?, false))
}
