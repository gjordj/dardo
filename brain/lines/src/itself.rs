//! Freefall as one more app: how its elements say whose they are, and what `open` calls a window of it: "Freefall
//! settings", "el historial de Freefall".

use freefall_text::text::{lower, strip};
use freefall_text::unicode::without_marks;

use crate::kind::named;
use crate::settings::SETTINGS;

/// What people call it, in small letters.
pub const NAME: &str = "freefall";

/// How the Mac calls the app. Its elements say so also where it runs without its bundle.
pub const BUNDLE: &str = "io.github.manurueda.freefall";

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

/// Freefall alone is its settings. `None`: it is the name of something else.
pub fn part_of(name: &str) -> Option<Part> {
    // "Freefall's settings".
    let is_freefall = |name: &str| name.strip_suffix(" s").unwrap_or(name) == NAME;
    let is_called = |words: &[&str]| named(name, words).is_some_and(|name| is_freefall(&name));
    let part = PARTS.iter().find(|(words, _)| is_called(words)).map(|(_, part)| *part);
    part.or_else(|| is_freefall(&without_marks(&lower(strip(name)))).then_some(Part::Settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_of_freefall_has_a_name() {
        for (names, part) in [
            (
                &[
                    "Freefall",
                    " freefall ",
                    "Freefall settings",
                    "Freefall's settings",
                    "Freefall’s Settings",
                    "the settings of Freefall",
                    "Freefall preferences",
                    "Ajustes de Freefall",
                    "los ajustes de Freefall",
                    "la configuración de Freefall",
                ][..],
                Part::Settings,
            ),
            (
                &[
                    "Freefall history",
                    "Freefall's History",
                    "Historial de Freefall",
                    "el historial de Freefall",
                ],
                Part::History,
            ),
            (
                &[
                    "My words in Freefall",
                    "Freefall my words",
                    "Freefall's words",
                    "mis palabras de Freefall",
                ],
                Part::MyWords,
            ),
            (
                &[
                    "Freefall shortcuts",
                    "my shortcuts in Freefall",
                    "los atajos de Freefall",
                ],
                Part::Shortcuts,
            ),
            (
                &["Freefall menu", "the Freefall menu", "el menú de Freefall"],
                Part::Menu,
            ),
            (
                &["Freefall news", "Freefall's news", "las novedades de Freefall"],
                Part::News,
            ),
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
            "Freefall Pro",
            "Freefall Pro settings",
            "the Freefall folder",
            "Ana's settings",
            "https://freefall.example/settings",
        ] {
            assert_eq!(part_of(name), None, "{name}");
        }
    }
}
