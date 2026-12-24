//! The pages that only the agent reads go into one tab, one after another. It
//! closes when nobody needs them any more, unless the user may have done something
//! in it. Better one stays open than that one of theirs closes.

use std::time::Instant;

use dardo_protocol::{Mode, NotDone};
use dardo_system::Handle;

use super::Runner;
use super::again::{shows, tabs};
use super::open::SHOWS_WITHIN;
use super::send::is_so_within;
use crate::brake::Ticket;
use crate::open_now::{Goal, Open};
use crate::order::{Action, Done, Order, Refusal, Scope, Target};
use crate::tabs::{AppWindow, Tab, shown_by, tabs_in, windows_of};
use crate::web::address_in;

impl Runner {
    /// The next page takes the place of the last one, of whatever site that was.
    /// `None`: there is no such tab, or it did not take the link.
    pub(super) fn open_where_it_reads(
        &mut self,
        link: &str,
        open: &[Open],
        scope: &Scope,
        ticket: &Ticket,
    ) -> Option<Done> {
        let (touches, theirs) = (self.touches(), self.desk.touches());
        let ours = self.came_up.reading(theirs)?;
        let (app, window, tab) = tabs(open).find(|(.., tab)| tab.button.is(&*ours))?;
        self.leaves_the_tab_of(window);
        let has_come = |page: &str| tab.is_on == Some(true) || window.page.as_deref() != Some(page);
        if !shows(window, tab, has_come, ticket) {
            return None;
        }
        let page = address_in(&window.window, Instant::now() + SHOWS_WITHIN)?;
        let done = self.open_over(&page, link, (app, window), scope, ticket)?;
        self.came_up.is_in(ours, link, touches, Some(theirs));
        Some(done)
    }

    /// The one that is on there will be on again at the end, unless the agent reads
    /// in it.
    pub(super) fn leaves_the_tab_of(&mut self, window: &AppWindow) {
        let ours = self.reads_in();
        let is_ours = |tab: &Tab| ours.as_ref().is_some_and(|ours| ours.is(&*tab.button));
        if let Some(on) = window.tab_on().filter(|on| !is_ours(on)) {
            self.before_reading = Some(on.button.clone());
        }
    }

    /// Nobody needs the pages any more.
    pub(super) fn has_read(&mut self, scope: &Scope, ticket: &Ticket) -> Result<Done, Refusal> {
        let done = Done::since(Instant::now());
        let before = self.before_reading.clone();
        let Some(before) = before.filter(|_| scope.mode == Mode::Drive) else {
            return Ok(done);
        };
        // The last one may still be on its way.
        is_so_within(SHOWS_WITHIN, ticket, || self.came_up.is_known());
        while let Some(ours) = self.reads_in().filter(|_| ticket.holds()) {
            self.close_tab(&ours, &before, ticket);
            if ticket.holds() {
                // One that stayed is not tried again.
                self.came_up.is_theirs(&ours);
            }
        }
        if !ticket.holds() {
            return Err(Refusal::new(NotDone::Interrupted).since(done.at));
        }
        self.before_reading = None;
        Ok(done)
    }

    /// The tab where only the agent reads, as long as the user touches nothing.
    fn reads_in(&self) -> Option<Handle> {
        self.came_up.reading(self.desk.touches())
    }

    /// By its keys, once it is in front: only some tabs of Chrome have a button for
    /// that. Then what was in front is there again. `None`: it is not certain which
    /// tab that is, or its window would go with it.
    fn close_tab(&mut self, ours: &Handle, before: &Handle, ticket: &Ticket) -> Option<()> {
        let app = self.desk.running(ours.pid())?;
        let (process, front) = (self.desk.process(app.pid)?, self.desk.front()?);
        let windows = windows_of(&self.desk.glance(app.pid), Instant::now() + SHOWS_WITHIN);
        let (window, tab) = windows.iter().find_map(|window| {
            let tab = window.tabs.iter().find(|tab| tab.button.is(&**ours))?;
            Some((window, tab))
        })?;
        let on = window.tab_on().filter(|_| window.tabs.len() > 1)?;
        let theirs = if on.button.is(&**ours) { before } else { &on.button };
        let goal = Goal {
            window: &window.window,
            name: &tab.name,
            tab: Some(tab),
            place: None,
        };
        // Another one of its name can be there instead.
        let is_there = self.go_to(&app, &goal, true, ticket).is_ok()
            && shown_by(&self.desk.glance(app.pid)).is_some_and(|shown| is_on(ours, &shown) == Some(true));
        if is_there && self.reads_in().is_some() {
            let only_there = Scope {
                mode: Mode::Drive,
                app: Some(Target {
                    name: app.name.clone(),
                    shared: Some(process),
                }),
                own: false,
            };
            let closed = self.run(&Order::Act(Action::Press(vec!["cmd", "w"])), &only_there, ticket);
            if closed.is_err_and(|refused| refused.error == NotDone::AsksFirst.as_str()) {
                let _ = self.run(&Order::Cancel { any: false }, &only_there, ticket);
            }
        }
        if self.reads_in().is_some() {
            if is_on(theirs, &window.window) == Some(false) {
                theirs.perform("AXPress");
            }
            if front.pid != app.pid {
                let _ = self.call_forward(&front);
            }
        }
        Some(())
    }
}

/// `None`: the window does not have that tab, or does not say so.
fn is_on(tab: &Handle, window: &Handle) -> Option<bool> {
    let tabs = tabs_in(window, Instant::now() + SHOWS_WITHIN);
    tabs.iter().find(|now| now.button.is(&**tab))?.is_on
}
