//! What the user has to do, with the words that people ask for it.

use crate::pattern::fits_any;

/// Where that is, by a name that [`dardo_lines::itself`] knows.
pub const PLACE: &str = "Dardo list";

/// Only as it is called on the screen. A shopping list may be in some app, and
/// "what do I have to do?" about what they look at.
const WAYS: &[&str] = &[
    "[so] what's|whats [left] on my list [in dardo]",
    "[so] what is [left] on my list [in dardo]",
    "[so] what do i have [left] on my list [in dardo]",
    "show|tell me my list [in dardo]",
    "show|tell me what's|whats [left] on my list [in dardo]",
    "que [me] hay|tengo|queda en mi lista [de dardo]",
    "ensename|muestrame|dime mi lista [de dardo]",
    "ensename|muestrame|dime [lo] que [me] hay|tengo|queda en mi lista [de dardo]",
];

pub fn is_wanted(words: &[&str]) -> bool {
    fits_any(WAYS, words)
}

#[cfg(test)]
mod tests {
    use dardo_lines::itself::{Part, part_of};
    use dardo_text::text::split;

    use super::*;
    use crate::pattern::testing::ways;
    use crate::words::as_order;

    #[test]
    fn every_way_can_be_said() {
        assert_eq!(part_of(PLACE), Some(Part::ToDo));
        for way in WAYS.iter().flat_map(|pattern| ways(pattern)) {
            let words = split(&way);
            assert!(is_wanted(&words), "{way}");
            // Else nobody could say it: the verb is an order by then.
            assert_eq!(as_order(&words), (words[0], 1), "{way}");
        }
    }
}
