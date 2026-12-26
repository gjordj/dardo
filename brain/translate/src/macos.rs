//! What macOS itself shows of the app: why Dardo wants the microphone, the screen… It looks for
//! that in the app, in a folder for each language. The folders are also how it knows which
//! languages the app has, for its own settings and for the menus that it puts into it.

use crate::language::Languages;
use crate::line::quote;

/// In the files of the languages, and as macOS calls each.
const REASONS: [(&str, &str); 4] = [
    ("accessibility", "NSAccessibilityUsageDescription"),
    ("microphone", "NSMicrophoneUsageDescription"),
    ("screen", "NSScreenCaptureUsageDescription"),
    ("speech", "NSSpeechRecognitionUsageDescription"),
];

/// One language of the app.
pub struct Localized {
    pub code: String,
    /// The whole file `InfoPlist.strings`.
    pub reasons: String,
}

impl Languages {
    /// Those that somebody has written.
    pub fn for_macos(&self) -> Vec<Localized> {
        let written = self.all().iter().filter(|language| language.has_texts());
        let localized = written.map(|language| {
            let reasons = REASONS.iter().filter_map(|(name, key)| {
                let place = place(name);
                let words = self.ways(language).into_iter().find_map(|way| way.text(&place))?;
                Some(format!("{} = {};\n", quote(key), quote(words)))
            });
            Localized {
                code: language.code.clone(),
                reasons: reasons.collect(),
            }
        });
        localized.collect()
    }
}

fn place(name: &str) -> [String; 2] {
    ["macos".into(), name.into()]
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_variant_has_those_of_its_language_where_it_says_nothing_else() {
        let english = "[macos]\nmicrophone = \"It listens.\"\nscreen = \"It looks at “it”.\"\n";
        let spanish = "[macos]\nmicrophone = \"Te \\\"escucha\\\".\"\n";
        let mexican = "[language]\nbelongs_to = \"es\"\n\n[window]\nquit = \"Salir\"\n";
        let french = "[language]\nname = \"français\"\n";
        let files = [("en", english), ("es", spanish), ("es-419", mexican), ("fr", french)];
        let all = Languages::of(&files).unwrap().for_macos();
        let codes: Vec<_> = all.iter().map(|one| &*one.code).collect();
        assert_eq!(codes, ["en", "es", "es-419"], "nobody has written the other one");
        let of_spanish = "\"NSMicrophoneUsageDescription\" = \"Te \\\"escucha\\\".\";\n\
                          \"NSScreenCaptureUsageDescription\" = \"It looks at “it”.\";\n";
        assert_eq!([&*all[1].reasons, &*all[2].reasons], [of_spanish; 2]);
    }

    /// It asks for nothing that the package has no reason for, in whatever language.
    #[test]
    fn the_package_has_the_same_in_english() {
        let package = include_str!("../../../mac/program/package/Info.plist");
        let texts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../language/texts");
        let all = Languages::read(&texts).unwrap();
        let there: Vec<_> = all
            .english()
            .texts()
            .into_iter()
            .map(|text| text.place.to_vec())
            .collect();
        assert_eq!(there.iter().filter(|place| place[0] == "macos").count(), REASONS.len());
        for (name, key) in REASONS {
            let words = all.english().text(&place(name)).expect(name);
            let line = format!("<key>{key}</key>\n\t<string>{words}</string>");
            assert!(package.contains(&line), "{line}");
        }
    }
}
