//! Dardo as one more app: how its elements say whose they are, and what `open` calls a window of it: "Dardo
//! settings", "el historial de Dardo".

use dardo_text::text::strip;
use dardo_text::unicode::lower_without_marks;

use crate::kind::named;
use crate::settings::SETTINGS;

/// What people call it, in small letters.
pub const NAME: &str = "dardo";

/// How the Mac calls the app. Its elements say so also where it runs without its bundle.
pub const BUNDLE: &str = "io.github.manurueda.dardo";

/// The identifier of a control of ours that only shows something, as a page in the list of the settings does. Its
/// name is in the language of the user.
pub const ONLY_SHOWS: &str = "only-shows";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Settings,
    History,
    MyWords,
    /// Those that the user says.
    Shortcuts,
    /// Under its icon in the menu bar.
    Menu,
    /// What its newest versions can do. That is no window: it lies over all of
    /// them.
    News,
}

/// The word for each in English and in Spanish, in small letters without accents.
const PARTS: [(&[&str], Part); 6] = [
    (&SETTINGS, Part::Settings),
    (&["history", "historial"], Part::History),
    // "My" says whose they are.
    (&["words", "palabras"], Part::MyWords),
    (&["shortcuts", "atajos"], Part::Shortcuts),
    (&["menu"], Part::Menu),
    (&["news", "novedades"], Part::News),
];

/// All of those words.
pub fn parts() -> impl Iterator<Item = &'static str> {
    PARTS.iter().flat_map(|(words, _)| words.iter().copied())
}

/// Dardo alone is its settings. `None`: it is the name of something else.
pub fn part_of(name: &str) -> Option<Part> {
    // "Dardo's settings".
    let is_dardo = |name: &str| name.strip_suffix(" s").unwrap_or(name) == NAME;
    let is_called = |words: &[&str]| named(name, words).is_some_and(|name| is_dardo(&name));
    let part = PARTS.iter().find(|(words, _)| is_called(words)).map(|(_, part)| *part);
    part.or_else(|| is_dardo(&lower_without_marks(strip(name))).then_some(Part::Settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_of_dardo_has_a_name() {
        for (names, part) in [
            (
                &[
                    "Dardo",
                    " dardo ",
                    "Dardo settings",
                    "Dardo's settings",
                    "Dardo’s Settings",
                    "the settings of Dardo",
                    "Dardo preferences",
                    "Ajustes de Dardo",
                    "los ajustes de Dardo",
                    "la configuración de Dardo",
                ][..],
                Part::Settings,
            ),
            (
                &[
                    "Dardo history",
                    "Dardo's History",
                    "Historial de Dardo",
                    "el historial de Dardo",
                ],
                Part::History,
            ),
            (
                &[
                    "My words in Dardo",
                    "Dardo my words",
                    "Dardo's words",
                    "mis palabras de Dardo",
                ],
                Part::MyWords,
            ),
            (
                &["Dardo shortcuts", "my shortcuts in Dardo", "los atajos de Dardo"],
                Part::Shortcuts,
            ),
            (&["Dardo menu", "the Dardo menu", "el menú de Dardo"], Part::Menu),
            (&["Dardo news", "Dardo's news", "las novedades de Dardo"], Part::News),
        ] {
            for name in names {
                assert_eq!(part_of(name), Some(part), "{name}");
            }
        }
    }

    #[test]
    fn everything_else_has_its_own() {
        for name in [
            "",
            "Settings",
            "System Settings",
            "Bluetooth settings",
            "history",
            "my words",
            // An app of the Mac.
            "Shortcuts",
            "menu",
            "news",
            "Dardo Pro",
            "Dardo Pro settings",
            "the Dardo folder",
            "Ana's settings",
            "https://dardo.example/settings",
        ] {
            assert_eq!(part_of(name), None, "{name}");
        }
    }
}
