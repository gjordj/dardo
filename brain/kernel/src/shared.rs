//! What several parts have at once, on whatever threads they are.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// All who have it have the same one, and see a change at once.
#[derive(Default)]
pub struct Shared<T>(Arc<Mutex<T>>);

impl<T> Shared<T> {
    /// The others wait until this is dropped.
    pub fn lock(&self) -> MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Shared<T> {
        Shared(self.0.clone())
    }
}

/// The words of the user are in no log, and none of them are `Copy`.
impl<T: Copy + fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lock().fmt(f)
    }
}

impl<T> From<T> for Shared<T> {
    fn from(it: T) -> Shared<T> {
        Shared(Arc::new(Mutex::new(it)))
    }
}
