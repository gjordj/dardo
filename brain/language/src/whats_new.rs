//! The card with what is new since they were here last, to try. What is in quotes is
//! for them to say.

use crate::told::Around;

#[derive(Debug)]
pub struct Texts {
    pub title: &'static str,

    pub press_a_button: &'static str,
    pub one_window: &'static str,
    pub remember: &'static str,
    pub press_in_a_menu: &'static str,
    pub steps_of_a_note: &'static str,

    /// Under them, around the keys, where it does not hear them.
    pub to_talk: Around,
}
