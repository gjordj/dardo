//! A link that follows another one of its site goes into the tab of that one.

use std::time::{Duration, Instant};

use dardo_lines::Deed;
use dardo_system::{App, Attribute, Handle};

use super::Runner;
use super::again::windows;
use super::open::SHOWS_WITHIN;
use super::send::{LOOK, is_so_within};
use crate::address::can_replace;
use crate::brake::Ticket;
use crate::open_now::Open;
use crate::order::{Action, Done, Order, Scope};
use crate::tabs::AppWindow;
use crate::web::{address_in, field_with};

/// How long the field of the address may take for each step.
const TAKES: Duration = Duration::from_millis(500);

/// A browser goes on with an address by itself within that time.
const COMPLETES: Duration = Duration::from_millis(100);

impl Runner {
    /// The tab came up for another page of the site just now, is still on, and
    /// nobody did anything since. `None`: there is no such tab, or it did not
    /// take the link, and is as it was.
    pub(super) fn open_in_same_tab(
        &mut self,
        link: &str,
        open: &[Open],
        scope: &Scope,
        ticket: &Ticket,
    ) -> Option<Done> {
        let touches = self.touches();
        let ours = self.came_up.just_now(touches, Instant::now())?;
        let (app, window) =
            windows(open).find(|(_, window)| window.tab_on().is_some_and(|tab| tab.button.is(&*ours)))?;
        let page = window.page.as_deref().filter(|page| can_replace(link, page))?;
        let done = self.open_over(page, link, (app, window), scope, ticket)?;
        self.came_up.is_in(ours, link, touches, None);
        Some(done)
    }

    /// The link goes where that page is, which the window shows. `None`: the tab did
    /// not take it, and is as it was.
    pub(super) fn open_over(
        &mut self,
        page: &str,
        link: &str,
        (app, window): (&App, &AppWindow),
        scope: &Scope,
        ticket: &Ticket,
    ) -> Option<Done> {
        let field = field_with(page, &window.window, Instant::now() + TAKES).filter(|_| ticket.holds())?;
        let done = self.bring_forward(app, window, ticket)?;
        let is_sent = self.sends_off(link, &field, scope, ticket);
        let has_left = || address_in(&window.window, Instant::now() + TAKES).is_some_and(|now| now != page);
        let has_the_keys = || self.has_the_keys(&field);
        let Some(at) = is_sent.then(|| goes(ticket, has_left, has_the_keys)).flatten() else {
            field.set("AXValue", Attribute::Text(page.into()));
            return None;
        };
        Some(Done { at, ..done })
    }

    /// Each step is seen before the next one. What the browser puts behind the
    /// link would lead elsewhere.
    fn sends_off(&mut self, link: &str, field: &Handle, scope: &Scope, ticket: &Ticket) -> bool {
        let holds_the_link = || field.value().as_deref() == Some(link);
        let goes_on = || is_so_within(COMPLETES, ticket, || !holds_the_link());
        let is_ready = field.focus()
            && is_so_within(TAKES, ticket, || self.has_the_keys(field))
            && field.set("AXValue", Attribute::Text(link.into()))
            && is_so_within(TAKES, ticket, holds_the_link)
            && !goes_on()
            && self.has_the_keys(field)
            && ticket.holds();
        // Safari's field can be told to go. Chrome's waits for the key.
        is_ready
            && match field.can("AXConfirm") {
                true => field.perform("AXConfirm"),
                false => self.act(&Action::Press(vec!["return"]), scope, None, ticket).is_ok(),
            }
    }

    fn has_the_keys(&self, field: &Handle) -> bool {
        let focused = self.desk.glance(field.pid()).focused();
        focused.is_some_and(|focused| focused.is(&**field))
    }

    /// Another number once the user has touched the Mac, or a line has written
    /// something.
    pub(super) fn touches(&self) -> u32 {
        self.desk.touches().wrapping_add(self.written)
    }
}

/// What a line writes may be lost when another page comes. A click is not.
pub(super) fn writes(order: &Order) -> bool {
    match order {
        Order::Act(action) => matches!(action, Action::Type(_) | Action::Press(_)),
        Order::Use(it) => matches!(it.deed, Deed::Type(_)),
        // It may be Paste.
        Order::Choose(_) => true,
        Order::Open(_) | Order::Read(_) | Order::HasRead | Order::Tab(_) | Order::Cancel { .. } | Order::Copy(_) => {
            false
        }
    }
}

/// The last moment when the page was not another one yet. It may take longer
/// than anybody waits: then the field has let go of the keys. `None`: nothing
/// happens.
fn goes(ticket: &Ticket, has_left: impl Fn() -> bool, has_the_keys: impl Fn() -> bool) -> Option<Instant> {
    let until = Instant::now() + SHOWS_WITHIN;
    let mut not_yet = Instant::now();
    loop {
        let now = Instant::now();
        if has_left() {
            return Some(not_yet);
        }
        if now >= until || !ticket.rest(LOOK) {
            return (!has_the_keys()).then_some(not_yet);
        }
        not_yet = now;
    }
}
