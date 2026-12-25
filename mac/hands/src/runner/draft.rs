//! A line that is there to send what is written has done so when that has left
//! its field.
//!
//! In some fields a Return begins a new line, a button can be off, and a page
//! can be too busy. Who only posts the key hears nothing of that. In a browser the
//! field can go with its page, and the next one may take its time.
//!
//! After a Return, a field of one line may keep it: a search does, and so does a
//! size. Only one for a message has to be empty.

use std::time::{Duration, Instant};

use dardo_lines::Deed;
use dardo_protocol::NotDone;
use dardo_system::{Desk, Facts, Handle};

use super::Runner;
use crate::brake::Ticket;
use crate::echo::{app_of, letters};
use crate::order::{Action, Done, Order, Refusal, Scope};
use crate::tabs::shown_by;
use crate::web::{AtRest, page_around, was_left};

const LOOK: Duration = Duration::from_millis(10);
/// For a browser to say that no other page is on its way, before the key goes
/// down.
const TELLS_WITHIN: Duration = Duration::from_millis(150);
/// An app may take that long to say what was just typed.
const SHOWS_WITHIN: Duration = Duration::from_millis(100);
const LEAVES_WITHIN: Duration = Duration::from_millis(700);
/// With another page on its way. Most are there by then. Nobody tells the user
/// why it takes longer, and a model that looks can.
pub(super) const LOADS_WITHIN: Duration = Duration::from_secs(5);
/// So many letters tell a text by its start. The field may still change its end.
const START: usize = 24;
/// What a field for a message is called, in the languages that Dardo hears.
const MESSAGE: &str = "message|mensaje|nachricht|messaggi|mensagem|bericht|wiadomo|μήνυμα|رسالة|メッセージ|메시지|消息|信息|訊息|tin nhắn";

struct Draft {
    field: Handle,
    start: String,
    /// The number of the one it is in.
    window: Option<u32>,
}

impl Runner {
    /// The same as `run`, for an order that is there to send what is written.
    pub fn run_to_send(&mut self, order: &Order, scope: &Scope, ticket: &Ticket) -> Result<Done, Refusal> {
        let brings_it = match order {
            Order::Act(Action::Type(_)) => true,
            Order::Use(it) => matches!(it.deed, Deed::Type(_)),
            _ => false,
        };
        let before = (!brings_it).then(|| self.draft(order, scope, ticket)).flatten();
        let has_one = brings_it || before.is_some();
        let web = has_one.then(|| self.web_at_rest(order, scope)).flatten();
        let done = self.run(order, scope, ticket)?;
        let draft = match brings_it {
            true => self.draft(order, scope, ticket),
            false => before,
        };
        if draft.is_some_and(|draft| !draft.leaves(&*self.desk, web.as_ref(), ticket)) {
            self.let_go();
            return Err(Refusal::new(NotDone::StillThere).since(done.at));
        }
        Ok(done)
    }

    /// What the field has that gets the keys. `None`: nothing, or nobody may know.
    fn draft(&self, order: &Order, scope: &Scope, ticket: &Ticket) -> Option<Draft> {
        let keys = self.keys_of(order, scope)?;
        let app = self.desk.elements(app_of(&*self.desk, keys)?);
        let (field, facts) = self.field_of(&app).filter(|(_, facts)| !facts.is_secret())?;
        if !clicks(order) && may_keep_it(&facts) {
            return None;
        }
        let window = facts
            .area
            .and_then(|area| self.desk.window_of(app.pid(), area.center()));
        let window = window.map(|window| window.id);
        let until = Instant::now() + SHOWS_WITHIN;
        loop {
            let start: String = letters(&field.value()?).take(START).collect();
            if !start.is_empty() {
                return Some(Draft { field, start, window });
            }
            if Instant::now() >= until || !ticket.rest(LOOK) {
                return None;
            }
        }
    }

    /// Of the app that gets the keys, before it does. `None`: it is no browser.
    fn web_at_rest(&self, order: &Order, scope: &Scope) -> Option<AtRest> {
        let app = app_of(&*self.desk, self.keys_of(order, scope)?)?;
        let path = self.desk.running(app)?.path?;
        let is_browser = self.workspace.is_browser(&path);
        let window = is_browser.then(|| shown_by(&self.desk.glance(app))).flatten()?;
        Some(AtRest::of(&window, Instant::now() + TELLS_WITHIN))
    }
}

/// What a button sends is gone, whatever it was written in.
fn clicks(order: &Order) -> bool {
    match order {
        Order::Act(action) => matches!(action, Action::Click { .. }),
        Order::Use(it) => it.deed == Deed::Press,
        _ => false,
    }
}

/// Of one line, and for no message: what is still there after a Return says nothing.
fn may_keep_it(field: &Facts) -> bool {
    let names = [&field.title, &field.label, &field.placeholder, &field.id].map(|name| name.to_lowercase());
    let is_for_a_message = || {
        MESSAGE
            .split('|')
            .any(|word| names.iter().any(|name| name.contains(word)))
    };
    field.role != "AXTextArea" && !is_for_a_message()
}

/// Whether a text that has been in its field for so long can still leave it.
/// `loads`: another page is on its way.
pub(super) fn can_leave(after: Duration, loads: impl FnOnce() -> bool) -> bool {
    after < LEAVES_WITHIN || after < LOADS_WITHIN && loads()
}

impl Draft {
    /// Whether it does in time. `web`: how its browser was before. Nobody asks any
    /// more after a stop.
    fn leaves(&self, desk: &dyn Desk, web: Option<&AtRest>, ticket: &Ticket) -> bool {
        let began = Instant::now();
        let page = web.and_then(|_| page_around(&self.field));
        while self.is_there(desk) && !page.as_ref().is_some_and(was_left) {
            if !can_leave(began.elapsed(), || web.is_some_and(AtRest::is_over)) {
                return false;
            }
            if !ticket.rest(LOOK) {
                break;
            }
        }
        true
    }

    /// A field that is gone or says nothing has nothing in it. When its window
    /// closes, as that of a mail does, it may go on saying what it held.
    fn is_there(&self, desk: &dyn Desk) -> bool {
        let is_open = |id| desk.windows().iter().any(|window| window.id == id);
        let value = self.field.value().unwrap_or_default();
        let mut shown = letters(&value);
        let says_it = self.start.chars().all(|letter| shown.next() == Some(letter));
        says_it && self.window.is_none_or(is_open)
    }
}
