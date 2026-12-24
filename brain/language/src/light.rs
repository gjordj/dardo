//! What the light of the companion means, said beside it the first time.

use crate::told::Around;

#[derive(Debug)]
pub struct Texts {
    pub hears: &'static str,
    pub thinks: &'static str,
    pub offline: &'static str,
    /// Around the keys that end it.
    pub muted: Around,
}
