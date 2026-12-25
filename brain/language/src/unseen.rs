//! The card that says why it sees nothing, and what stands beside the companion while
//! it does not look.

#[derive(Debug)]
pub struct Texts {
    pub none_came: &'static str,
    pub cannot_be_read: &'static str,
    /// A sentence after one of those.
    pub still_works: &'static str,

    // What was tried.
    pub asked: &'static str,
    /// Both sizes, such as "800 x 400".
    pub asked_for: fn(picture: &str, screen: &str) -> String,
    /// `asked`: one of those two.
    pub none_in: fn(asked: &str, seconds: u64) -> String,
    pub came_unreadable: fn(asked: &str) -> String,
    pub asked_again: &'static str,

    pub sees_now: &'static str,

    // Why it does not look now, and what helps.
    pub needs_accessibility: &'static str,
    pub something_asks: &'static str,
    pub in_a_password_field: &'static str,
    pub page_unknown: &'static str,
    pub page_too_large: &'static str,
    pub page_hidden: &'static str,
    pub cannot_follow: &'static str,
}
