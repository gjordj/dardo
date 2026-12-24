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
    /// They have something more to do, on their own list.
    PutOnTheirList,
    /// It hears them again: they had muted it.
    Unmuted,
    /// They wanted what went wrong to be reported.
    Reported,
    /// They wanted to know what is new.
    AskedWhatIsNew,
    /// Other programs may ask it for something from now on.
    LetProgramsAsk,
    /// The arrow is not beside their mouse all the time any more.
    HidTheArrow,
}

/// To try, in both lists.
pub(super) const REPORT_THIS: [&str; 2] = [
    "If something fails, say “report this”",
    "Si algo falla, di «reporta esto»",
];

/// One click, and that was all of it.
pub(super) fn is_a_press(order: &Order) -> bool {
    let is_click = |did: &OrderLine| did.how == OrderLine::OK && did.line.starts_with("click ");
    order.who.is_none() && order.ended == End::Done && matches!(&order.did[..], [did] if is_click(did))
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
