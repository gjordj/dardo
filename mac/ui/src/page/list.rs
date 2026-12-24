//! The list of the pages at the left of the window.

use super::{Do, Sign};

/// Some of them that belong together, under a name.
#[derive(Clone, PartialEq)]
pub struct Group {
    pub name: &'static str,
    pub pages: Vec<Entry>,
}

#[derive(Clone, PartialEq)]
pub struct Entry {
    pub name: &'static str,
    pub sign: Sign,
    /// They look at it now.
    pub is_chosen: bool,
    pub open: Do<()>,
}
