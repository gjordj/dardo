//! What its newest versions can do, with the words that people ask for it.

use crate::pattern::fits;

/// Where that is, by a name that [`freefall_lines::itself`] knows.
pub const PLACE: &str = "Freefall news";

const WAYS: &[&str] = &[
    "[so] what's|whats new [in freefall]",
    "[so] what is new [in freefall]",
    "show|tell me what's|whats new [in freefall]",
    "que hay de nuevo [en freefall]",
    "que novedades hay|tienes",
    "que novedades hay en|tiene freefall",
    "cuales son las novedades [de freefall]",
    "ensename|muestrame|dime las novedades [de freefall]",
];

pub fn are_wanted(words: &[&str]) -> bool {
    WAYS.iter().any(|pattern| fits(pattern, words))
}

#[cfg(test)]
mod tests {
    use freefall_lines::itself::{Part, part_of};
    use freefall_text::text::split;

    use super::*;
    use crate::pattern::testing::ways;
    use crate::words::as_order;

    #[test]
    fn every_way_can_be_said() {
        assert_eq!(part_of(PLACE), Some(Part::News));
        for way in WAYS.iter().flat_map(|pattern| ways(pattern)) {
            let words = split(&way);
            assert!(are_wanted(&words), "{way}");
            // Else nobody could say it: the verb is an order by then.
            assert_eq!(as_order(&words), (words[0], 1), "{way}");
        }
    }
}
