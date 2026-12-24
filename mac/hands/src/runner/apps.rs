//! The app that a line is for.

use std::time::Duration;

use dardo_protocol::{Mode, NotDone};
use dardo_system::{App, Point, Process};

use super::act::is_for_the_mac;
use super::send::is_so_within;
use super::{Runner, no_app};
use crate::brake::Ticket;
use crate::order::{Action, Order, Refusal, Scope, Target};
use crate::places::Place;
use crate::plan::To;
use crate::workspace::Opening;

/// Some take the front only for a moment, or are about to show a window.
const A_MOMENT: Duration = Duration::from_millis(150);

const UNSEEN: &str = "a program without a window has taken the keys, and the app that the user sees did not come back \
                      to the front; nothing was typed. Write open with the name of the app, then go on";

/// Whether it presses keys, and they go to whatever is in front.
fn presses_in_front(order: &Order, scope: &Scope) -> bool {
    let Order::Act(action) = order else { return false };
    let presses = matches!(action, Action::Type(_) | Action::Press(_) | Action::Hold(_));
    scope.mode == Mode::Drive && scope.app.is_none() && presses && !is_for_the_mac(action)
}

impl Runner {
    /// A helper that nobody sees, such as that of a mouse, can take the front, and
    /// every key is lost there. The app that the user sees gets it back first.
    pub(super) fn take_back_the_front(&self, order: &Order, scope: &Scope, ticket: &Ticket) -> Result<(), Refusal> {
        let is_there = || self.desk.active() == self.desk.front();
        if !presses_in_front(order, scope) || is_so_within(A_MOMENT, ticket, is_there) {
            return Ok(());
        }
        let app = self.desk.front().ok_or_else(no_app)?;
        let process = self.desk.process(app.pid).ok_or_else(no_app)?;
        if ticket.holds() {
            self.call_forward(&app)?;
        }
        match self.comes_forward(process, ticket) {
            true => Ok(()),
            false if ticket.holds() => Err(Refusal::saying(NotDone::TargetChanged, UNSEEN)),
            false => Err(Refusal::new(NotDone::Interrupted)),
        }
    }

    pub(super) fn process_of(&self, app: &Target) -> Option<Process> {
        let by_name = || self.desk.process(self.desk.app(&app.name)?.pid);
        app.shared.or_else(by_name).filter(|process| self.is_running(*process))
    }

    /// The app that a line is for when nothing comes to the front.
    pub(super) fn app_behind(&self, app: Option<&Target>, place: Option<Point>) -> Option<Process> {
        if let Some(app) = app {
            return self.process_of(app);
        }
        let there = place.and_then(|place| self.desk.app_at(place));
        let there = there.and_then(|pid| self.desk.process(pid));
        let last = || self.app.filter(|app| self.is_running(*app));
        there.or_else(last).or_else(|| self.front())
    }

    /// Where the keys of a line go. `None`: the app that it is for is not there.
    pub(super) fn keys_of(&self, order: &Order, scope: &Scope) -> Option<To> {
        let only = scope.app.as_ref();
        Some(match (scope.mode, order) {
            (Mode::DryRun | Mode::Guide, _) => To::Nowhere,
            (_, Order::Use(it)) => To::Process(it.element.pid()),
            (Mode::Background, Order::Act(action)) => To::Process(self.app_behind(only, action.place())?.pid),
            _ => match only {
                Some(app) => To::Process(self.process_of(app)?.pid),
                None => To::System,
            },
        })
    }

    /// The app that gets them. With one app only it may still be on its way to the
    /// front.
    pub(super) fn gets_keys(&self, order: &Order, scope: &Scope) -> Option<Process> {
        match self.keys_of(order, scope)? {
            To::System => self.front(),
            To::Process(app) => self.desk.process(app),
            To::Nowhere => None,
        }
    }

    pub(super) fn front(&self) -> Option<Process> {
        self.desk.process(self.desk.front()?.pid)
    }

    /// One that runs comes to the front, as with a click on it in the Dock. That
    /// it is there is seen before the Mac says so.
    pub(super) fn call_forward(&self, app: &App) -> Result<(), Refusal> {
        let path = app.path.clone().ok_or_else(|| Refusal::new(NotDone::OpenFailed))?;
        self.workspace.open(&Opening::Place(Place::App(path)), true).map(drop)
    }

    pub(super) fn is_running(&self, app: Process) -> bool {
        self.desk.process(app.pid) == Some(app)
    }
}
