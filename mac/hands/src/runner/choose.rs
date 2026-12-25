//! A command of a menu, which stays closed.

use std::process;
use std::time::Instant;

use dardo_protocol::{Mode, NotDone};

use super::tab::{NAMES, listed};
use super::{Runner, no_app, stays};
use crate::brake::Ticket;
use crate::menus::{NotThere, find};
use crate::order::{Done, Refusal, Scope};

impl Runner {
    /// `way`: `File > Export as PDF…`.
    pub(super) fn choose(&self, way: &str, scope: &Scope, ticket: &Ticket) -> Result<Done, Refusal> {
        let app = match (&scope.app, scope.mode) {
            (Some(only), _) => self.process_of(only),
            (None, Mode::Background) => self.app_behind(None, None),
            (None, _) => self.front(),
        };
        // The menu of Dardo itself is for the user.
        let app = app.filter(|app| app.pid != process::id() as i32).ok_or_else(no_app)?;
        let root = self.desk.elements(app.pid);
        let command = find(&root, way).map_err(there_is)?;
        if command.is_disabled {
            return Err(Refusal::new(NotDone::ElementDisabled));
        }
        if stays::is_copy(&command.title, command.keys.as_deref()) && stays::hides_what_is_selected(&root) {
            return Err(stays::refusal());
        }
        let done = Done::since(Instant::now());
        match () {
            () if scope.mode == Mode::DryRun => Ok(done),
            () if !ticket.holds() => Err(Refusal::new(NotDone::Interrupted)),
            () if command.choose() => Ok(done),
            () => Err(Refusal::new(NotDone::StaleTarget)),
        }
    }
}

/// It says what a model can choose from.
fn there_is(NotThere { menu, titles }: NotThere) -> Refusal {
    match titles.is_empty() {
        true => Refusal::new(NotDone::NoCommand),
        false => Refusal::saying(
            NotDone::NoCommand,
            listed(menu.as_deref().unwrap_or("its menus"), &titles, NAMES),
        ),
    }
}
