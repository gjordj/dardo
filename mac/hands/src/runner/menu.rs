//! What is picked in a menu happens when the menu has closed, a third of a
//! second later. A line that comes sooner finds the app as it was: a form is
//! saved with what was chosen before.

use std::collections::BTreeSet;
use std::time::Duration;

use dardo_lines::Deed;
use dardo_protocol::Mode;
use dardo_system::{Facts, Handle, Point, Process};

use super::Runner;
use super::send::is_so_within;
use crate::brake::Ticket;
use crate::order::{Action, Order, Scope};

/// Where the Mac puts menus, over all other windows.
pub(super) const LAYER: i64 = 101;

/// For a menu that does not close: what was picked is dim, or only a title.
const PATIENCE: Duration = Duration::from_secs(1);

const ITEM: &str = "AXMenuItem";

/// The menus an app has open.
pub(super) struct Menu {
    pub(super) pid: i32,
    open: BTreeSet<u32>,
}

/// Something that an order picks in a menu.
pub(super) struct Pick {
    pub(super) menu: Menu,
    /// What it is called there. `None`: nobody says it.
    pub(super) name: Option<String>,
    /// Without a name: what the list of that menu said, if it is of one.
    pub(super) before: Option<String>,
}

impl Runner {
    /// What the order picks in an open menu, if it does.
    pub(super) fn pick_of(&self, order: &Order, scope: &Scope) -> Option<Pick> {
        if !matches!(scope.mode, Mode::Background | Mode::Drive) {
            return None;
        }
        let (pid, name) = match order {
            Order::Use(it) if it.deed == Deed::Press && it.as_it_was.role == ITEM => {
                (it.element.pid(), name_of(&it.as_it_was))
            }
            Order::Act(Action::Click { at, .. }) => {
                let window = self.desk.clicked(*at).filter(|window| window.layer == LAYER)?;
                let around = self.around(window.pid, *at);
                if is_panel(&around) {
                    return None;
                }
                (window.pid, around.iter().find_map(name_of))
            }
            Order::Act(Action::Press(keys)) if matches!(keys[..], ["return" | "space"]) => {
                (self.gets_keys(order, scope)?.pid, None)
            }
            _ => return None,
        };
        let open = self.menus(pid);
        (!open.is_empty()).then(|| Pick {
            menu: Menu { pid, open },
            before: name.is_none().then(|| self.list_says(pid)).flatten(),
            name,
        })
    }

    /// Waits until it has, or until another one opens beside it.
    pub(super) fn has_closed(&self, menu: &Menu, ticket: &Ticket) -> bool {
        is_so_within(PATIENCE, ticket, || self.menus(menu.pid) != menu.open)
    }

    /// The menu that an app has open, and the element that all of it is in. What
    /// else lies on that layer is none, such as a help tag.
    pub(super) fn open_menu(&self, app: Process) -> Option<(Menu, Handle)> {
        let elements = self.desk.elements(app.pid);
        let windows = self.desk.windows().into_iter();
        let mut windows = windows.filter(|window| window.pid == app.pid && window.layer == LAYER);
        let element = windows.find_map(|window| {
            let around = elements.at(window.area.center())?.outwards();
            Some(around.filter(|(_, facts)| facts.role == "AXMenu").last()?.0)
        })?;
        let open = self.menus(app.pid);
        Some((Menu { pid: app.pid, open }, element))
    }

    pub(super) fn is_away(&self, menu: &Menu) -> bool {
        self.menus(menu.pid).is_disjoint(&menu.open)
    }

    /// What is there in an app, and what that is in. Nothing when the app does
    /// not know what is there: it answers with itself.
    fn around(&self, pid: i32, at: Point) -> Vec<Facts> {
        let there = self.desk.elements(pid).at(at).into_iter();
        let facts = there.flat_map(|element| element.outwards()).map(|(_, facts)| facts);
        facts.take_while(|facts| facts.role != "AXApplication").collect()
    }

    fn menus(&self, pid: i32) -> BTreeSet<u32> {
        let windows = self.desk.windows().into_iter();
        let menus = windows.filter(|window| window.pid == pid && window.layer == LAYER);
        menus.map(|window| window.id).collect()
    }
}

/// The Control Center is on that layer too, and stays open.
fn is_panel(around: &[Facts]) -> bool {
    !around.is_empty() && around.iter().all(|facts| facts.role != "AXMenu")
}

/// Of an item of a menu.
fn name_of(facts: &Facts) -> Option<String> {
    let mut names = [&facts.title, &facts.label].into_iter().filter(|_| facts.role == ITEM);
    names.find(|name| !name.trim().is_empty()).cloned()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_lines::Button;
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{OwnWindows, Point, Rect};

    use super::*;
    use crate::testing::{FakePoster, FakeWorkspace};

    const CENTER: i32 = 20;
    const AREA: Rect = Rect::new(100.0, 100.0, 200.0, 200.0);

    /// Whether a click waits for a menu when this is all that is open there.
    fn waits(open: &Arc<FakeElement>) -> bool {
        let desk = Arc::new(FakeDesk::new());
        desk.open_app(CENTER, "Control Center", "org.example.center");
        desk.float_window(1, CENTER, AREA);
        let app = FakeElement::new("AXApplication").of(CENTER).placed(AREA);
        desk.describe(CENTER, app.around(std::slice::from_ref(open)));
        let runner = Runner::new(
            desk,
            OwnWindows::default(),
            Box::new(FakePoster::default()),
            Box::new(FakeWorkspace::default()),
        );
        let click = Action::Click {
            at: Point::new(150.0, 150.0),
            button: Button::Left,
            count: 1,
        };
        let scope = Scope {
            mode: Mode::Drive,
            app: None,
            own: false,
        };
        runner.pick_of(&Order::Act(click), &scope).is_some()
    }

    fn open(role: &str, inside: &str) -> Arc<FakeElement> {
        let inside = FakeElement::new(inside).placed(AREA);
        FakeElement::new(role).placed(AREA).around(&[inside])
    }

    #[test]
    fn a_panel_on_the_layer_of_the_menus_stays_so_nobody_waits_for_it() {
        assert!(waits(&open("AXMenu", "AXMenuItem")));
        assert!(
            waits(&open("AXMenu", "AXButton")),
            "in an item that shows more than words"
        );
        assert!(!waits(&open("AXWindow", "AXCheckBox")));
        assert!(
            waits(&FakeElement::new("AXWindow")),
            "the app does not know what is there"
        );
    }
}
