//! What comes of what they say and press, for the lists of what they can try.

use dardo_lines::Verb;
use dardo_protocol::brain::{End, Order, OrderLine};

use super::App;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Did<'a> {
    /// The agent has run a line, and this is what it does.
    Ran(&'a Verb),
    /// It has written something into an app.
    Wrote,
    /// They wanted something pressed and nothing else, and it was.
    Pressed,
    /// That was in the menus, which stay closed.
    PressedInAMenu,
    /// There is something more for it to remember.
    ToldItMore,
    /// It hears them again: they had muted it.
    Unmuted,
    /// They wanted what went wrong to be reported.
    Reported,
    /// Its list has the steps of something written, each with its number.
    BeganWrittenSteps,
}

/// One line that pressed something, and that was all of it.
pub(super) fn press(order: &Order) -> Option<Did<'static>> {
    let [did] = &order.did[..] else { return None };
    if order.who.is_some() || order.ended != End::Done || did.how != OrderLine::OK {
        return None;
    }
    let ways = [("click ", Did::Pressed), ("choose ", Did::PressedInAMenu)];
    let way = ways.into_iter().find(|(begins, _)| did.line.starts_with(begins));
    way.map(|(_, did)| did)
}

impl App {
    pub(super) fn did(&mut self, did: Did) {
        if let Some(welcome) = &mut self.welcome {
            welcome.did(did);
        }
        if let Some(news) = &mut self.news {
            news.did(did);
        }
    }
}
