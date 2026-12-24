//! What the user has to do, as they told it: "apunta comprar leche".

use std::fmt;

use crate::shared::Shared;

/// Their own list, the newest at the end. It stays from one day to the next, and
/// all who have it see a change at once, as with [`Words`](super::Words).
#[derive(Clone, Default)]
pub struct ToDo(Shared<Vec<String>>);

impl ToDo {
    pub fn set(&self, all: Vec<String>) {
        *self.0.lock() = all;
    }

    pub fn list(&self) -> Vec<String> {
        self.0.lock().clone()
    }

    pub fn change<T>(&self, change: impl FnOnce(&mut Vec<String>) -> T) -> T {
        change(&mut self.0.lock())
    }
}

/// What they have to do is in no log.
impl fmt::Debug for ToDo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} to do", self.0.lock().len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_who_have_it_see_a_change() {
        let own = ToDo::default();
        let others = own.clone();
        own.set(vec!["Buy milk".into()]);
        others.change(|all| all.push("Call Ana".into()));
        assert_eq!(own.list(), ["Buy milk", "Call Ana"]);
        assert_eq!(format!("{own:?}"), "2 to do");
    }
}
