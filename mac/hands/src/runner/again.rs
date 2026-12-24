//! What is open already comes to the front, and does not open once more: a tab
//! by its name, and the page of a link by its address.

use std::time::Instant;

use dardo_lines::Tab as Wanted;
use dardo_protocol::{Mode, NotDone};
use dardo_system::App;

use super::Runner;
use super::open::SHOWS_WITHIN;
use super::send::{LOOK, is_so_within};
use crate::address::{is_same_page, leads_to, may_be_called};
use crate::brake::Ticket;
use crate::open_now::{Goal, Open, what_browsers_show};
use crate::order::{Done, Refusal, Scope};
use crate::tabs::{AppWindow, Tab};
use crate::web::address_in;
use crate::workspace::Opening;

impl Runner {
    /// Nothing that opens has that name: a tab or a window may have it.
    /// `unknown`: the answer when none has. It names none of those that are
    /// there, since nobody asked for a tab.
    pub(super) fn open_a_tab_called(
        &mut self,
        name: &str,
        scope: &Scope,
        ticket: &Ticket,
        unknown: Refusal,
    ) -> Result<Done, Refusal> {
        if scope.mode == Mode::Background {
            return Err(unknown);
        }
        match self.tab(&Wanted::Named(name.into()), scope, ticket) {
            Ok(done) => Ok(Done {
                was_open: done.opened.is_some(),
                ..done
            }),
            Err(refused) => Err(match NotDone::of(&refused.error) {
                Some(NotDone::NoTab | NotDone::NoTargetApp) => unknown,
                _ => refused,
            }),
        }
    }

    /// The page of a link comes to the front when a browser has it open. If it
    /// is not there, or nobody can say so, the link opens. `to_read`: only the
    /// agent reads it.
    pub(super) fn open_page(
        &mut self,
        opening: &Opening,
        link: &str,
        to_read: bool,
        scope: &Scope,
        ticket: &Ticket,
    ) -> Result<Done, Refusal> {
        let asked = Instant::now();
        // The tab of the link before this one may still be on its way.
        is_so_within(SHOWS_WITHIN, ticket, || self.came_up.is_known());
        let open = self.browsers(link, scope)?;
        let there = self.window_with(link, &open, ticket);
        if !to_read && let Some((.., Some(tab))) = there {
            self.came_up.is_theirs(&tab.button);
        }
        let there = there.and_then(|(app, window, _)| self.bring_forward(app, window, ticket));
        let there = there.map(|done| Done { was_open: true, ..done });
        let there = there.or_else(|| match to_read {
            true => self.open_where_it_reads(link, &open, scope, ticket),
            false => self.open_in_same_tab(link, &open, scope, ticket),
        });
        if !ticket.holds() {
            return Err(Refusal::new(NotDone::Interrupted).since(asked));
        }
        if let Some(done) = there {
            return Ok(done);
        }
        let (touches, theirs) = (self.touches(), self.desk.touches());
        let (done, opener) = self.open_new(opening, true, ticket)?;
        if to_read && let Some((_, window)) = windows(&open).find(|(app, _)| app.pid == opener) {
            self.leaves_the_tab_of(window);
        }
        let browser = open.into_iter().find(|open| open.app.pid == opener);
        // One that told of no window may have been too busy for it, and then
        // nobody can say which tab is new.
        if let Some(Open { windows, .. }) = browser.filter(|browser| !browser.windows.is_empty()) {
            let to_read = to_read.then_some(theirs);
            self.came_up
                .look(self.desk.clone(), opener, link, windows, touches, to_read);
        }
        Ok(done)
    }

    /// `None`: it does not come.
    pub(super) fn bring_forward(&mut self, app: &App, window: &AppWindow, ticket: &Ticket) -> Option<Done> {
        let goal = Goal {
            window: &window.window,
            name: &window.name,
            tab: None,
            place: None,
        };
        let done = self.go_to(app, &goal, true, ticket).ok()?;
        // The browser is not what a link names.
        Some(Done { opened: None, ..done })
    }

