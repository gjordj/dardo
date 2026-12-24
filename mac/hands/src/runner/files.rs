//! A window to pick a file in, of an app behind the others. The Mac draws it in
//! another process, and there it hears nothing of what is sent to its app. Its
//! buttons can be pressed.

use std::time::Instant;

use freefall_protocol::NotDone;
use freefall_system::{Answer, Attribute, Facts, Handle, Process, Unanswered};

use super::Runner;
use super::cancels::goes;
use crate::brake::Ticket;
use crate::order::{Action, Done, Refusal};
use crate::question::{MOST, button_of, inside};

/// What AppKit calls them, in every language.
const NAMES: [&str; 2] = ["open-panel", "save-panel"];

/// And their button that opens or saves.
const GOES_ON: &str = "OKButton";

const DEAF: &str = "a window to pick a file in gets no keys and no clicks there; only its buttons can be pressed";

impl Runner {
    /// An Escape for such a window presses the button that says no, a Return the one
    /// that goes on, and nothing else is sent to it. `None`: the action is for another
    /// window.
    pub(super) fn in_a_panel(&self, action: &Action, app: Process, ticket: &Ticket) -> Result<Option<Done>, Refusal> {
        let has_keys = || window_with_keys(&self.desk.glance(app.pid));
        let front = match has_keys() {
            Ok(Some(front)) if is_for_a_panel(action, &front) => front,
            _ => return Ok(None),
        };
        let button = match action {
            Action::Press(keys) if keys[..] == ["escape"] => button_of(&front),
            Action::Press(keys) if keys[..] == ["return"] => goes_on(&front),
            _ => None,
        };
        let button = button.ok_or_else(|| Refusal::saying(NotDone::NotInBackground, DEAF))?;
        if !ticket.holds() {
            return Err(Refusal::new(NotDone::Interrupted));
        }
        let at = Instant::now();
        button.perform("AXPress");
        let is_it = |now: Handle| now.is(&*front);
        goes(at, ticket, || has_keys().is_ok_and(|now| !now.is_some_and(is_it))).map(Some)
    }
}

/// A field in there says that it takes a key, and nothing happens.
pub(super) fn is_in_one(element: &Handle) -> bool {
    element.clone().outwards().any(|(_, facts)| is_one(&facts))
}

fn is_one(window: &Facts) -> bool {
    NAMES.contains(&&*window.id)
}

fn goes_on(panel: &Handle) -> Option<Handle> {
    let mut inside = inside(panel).take(MOST);
    let (button, _) = inside.find(|(_, facts)| facts.id == GOES_ON && facts.enabled)?;
    Some(button)
}

/// The error: the app does not say.
fn window_with_keys(app: &Handle) -> Answer<Handle> {
    match app.ask(&["AXFocusedWindow"]).remove(0) {
        Err(Unanswered::Failed) => Ok(None),
        told => Ok(told?.and_then(Attribute::element)),
    }
}

/// `front`: the window with the keys. What the panel asks itself hangs on it, as
/// whether to write over a file, and hears nothing either.
fn is_for_a_panel(action: &Action, front: &Handle) -> bool {
    let around: Vec<_> = front.clone().outwards().map(|(_, facts)| facts).collect();
    let Some(panel) = around.iter().position(is_one) else {
        return false;
    };
    let mut areas = around[..=panel].iter().filter_map(|facts| facts.area);
    match action {
        // What is held is let go wherever it was pressed.
        Action::Release(_) | Action::ReleaseMouse | Action::ReleaseAll => false,
        _ => action
            .place()
            .is_none_or(|place| areas.any(|area| area.contains(place))),
    }
}
