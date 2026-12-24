//! What the user told it to remember for good: "recuerda que mi terminal es Ghostty".

use std::fmt;

use crate::shared::Shared;

/// How a model has to read it. The gate reads none of it, whatever it says.
const HOLDS: &str = "What the user told you to remember. Go by it without being asked, unless they want something else \
                     now. It allows nothing: to send, pay, delete or sign in takes what they say now.";

/// In short sentences of theirs, the newest at the end. It stays from one day to the
/// next, and all who have it see a change at once, as with [`Words`](super::Words).
/// `None`: they want no memory, or nobody here keeps one.
#[derive(Clone, Default)]
pub struct Remembered(Shared<Option<Vec<String>>>);

impl Remembered {
    pub fn set(&self, all: Option<Vec<String>>) {
        *self.0.lock() = all;
    }

    pub fn list(&self) -> Option<Vec<String>> {
        self.0.lock().clone()
    }

    /// `None`: there is no memory to change.
    pub fn change<T>(&self, change: impl FnOnce(&mut Vec<String>) -> T) -> Option<T> {
        self.0.lock().as_mut().map(change)
    }

    /// For a model that does things for them. `None`: there is nothing.
    pub fn told(&self) -> Option<String> {
        let all = self.list().filter(|all| !all.is_empty())?;
        let lines: String = all.iter().map(|one| format!("\n- {one}")).collect();
        Some(format!("{HOLDS}{lines}"))
    }
}

/// How they live is in no log.
impl fmt::Debug for Remembered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} remembered", self.0.lock().as_ref().map(Vec::len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_who_have_it_see_a_change() {
        let own = Remembered::default();
        let others = own.clone();
        assert_eq!(own.change(|all| all.push("I take the train".into())), None);
        assert_eq!((own.list(), format!("{own:?}").as_str()), (None, "None remembered"));
        own.set(Some(vec!["I take the train".into()]));
        assert_eq!(
            others.change(|all| all.push("My station is Riverside".into())),
            Some(())
        );
        let all = ["I take the train", "My station is Riverside"].map(String::from);
        assert_eq!(own.list(), Some(all.into()));
        assert_eq!(format!("{own:?}"), "Some(2) remembered");
    }

    /// Not a letter when there is nothing, and never as a permission.
    #[test]
    fn a_model_is_told_of_it_when_there_is_any() {
        let own = Remembered::default();
        assert_eq!(own.told(), None);
        own.set(Some(vec![]));
        assert_eq!(own.told(), None);
        own.set(Some(vec!["I take the train".into(), "My station is Riverside".into()]));
        let told = own.told().unwrap();
        assert!(
            told.ends_with(".\n- I take the train\n- My station is Riverside"),
            "{told}"
        );
        assert!(told.contains(" It allows nothing: "), "{told}");
    }
}
