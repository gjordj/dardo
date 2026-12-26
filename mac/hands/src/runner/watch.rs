//! Takes hold of the text of a tab or a window of a terminal, for somebody who watches it from then on.

use dardo_lines::Tab as Wanted;
use dardo_lines::apps::is_terminal;
use dardo_lines::called::{Fit, fit};
use dardo_protocol::NotDone;
use dardo_system::{Attribute, Handle};

use super::open::SHOWS_WITHIN;
use super::send::is_so_within;
use super::tab::{at_place, meant, there_is};
use super::{Runner, no_app};
use crate::brake::Ticket;
use crate::open_now::{Goal, what_is_open};
use crate::order::{Refusal, Scope};
use crate::tabs::shown_by;
use crate::watched::{Watched, text_in, text_of};

const NO_TEXT: &str = "that window shows no text of a terminal";
const ONLY_IN_FRONT: &str = "this terminal says nothing of a tab that is behind another one";

impl Runner {
    /// `None`: the tab that is on in the terminal that was used last. One that is behind another shows for a moment:
    /// only then its app tells of its text. After that it is read where it is.
    pub fn watch(&mut self, wanted: Option<&Wanted>, scope: &Scope, ticket: &Ticket) -> Result<Watched, Refusal> {
        let mut apps = self.apps_in(scope)?;
        apps.retain(|app| app.bundle.as_deref().is_some_and(is_terminal));
        if !matches!(wanted, Some(Wanted::Named(_))) {
            apps.truncate(1);
        }
        let is_it = |open: &str| matches!(wanted, Some(Wanted::Named(name)) if fit(name, open) == Some(Fit::BEST));
        let open = what_is_open(&*self.desk, apps, is_it);
        let (app, goal) = match wanted {
            Some(Wanted::Named(name)) => meant(name, &open).ok_or_else(|| there_is(&open))?,
            Some(Wanted::OfTheTerminal(nth)) => at_place(*nth, open.first())?,
            None => {
                let front = open.first().and_then(|open| Some((&open.app, open.windows.first()?)));
                let (app, front) = front.ok_or_else(|| Refusal::new(NotDone::NoTab))?;
                let goal = Goal {
                    window: &front.window,
                    name: &front.name,
                    tab: front.tab_on(),
                    place: None,
                };
                (app, goal)
            }
        };
        let process = self.desk.process(app.pid).ok_or_else(no_app)?;
        let windows = || open.iter().flat_map(|open| &open.windows);
        let its = windows().find(|its| its.window.is(&**goal.window));
        // A window goes by the tab that is on in it.
        let tab = goal.tab.or_else(|| its?.tab_on());
        let titled = tab.map_or(goal.window, |tab| &tab.button).clone();
        let name = tab.map_or(goal.name, |tab| &tab.name);
        let root = self.desk.elements(app.pid);
        let watched = |field: Option<Handle>| {
            let field = field.ok_or_else(|| Refusal::saying(NotDone::NotSeen, NO_TEXT))?;
            Ok(Watched::new(process, field, titled.clone(), name))
        };
        if tab.is_none_or(|tab| tab.is_on != Some(false)) {
            return watched(text_in(goal.window, &root));
        }
        let before = its.and_then(|its| its.tab_on()).map(|tab| tab.button.clone());
        let main = open.iter().find(|open| open.app.pid == app.pid);
        let main = main
            .and_then(|open| open.windows.first())
            .map(|main| main.window.clone());
        // Where the next keys go is another matter.
        let keys = self.app;
        let shown = self.go_to(app, &goal, false, ticket);
        self.app = keys;
        // Each tab can be a window of its own.
        let field = shown_by(&root).and_then(|window| text_in(&window, &root));
        if let Some(before) = &before {
            before.perform("AXPress");
            is_so_within(SHOWS_WITHIN, ticket, || is_on(before));
        }
        if let Some(main) = main.filter(|main| !main.is(&**goal.window)) {
            main.set("AXMain", Attribute::Flag(true));
        }
        shown?;
        let watched = watched(field)?;
        // Nobody would ever hear of it.
        match text_of(watched.field()) {
            Ok(None) => Err(Refusal::saying(NotDone::NotInBackground, ONLY_IN_FRONT)),
            _ => Ok(watched),
        }
    }
}

fn is_on(tab: &Handle) -> bool {
    match tab.get("AXValue") {
        Some(Attribute::Flag(on)) => on,
        Some(Attribute::Number(on)) => on != 0.0,
        _ => true,
    }
}
