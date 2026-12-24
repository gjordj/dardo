//! What went wrong goes to who makes this program, with the words that people
//! have for that.

use crate::pattern::fits;

/// They say it to others, too, and of what others wrote. So it is this only
/// while what did not work is in front of them.
const WAYS: &[&str] = &[
    "report it|this|that",
    "report the|this|that problem|error|bug|failure",
    "reportalo|reportala",
    "reporta esto|eso|este|ese",
    "reporta el|este|ese fallo|error|problema",
    "informa de esto|eso|ello",
    "informa del fallo|error|problema",
];

pub fn is_wanted(words: &[&str]) -> bool {
    WAYS.iter().any(|pattern| fits(pattern, words))
}

#[cfg(test)]
mod tests {
    use freefall_text::text::split;

    use super::*;
    use crate::pattern::testing::ways;
    use crate::words::as_order;

    #[test]
    fn every_way_can_be_said() {
        for way in WAYS.iter().flat_map(|pattern| ways(pattern)) {
            let words = split(&way);
            assert!(is_wanted(&words), "{way}");
            // Else nobody could say it: the verb is an order by then.
            assert_eq!(as_order(&words), (words[0], 1), "{way}");
        }
    }
}
