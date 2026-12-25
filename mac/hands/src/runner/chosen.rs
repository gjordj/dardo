//! What a list says once something was picked in its menu. Some pages write it
//! so that nobody can read it, and who only sees the picture picks again.

use std::time::Duration;

use dardo_system::{Facts, Handle};
use dardo_text::text::squash;

use super::Runner;
use super::menu::Pick;
use super::send::is_so_within;
use crate::brake::Ticket;
use crate::order::{Action, Order};

/// A browser says for a moment what was chosen before.
const TAKES: Duration = Duration::from_millis(300);

impl Pick {
    /// Whether a list that says this has got it.
    fn is_in(&self, says: &str) -> bool {
        match (&self.name, &self.before) {
            (Some(name), _) => squash(name) == squash(says),
            (None, before) => before.as_ref().is_some_and(|before| before != says),
        }
    }
}

impl Runner {
    /// Keeps where the last click was, for the menu that it may open. Arrows,
    /// letters and the wheel stay in that one. After anything else, the next menu
    /// is not the one of that click.
    pub(super) fn note_click(&mut self, order: &Order) {
        self.clicked = match order {
            Order::Act(Action::Click { at, .. }) => Some(*at),
            Order::Use(it) => it.as_it_was.area.map(|area| area.center()),
            Order::Act(Action::Press(keys)) if matches!(keys[..], ["up" | "down"]) => self.clicked,
            Order::Act(Action::Move(_) | Action::Scroll { .. } | Action::Type(_)) => self.clicked,
            _ => None,
        };
    }

    /// What the list says once the menu has closed, as soon as it has got what was
    /// picked. `None`: that was the menu of something else, or nobody can tell.
    pub(super) fn chosen(&self, pick: &Pick, ticket: &Ticket) -> Option<String> {
        // While another menu is open beside it, nothing is chosen yet.
        let list = self.is_away(&pick.menu).then(|| self.list_of(pick.menu.pid))??;
        let says = || list.value().unwrap_or_default();
        is_so_within(TAKES, ticket, || pick.is_in(&says()));
        Some(says()).filter(|says| ticket.holds() && !says.trim().is_empty())
    }

    pub(super) fn list_says(&self, app: i32) -> Option<String> {
        self.list_of(app)?.value()
    }

    /// The list whose menu is open, or was a moment ago: the one that has the
    /// keys, unless the click was somewhere else. Then it is the one that is there.
    fn list_of(&self, app: i32) -> Option<Handle> {
        let app = self.desk.elements(app);
        let is_clicked = |facts: &Facts| match (self.clicked, facts.area) {
            (Some(at), Some(area)) => area.contains(at),
            (clicked, _) => clicked.is_none(),
        };
        let with_keys = app.focused().and_then(list).filter(|(_, facts)| is_clicked(facts));
        let (list, _) = with_keys.or_else(|| list(app.at(self.clicked?)?))?;
        Some(list)
    }
}

/// What a click there is for, when that is a list.
fn list(there: Handle) -> Option<(Handle, Facts)> {
    let is_list = |(_, facts): &(Handle, Facts)| matches!(&*facts.role, "AXPopUpButton" | "AXComboBox");
    there.clicked().filter(is_list)
}
