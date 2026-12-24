//! Shortcuts of the user's own that they say: "correo" for "abre Gmail".

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

/// A few words of theirs, and the order that they stand for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpokenShortcut {
    pub says: String,
    pub means: String,
}

/// They can change while a brain runs, and all who have them see it at once, as
/// with [`Words`](super::Words). In a file they are a table: `correo = "abre Gmail"`.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, String>", into = "BTreeMap<String, String>")]
pub struct SpokenShortcuts(Arc<Mutex<Known>>);

#[derive(Clone)]
struct Known {
    own: Vec<SpokenShortcut>,
    numbers: bool,
}

impl SpokenShortcuts {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `numbers`: whether "dos" goes to the second tab of the terminal. That one
    /// is there without their help.
    pub fn set(&self, own: Vec<SpokenShortcut>, numbers: bool) {
        *self.known() = Known { own, numbers };
    }

    /// Of their own, the newest at the end.
    pub fn list(&self) -> Vec<SpokenShortcut> {
        self.known().own.clone()
    }

    pub fn change<T>(&self, change: impl FnOnce(&mut Vec<SpokenShortcut>) -> T) -> T {
        change(&mut self.known().own)
    }

    pub fn numbers(&self) -> bool {
        self.known().numbers
    }
}

impl Default for Known {
    fn default() -> Known {
        Known {
            own: vec![],
            numbers: true,
        }
    }
}

/// An address can be in them, and they are in no log.
impl fmt::Debug for SpokenShortcuts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} shortcuts", self.known().own.len())
    }
}

impl From<BTreeMap<String, String>> for SpokenShortcuts {
    fn from(table: BTreeMap<String, String>) -> SpokenShortcuts {
        let own = table.into_iter().map(|(says, means)| SpokenShortcut { says, means });
        let shortcuts = SpokenShortcuts::default();
        shortcuts.set(own.collect(), shortcuts.numbers());
        shortcuts
    }
}

impl From<SpokenShortcuts> for BTreeMap<String, String> {
    fn from(shortcuts: SpokenShortcuts) -> BTreeMap<String, String> {
        let own = shortcuts.list().into_iter();
        own.map(|SpokenShortcut { says, means }| (says, means)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail() -> SpokenShortcut {
        SpokenShortcut {
            says: "correo".into(),
            means: "abre Gmail".into(),
        }
    }

    #[test]
    fn all_who_have_them_see_a_change() {
        let shortcuts = SpokenShortcuts::default();
        let others = shortcuts.clone();
        assert!(others.list().is_empty() && others.numbers());
        shortcuts.set(vec![mail()], false);
        assert_eq!((others.list(), others.numbers()), (vec![mail()], false));
        others.change(Vec::clear);
        assert_eq!((shortcuts.list(), shortcuts.numbers()), (vec![], false));
    }

    #[test]
    fn a_log_has_only_how_many_there_are() {
        let shortcuts = SpokenShortcuts::default();
        shortcuts.set(vec![mail()], true);
        assert_eq!(format!("{shortcuts:?}"), "1 shortcuts");
    }

    #[test]
    fn in_a_file_they_are_a_table() {
        let written = "correo = \"abre Gmail\"\n";
        let shortcuts: SpokenShortcuts = toml::from_str(written).unwrap();
        assert_eq!((shortcuts.list(), shortcuts.numbers()), (vec![mail()], true));
        assert_eq!(toml::to_string(&shortcuts).unwrap(), written);
    }
}
