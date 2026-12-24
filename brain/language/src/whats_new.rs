//! The card with what is new since they were here last, to try. What is in quotes is
//! for them to say.

use crate::told::Around;

#[derive(Debug)]
pub struct Texts {
    pub title: &'static str,

    pub see_it_again: &'static str,
    pub let_claude_ask: &'static str,
    pub their_list: &'static str,
    pub hide_the_arrow: &'static str,
    pub press_a_button: &'static str,

    /// Under them, around the keys, where it does not hear them.
    pub to_talk: Around,
}
