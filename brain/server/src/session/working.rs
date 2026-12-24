//! Whoever waits for a task. When they go, it stops.

use std::rc::Rc;

use super::workplace::Workplace;

pub struct Working {
    place: Rc<Workplace>,
    /// `None`: it does not need them any more.
    task: Option<u64>,
    /// What it stops with.
    why: &'static str,
}

impl Working {
    pub fn on(task: u64, place: Rc<Workplace>, why: &'static str) -> Working {
        Working {
            place,
            task: Some(task),
            why,
        }
    }

    /// It is over, or goes on without them.
    pub fn leaves_it(mut self) {
        self.task = None;
    }
}

impl Drop for Working {
    fn drop(&mut self) {
        if self.task.is_some() && self.task == self.place.board.current() {
            self.place.floor.interrupt(self.why);
        }
    }
}