    /// What the browsers show that run. One that has the page is enough.
    fn browsers(&self, link: &str, scope: &Scope) -> Result<Vec<Open>, Refusal> {
        let mut apps = self.apps_in(scope)?;
        apps.retain(|app| app.path.as_ref().is_some_and(|path| self.workspace.is_browser(path)));
        Ok(what_browsers_show(&*self.desk, apps, |page| is_same_page(link, page)))
    }

    /// The window that shows the page of the link, perhaps since a tab in it was
    /// pressed: the one that came up for this link before, or the only one whose
    /// name fits. And the tab, if the window names it.
    fn window_with<'a>(
        &self,
        link: &str,
        open: &'a [Open],
        ticket: &Ticket,
    ) -> Option<(&'a App, &'a AppWindow, Option<&'a Tab>)> {
        let has_it = |window: &AppWindow| window.page.as_ref().is_some_and(|page| is_same_page(link, page));
        if let Some((app, window)) = windows(open).find(|(_, window)| has_it(window)) {
            return Some((app, window, window.tab_on()));
        }
        let ours = self.came_up.tab_of(link);
        let is_ours = |tab: &Tab| ours.as_ref().is_some_and(|ours| ours.is(&*tab.button));
        if let Some((app, window, tab)) = tabs(open).find(|(.., tab)| is_ours(tab))
            && shows(window, tab, |page| leads_to(link, page), ticket)
        {
            return Some((app, window, Some(tab)));
        }
        let mut fitting = tabs(open).filter(|(.., tab)| may_be_called(link, &tab.name));
        let (Some((app, window, tab)), None) = (fitting.next(), fitting.next()) else {
            return None;
        };
        let is_it = !is_ours(tab) && shows(window, tab, |page| is_same_page(link, page), ticket);
        is_it.then_some((app, window, Some(tab)))
    }
}

/// Those that a link may go to. In a private window the user is somebody else.
pub(super) fn windows(open: &[Open]) -> impl Iterator<Item = (&App, &AppWindow)> {
    let all = open
        .iter()
        .flat_map(|Open { app, windows }| windows.iter().map(move |window| (app, window)));
    all.filter(|(app, window)| !is_private(&window.name, &app.name))
}

pub(super) fn tabs(open: &[Open]) -> impl Iterator<Item = (&App, &AppWindow, &Tab)> {
    windows(open).flat_map(|(app, window)| window.tabs.iter().map(move |tab| (app, window, tab)))
}

/// Chrome says so right behind its own name, whatever the language: "Inbox -
/// Google Chrome (Incognito)".
fn is_private(window: &str, app: &str) -> bool {
    let rest = window.rsplit_once(app).map(|(_, rest)| rest.trim_start());
    rest.is_some_and(|rest| rest.starts_with(['(', '（', '[']))
}

/// Whether the tab has the right page: it is pressed, and then its window says
/// which one it shows. If that is another one, or none in time, the tab that was
/// on before comes back. When nobody knows which that was, none is pressed.
pub(super) fn shows(window: &AppWindow, tab: &Tab, is_right: impl Fn(&str) -> bool, ticket: &Ticket) -> bool {
    if tab.is_on == Some(true) {
        return window.page.as_deref().is_some_and(is_right);
    }
    let Some(before) = window.tab_on().filter(|_| ticket.holds()) else {
        return false;
    };
    if !tab.button.perform("AXPress") {
        return false;
    }
    let until = Instant::now() + SHOWS_WITHIN;
    let is_there = loop {
        let page = address_in(&window.window, until);
        match page.as_deref() {
            Some(page) if is_right(page) => break true,
            // At first it can still be the page of the other tab.
            page if page.is_some() && page != window.page.as_deref() => break false,
            _ if Instant::now() >= until || !ticket.rest(LOOK) => break false,
            _ => {}
        }
    };
    if !is_there {
        before.button.perform("AXPress");
    }
    is_there
}
