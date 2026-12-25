//! Whether the model thinks about what they said, for them to see: from the moment that they
//! have finished until it is done with that. When a line of it runs one sees that anyway.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::Job;
use tokio::time::sleep;

use crate::desk::{Desk, News};

/// What is over within a blink shows nothing. An order that needs no model runs some hundredths
/// of a second after they have finished, and so does what the model has written by then. Else its
/// first line comes four tenths after that, at the very least.
pub const BLINK: Duration = Duration::from_millis(150);

pub struct Thinking {
    desk: Rc<dyn Desk>,
    /// They have finished, and the model is not done with it.
    is_asked: Cell<bool>,
    /// It can do nothing about it now.
    waits: Cell<bool>,
    is_told: Cell<bool>,
    soon: RefCell<Option<Job<()>>>,
}

impl Thinking {
    /// Nobody hears anything of it until it [begins](Thinking::begins).
    pub fn new(desk: Rc<dyn Desk>) -> Rc<Thinking> {
        Rc::new(Thinking {
            desk,
            is_asked: Cell::default(),
            waits: Cell::default(),
            is_told: Cell::default(),
            soon: RefCell::default(),
        })
    }

    /// The model has something to answer. It is told after so long, unless that is over by then.
    pub fn begins(self: &Rc<Self>, after: Duration) {
        let this = self.clone();
        let begins = async move {
            sleep(after).await;
            this.is_asked.set(true);
            this.tell();
        };
        self.soon.replace(Some(Job::spawn(begins)));
    }

    /// They talk on, or it is done, or it was stopped.
    pub fn ends(&self) {
        self.soon.take();
        self.is_asked.set(false);
        self.tell();
    }

    /// Whether it waits for the internet, or for something that the screen does not show yet.
    pub fn waits(&self, waits: bool) {
        self.waits.set(waits);
        self.tell();
    }

    fn tell(&self) {
        let thinks = self.is_asked.get() && !self.waits.get();
        if self.is_told.replace(thinks) != thinks {
            self.desk.tell(News::Thinks(thinks));
        }
    }
}
