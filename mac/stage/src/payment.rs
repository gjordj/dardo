//! What there is to see of a payment that waits for them.

/// What its card says, in their language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayWords {
    /// What stands before the two words to say, and between them: "Say", "or".
    pub say: [&'static str; 2],
    pub no: &'static str,
    /// The only yes that pays: "Yes, pay".
    pub yes: &'static str,
    /// The page has the order: "Paid".
    pub paid: &'static str,
    /// Nothing goes out: "Canceled".
    pub cancelled: &'static str,
}
