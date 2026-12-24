//! What is told in two lengths: a line beside the companion, and all of it for who
//! wants to read it.

#[derive(Debug, Clone, Copy)]
pub struct Told {
    /// Up to 40 characters. The rest would be cut off.
    pub short: &'static str,
    pub full: &'static str,
}

/// The same of what did not work, which has a reason.
#[derive(Debug, Clone, Copy)]
pub struct Failed {
    pub short: &'static str,
    /// The reason ends without a full stop.
    pub full: fn(why: &str) -> String,
}

/// What stands before the keys of a line, which are drawn, and after them.
pub type Around = [&'static str; 2];
