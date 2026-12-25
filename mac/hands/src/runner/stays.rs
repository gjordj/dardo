//! What a field hides stays in it, whatever has the keys by now: no line copies it, cuts it or drags it out. The brain
//! has looked before, and the keys may have moved since.

use dardo_lines::buttons::copies;
use dardo_lines::keys::{Key, combo, take_out};
use dardo_lines::{Button, Deed};
use dardo_protocol::NotDone;
use dardo_system::{Handle, Point};

use super::Runner;
use crate::order::{Action, Order, Refusal, Scope};

/// For the model, which else would look for another way, or ask them for a yes that changes nothing.
const STAYS: &str = "what is in a field for a password, a card or a code is not taken out of it: leave it there, ask \
                     nothing, try no other way, and tell them in one sentence that they can copy it themselves";
/// From the text in a field up to the field.
const PARENTS: usize = 4;
/// Pages in pages.
const FRAMES: usize = 4;

pub(super) fn refusal() -> Refusal {
    Refusal::saying(NotDone::BadCommand, STAYS)
}

/// A command of a menu that takes out what is selected, by its name or by the keys that do the same.
pub(super) fn is_copy(title: &str, keys: Option<&str>) -> bool {
    let by_keys = || {
        keys.and_then(|keys| combo(keys, false))
            .is_some_and(|keys| take_out(keys, true))
    };
    copies(title) || by_keys()
}

/// Whether the keys of that app are in such a field. A page has them for what is in it.
pub(super) fn hides_what_is_selected(app: &Handle) -> bool {
    let mut focused = app.focused();
    for _ in 0..FRAMES {
        let Some(page) = focused.take_if(|focused| focused.text("AXRole").as_deref() == Some("AXWebArea")) else {
            break;
        };
        focused = page.focused();
    }
    focused.is_some_and(is_in_one)
}

fn is_in_one(element: Handle) -> bool {
    element
        .outwards()
        .take(PARENTS)
        .any(|(_, facts)| facts.hides().is_some())
}

impl Runner {
    /// Of an app is asked only for a line that could take something. For a command of its menus see `choose`.
    pub(super) fn takes_out(&self, order: &Order, scope: &Scope) -> bool {
        match order {
            Order::Act(Action::Press(keys)) => self.is_out_with(keys) && self.is_selected_in_one(order, scope),
            Order::Act(Action::Hold(key)) => self.is_out_with(&[*key]) && self.is_selected_in_one(order, scope),
            // Its menu shows what is selected in it.
            Order::Act(Action::Click {
                at,
                button: Button::Right,
                ..
            }) => self.is_one_at(*at, scope),
            Order::Act(Action::Drag { from, .. }) => self.is_one_at(*from, scope),
            Order::Act(Action::HoldMouse(_)) => self.is_one_at(self.pointer(), scope),
            Order::Use(it) if it.deed == Deed::Press && it.as_it_was.role == "AXMenuItem" => {
                is_copy(&it.as_it_was.title, None) && hides_what_is_selected(&self.desk.elements(it.element.pid()))
            }
            _ => false,
        }
    }

    /// `keys`: they go down with what is held.
    fn is_out_with(&self, keys: &[Key]) -> bool {
        take_out(self.held.keys().chain(keys.iter().copied()), true)
    }

    fn is_selected_in_one(&self, order: &Order, scope: &Scope) -> bool {
        let app = self.gets_keys(order, scope);
        app.is_some_and(|app| hides_what_is_selected(&self.desk.elements(app.pid)))
    }

    fn is_one_at(&self, place: Point, scope: &Scope) -> bool {
        let app = match &scope.app {
            Some(only) => self.process_of(only).map(|app| app.pid),
            None => self.desk.app_at(place),
        };
        let there = app.and_then(|app| self.desk.elements(app).under(place));
        there.is_some_and(is_in_one)
    }
}
