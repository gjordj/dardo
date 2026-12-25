//! The other program that gave an order, and what it hears of it: what is done and
//! said for it, one after another, and how it ended.

use dardo_data::{Did, Entry};
use tokio::sync::watch;

pub struct Asker {
    /// The one that it gives itself.
    pub name: String,
    hears: watch::Sender<Heard>,
}

#[derive(Debug, Clone, Default)]
pub struct Heard {
    /// What was done, said or asked last. Empty: nothing yet.
    pub last: String,
    /// To the user, one after another.
    pub said: Vec<String>,
    /// `None`: it goes on.
    pub over: Option<Entry>,
}

impl Asker {
    pub fn new(name: &str) -> (Asker, watch::Receiver<Heard>) {
        let (hears, heard) = watch::channel(Heard::default());
        let name = name.into();
        (Asker { name, hears }, heard)
    }

    /// A line had its turn.
    pub fn did(&self, did: &Did) {
        if did.acts() {
            self.hears.send_modify(|heard| heard.last = did.to_string());
        }
    }

    /// The user reads this now, or hears it.
    pub fn says(&self, words: &str) {
        self.hears.send_modify(|heard| {
            // At its end a model may say once more what it has said.
            if !words.is_empty() && heard.said.last().is_none_or(|last| last != words) {
                heard.last = words.into();
                heard.said.push(words.into());
            }
        });
    }

    /// The user has to answer this first.
    pub fn asks(&self, question: &str) {
        self.hears
            .send_modify(|heard| heard.last = format!("waits for the user's yes: “{question}”"));
    }

    /// Only the user can do that, and it waits for them.
    pub fn leaves(&self, what: &str) {
        self.hears
            .send_modify(|heard| heard.last = format!("waits for the user to do this: “{what}”"));
    }

    /// Nobody works for it any more.
    pub fn over(&self, order: &Entry) {
        self.hears.send_modify(|heard| heard.over = Some(order.clone()));
    }
}
