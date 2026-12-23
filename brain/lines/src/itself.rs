//! What `open` calls a window of Freefall itself: "Freefall settings", "el historial de Freefall".

use freefall_text::text::{lower, strip};
use freefall_text::unicode::without_marks;

use crate::kind::named;
use crate::settings::SETTINGS;

/// What people call it, in small letters.
pub const NAME: &str = "freefall";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Settings,
    History,
    MyWords,
    /// Under its icon in the menu bar.
    Menu,
}

/// The word for each in English and in Spanish, in small letters without accents.
const PARTS: [(&[&str], Part); 4] = [
    (&SETTINGS, Part::Settings),
    (&["history", "historial"], Part::History),
    // "My" says whose they are.
    (&["words", "palabras"], Part::MyWords),
    (&["menu"], Part::Menu),
];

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
                &["Freefall menu", "the Freefall menu", "el menú de Freefall"],
                Part::Menu,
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
            "menu",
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
