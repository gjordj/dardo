//! For tests of the whole program: every app answers at once, and from the desk of the test.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dardo_system::{Answer, Desk, Facts, Handle};

use super::focus::{self, Keys, Scope};
use super::mac::{SHOWN, as_it_was};
use super::{Errand, Found, Look, Looker, page, scan};
use crate::budget::Budget;

/// What somebody is to look for, and nobody has yet.
pub(crate) type Errands = Rc<RefCell<Vec<Errand>>>;

pub(crate) struct Played {
    pub desk: Arc<dyn Desk>,
    pub errands: Errands,
}

impl Looker for Played {
    fn look(&mut self, scope: Scope) -> Look {
        let open = scope.app().map(|app| SHOWN.open(app));
        Look {
            focus: focus::find(scope, &PlayedKeys(self.desk.clone())),
            open: open.and_then(Result::ok).unwrap_or_default(),
            took: Duration::ZERO,
        }
    }

    fn send(&mut self, errand: Errand) {
        self.errands.borrow_mut().push(errand);
    }
}

pub(crate) fn run(errand: Errand, desk: &dyn Desk) -> Found {
    let budget = |elements| Budget::new(elements, &|| false);
    match errand {
        Errand::Scan(app) => Found::Fields(app, scan::scan(&desk.elements(app), budget(scan::ELEMENTS), &SHOWN)),
        Errand::Check(page) => {
            let found = page::check(&page, budget(page::ELEMENTS));
            Found::InPage(page, found)
        }
    }
}

struct PlayedKeys(Arc<dyn Desk>);

impl Keys for PlayedKeys {
    fn app(&self) -> Answer<Handle> {
        Ok(self.0.typing()?.map(|app| self.0.elements(app)))
    }

    fn app_of(&self, pid: i32) -> Handle {
        self.0.elements(pid)
    }

    fn are_with(&self, _: i32) -> bool {
        true
    }

    fn are_secret(&self) -> bool {
        self.0.types_in_secret()
    }

    fn as_it_was(&self, element: &Handle, facts: Facts) -> Facts {
        as_it_was(element, facts)
    }
}
