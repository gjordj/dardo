//! What of Claude Code is missing.

#[derive(Debug)]
pub struct Texts {
    // In a line beside the companion, up to 40 characters.
    pub is_missing: &'static str,
    pub is_signed_out: &'static str,
    pub was_not_told: &'static str,

    // On the first page. A reason is a sentence of its own.
    pub needs_it: &'static str,
    pub comes: &'static str,
    pub did_not_come: fn(why: &str) -> String,
    pub needs_an_account: &'static str,
    pub did_not_sign_in: fn(why: &str) -> String,
}
