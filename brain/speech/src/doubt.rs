//! A word that may only have been a noise. It is written as the tags for noise are, so
//! whoever cleans a transcript has nothing left of it, and whoever has just asked the
//! user something can still read it.

/// Nobody writes a tag like that for a noise.
const BEGINS: &str = "(? ";
const ENDS: &str = ")";

/// These words, which the speech model is not sure of.
pub fn in_doubt(words: &str) -> String {
    format!("{BEGINS}{words}{ENDS}")
}

/// The words, when all of the text is in doubt.
pub fn doubted(text: &str) -> Option<&str> {
    let words = text.strip_prefix(BEGINS)?.strip_suffix(ENDS)?;
    (!words.contains(ENDS)).then_some(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clean_transcript;

    #[test]
    fn a_word_in_doubt_is_a_noise_unless_somebody_asks_for_it() {
        let yeah = in_doubt("Yeah.");
        assert_eq!((clean_transcript(&yeah).as_str(), doubted(&yeah)), ("", Some("Yeah.")));
        let more = format!("{yeah} Open the mail.");
        assert_eq!(clean_transcript(&more), "Open the mail.");
        for text in ["Yeah.", "(coughing)", "", &more, &format!("{yeah} {yeah}")] {
            assert_eq!(doubted(text), None, "{text}");
        }
    }
}
