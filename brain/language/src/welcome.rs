//! For whoever has never used it: what to do first, and where it lives.

use crate::told::Around;

#[derive(Debug)]
pub struct Texts {
    // To try. What is in quotes is for them to say.
    pub open: &'static str,
    pub write: &'static str,
    pub mute_with_control: &'static str,
    pub mute: fn(keys: &str) -> String,
    /// In the list of what is new too.
    pub report: &'static str,

    /// Over them: so many percent of its speech model are here.
    pub loads: fn(percent: f64) -> String,
    /// Of the light beside it, until then.
    pub not_yet: &'static str,
    /// By the switch in the settings of macOS that they have to click on.
    pub click_here: &'static str,

    // At its icon in the menu bar. The second has keys in it.
    pub home: &'static str,
    pub home_with_keys: Around,
    /// Where nobody sees it.
    pub no_home: &'static str,
    pub no_home_with_keys: Around,
}
