//! What its newest versions can do, with the words that people ask for it.

use crate::pattern::fits;

/// Where that is, by a name that [`dardo_lines::itself`] knows.
pub const PLACE: &str = "Dardo news";

const WAYS: &[&str] = &[
    "[so] what's|whats new [in dardo]",
    "[so] what is new [in dardo]",
    "show|tell me what's|whats new [in dardo]",
    "que hay de nuevo [en dardo]",
    "que novedades hay|tienes",
    "que novedades hay en|tiene dardo",
    "cuales son las novedades [de dardo]",
    "ensename|muestrame|dime las novedades [de dardo]",
];

pub fn are_wanted(words: &[&str]) -> bool {
    WAYS.iter().any(|pattern| fits(pattern, words))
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
        assert_eq!(part_of(PLACE), Some(Part::News));
        for way in WAYS.iter().flat_map(|pattern| ways(pattern)) {
            let words = split(&way);
            assert!(are_wanted(&words), "{way}");
            // Else nobody could say it: the verb is an order by then.
            assert_eq!(as_order(&words), (words[0], 1), "{way}");
        }
    }
}
