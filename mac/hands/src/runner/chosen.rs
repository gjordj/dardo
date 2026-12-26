//! What a list says once something was picked in its menu. Some pages write it
//! so that nobody can read it, and who only sees the picture picks again.

use std::time::Duration;

use dardo_lines::secrets::Secret;
use dardo_system::{Facts, Handle};
use dardo_text::text::squash;

use super::Runner;
use super::menu::Pick;
use super::send::is_so_within;
use crate::brake::Ticket;
use crate::order::{Action, Order};

/// Those of a page that are looked at for one of a card.
const FIELDS: usize = 60;
/// A browser says for a moment what was chosen before.
const TAKES: Duration = Duration::from_millis(300);
/// So much more for a page that writes the choice there itself.
const LONGER: Duration = Duration::from_secs(1);

impl Pick {
    /// Whether a list that says this has got it.
    fn is_in(&self, says: &str) -> bool {
        match (&self.name, &self.before) {
            (Some(name), _) => squash(name) == squash(says),
            (None, before) => before.as_ref().is_some_and(|before| before != says),
        }
    }

    /// Whether it may still come to a list that says this: what it said before. One
    /// that says nothing may be a button with commands in its menu, and none comes.
    fn may_come(&self, says: &str) -> bool {
        !says.trim().is_empty() && self.before.as_deref() == Some(says)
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
    /// picked. `None`: that was the menu of something else, or nobody can tell, or
    /// nobody may know.
    pub(super) fn chosen(&self, pick: &Pick, ticket: &Ticket) -> Option<String> {
        // While another menu is open beside it, nothing is chosen yet.
        let list = self.is_away(&pick.menu).then(|| self.list_of(pick.menu.pid))??;
        if is_of_a_card(&list) {
            return None;
        }
        let says = || list.value().unwrap_or_default();
        if !is_so_within(TAKES, ticket, || pick.is_in(&says())) {
            // While it says what it said before, nobody knows yet.
            is_so_within(LONGER, ticket, || !pick.may_come(&says()));
        }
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

/// Beside the number of a card "Month" is that of the card: in a page, and there in doubt it is.
fn is_of_a_card(list: &Handle) -> bool {
    let Some(facts) = list.facts() else { return true };
    let is_beside_one = || {
        let around = list.clone().outwards();
        let page = around.filter(|(_, facts)| facts.role == "AXWebArea").last();
        let Some((page, _)) = page else { return false };
        let Ok(Some(fields)) = page.text_fields(FIELDS) else {
            return true;
        };
        let mut hidden = fields.iter().filter_map(|field| field.facts()?.hides());
        hidden.any(|what| what == Secret::Card)
    };
    facts.hides().is_some() || facts.may_be_of_a_card() && is_beside_one()
}

/// What a click there is for, when that is a list. One for a password is none here: what
/// it says is never read, not even to know it before a pick.
fn list(there: Handle) -> Option<(Handle, Facts)> {
    let is_list =
        |(_, facts): &(Handle, Facts)| matches!(&*facts.role, "AXPopUpButton" | "AXComboBox") && !facts.is_secret();
    there.clicked().filter(is_list)
}
