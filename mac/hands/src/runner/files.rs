//! A window to pick a file in, of an app behind the others. The Mac draws it in
//! another process, and there it hears nothing of what is sent to its app. Its
//! buttons can be pressed.

use std::time::Instant;

use freefall_protocol::NotDone;
use freefall_system::{Answer, Attribute, Handle, Process, Unanswered};

use super::Runner;
use super::cancels::goes;
use crate::brake::Ticket;
use crate::order::{Action, Done, Refusal};
use crate::question::button_of;

/// What AppKit calls them, in every language.
const NAMES: [&str; 2] = ["open-panel", "save-panel"];

const DEAF: &str = "a window to pick a file in gets no keys and no clicks there; only its buttons can be pressed";

impl Runner {
    /// An Escape for such a window presses the button that says no, and nothing else
    /// is sent to it. `None`: the action is for another window.
    pub(super) fn in_a_panel(&self, action: &Action, app: Process, ticket: &Ticket) -> Result<Option<Done>, Refusal> {
        let has_keys = || window_with_keys(&self.desk.glance(app.pid));
        let front = match has_keys() {
            Ok(Some(front)) if is_for_a_panel(action, &front) => front,
            _ => return Ok(None),
        };
        let is_escape = matches!(action, Action::Press(keys) if keys[..] == ["escape"]);
        let no = is_escape.then(|| button_of(&front)).flatten();
        let no = no.ok_or_else(|| Refusal::saying(NotDone::NotInBackground, DEAF))?;
        if !ticket.holds() {
            return Err(Refusal::new(NotDone::Interrupted));
        }
        let at = Instant::now();
        no.perform("AXPress");
        let is_it = |now: Handle| now.is(&*front);
        goes(at, ticket, || has_keys().is_ok_and(|now| !now.is_some_and(is_it))).map(Some)
    }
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
    let Some(panel) = around.iter().position(|facts| NAMES.contains(&&*facts.id)) else {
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
