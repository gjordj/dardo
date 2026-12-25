//! The list of what the user has to do: on its card, and small in a corner of the
//! screen.

#[derive(Debug)]
pub struct Texts {
    /// Over what they told it to keep there.
    pub title: &'static str,
    /// Under the lines of a list that has more of them. They are never fewer than
    /// two.
    pub more: fn(count: usize) -> String,
    /// Which step it is at, of how many.
    pub step: fn(at: usize, all: usize) -> String,
    /// They ask for it, and nothing is on it.
    pub empty: &'static str,

    /// What the buttons of the small one do, and the one on the card.
    pub open: &'static str,
    pub hide: &'static str,
    pub close: &'static str,

    /// The switch in the settings.
    pub in_corner: &'static str,
}

#[cfg(test)]
mod tests {
    use crate::WRITTEN;

    #[test]
    fn it_counts_in_every_language() {
        let told = WRITTEN.map(|(_, texts)| [(texts.list.more)(3), (texts.list.step)(7, 17)]);
        assert_eq!(told[0], ["3 more", "7 of 17"]);
        assert_eq!(told[1], ["3 más", "7 de 17"]);
    }
}
