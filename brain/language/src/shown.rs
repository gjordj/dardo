//! Which language Dardo shows by itself what it shows. What it answers is in the one
//! that they speak: that is another thing, and they may differ.

use crate::{Language, WRITTEN};

/// `chosen`: the code of the one that they picked, if they did. `languages`: those of
/// their computer, the one that they like best first. What nobody has written yet
/// counts as if it was not there.
pub fn shown_in(chosen: Option<&str>, languages: &[String]) -> Language {
    let written = WRITTEN.map(|(language, _)| language);
    let chosen = chosen.and_then(Language::of);
    chosen
        .filter(|language| written.contains(language))
        .or_else(|| Language::first_of(languages, &written))
        .unwrap_or(Language::English)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_one_they_chose_or_else_the_first_of_their_computer_or_else_english() {
        const ENGLISH: Language = Language::English;
        const SPANISH: Language = Language::Spanish;
        for (chosen, languages, shown) in [
            // Their Mac is in English, whatever they speak to it.
            (None, &["en-US", "es-ES"][..], ENGLISH),
            (Some("es"), &["en-US", "es-ES"], SPANISH),
            (Some("en"), &["es-ES"], ENGLISH),
            (Some("es"), &[], SPANISH),
            (None, &["es-MX"], SPANISH),
            // The first of theirs that somebody has written.
            (None, &["ca-ES", "es-ES", "en-GB"], SPANISH),
            (None, &["fr-FR", "en-US", "es-ES"], ENGLISH),
            // Nobody has written any of theirs.
            (None, &["fr-FR"], ENGLISH),
            (None, &["ja-JP", "zh-Hans"], ENGLISH),
            (None, &[], ENGLISH),
            // They chose one that a later Dardo has.
            (Some("fr"), &["es-ES"], SPANISH),
            (Some("fr"), &["fr-FR"], ENGLISH),
            (Some("klingon"), &["es-ES"], SPANISH),
            (Some(""), &["es-ES"], SPANISH),
        ] {
            let theirs: Vec<String> = languages.iter().map(|code| code.to_string()).collect();
            assert_eq!(shown_in(chosen, &theirs), shown, "{chosen:?} {languages:?}");
        }
    }
}
