//! Dardo as one more app: how its elements say whose they are, and what `open` calls a window of it: "Dardo
//! settings", "el historial de Dardo", "Dardoの設定".

use dardo_language::{Texts, Written};
use dardo_text::text::{len, strip};
use dardo_text::unicode::lower_without_marks;

use crate::called::{fit, plain};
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
    /// What its newest versions can do.
    News,
    /// What the user has to do, as they told it.
    ToDo,
}

impl Part {
    /// It is no window: it lies over all of them, and no picture has it.
    pub fn is_no_window(self) -> bool {
        matches!(self, Part::News | Part::ToDo)
    }
}

/// The word for each in English and in Spanish, in small letters without accents.
const PARTS: [(&[&str], Part); 7] = [
    (&SETTINGS, Part::Settings),
    (&["history", "historial"], Part::History),
    // "My" says whose they are.
    (&["words", "palabras"], Part::MyWords),
    (&["shortcuts", "atajos"], Part::Shortcuts),
    (&["menu"], Part::Menu),
    (&["news", "novedades"], Part::News),
    (&["list", "lista"], Part::ToDo),
];

/// The words of its windows. In what is none, nothing can be changed.
pub fn windows() -> impl Iterator<Item = &'static str> {
    let windows = PARTS.iter().filter(|(_, part)| !part.is_no_window());
    windows.flat_map(|(words, _)| words.iter().copied())
}

/// Dardo alone is its settings. `None`: it is the name of something else.
pub fn part_of(name: &str) -> Option<Part> {
    // "Dardo's settings".
    let is_dardo = |name: &str| name.strip_suffix(" s").unwrap_or(name) == NAME;
    let is_called = |words: &[&str]| named(name, words).is_some_and(|name| is_dardo(&name));
    let part = PARTS.iter().find(|(words, _)| is_called(words)).map(|(_, part)| *part);
    part.or_else(|| is_dardo(&lower_without_marks(strip(name))).then_some(Part::Settings))
        .or_else(|| by_its_title(name))
}

/// In the other languages a window is called as its title is: "die Einstellungen von Dardo", "Dardoの設定".
fn by_its_title(name: &str) -> Option<Part> {
    /// "Of", where nothing is between it and the words beside it.
    const OF: [char; 3] = ['の', '的', '의'];
    /// The letters of "τις" and "του" together. Whoever says more means something else.
    const BESIDE: usize = 6;
    let name = lower_without_marks(name);
    let (before, after) = name.split_once(NAME)?;
    let is_part_of_a_word = |letter: Option<char>| letter.is_some_and(|letter| letter.is_ascii_alphanumeric());
    if is_part_of_a_word(before.chars().next_back()) || is_part_of_a_word(after.chars().next()) {
        return None;
    }
    let (said, beside) = match (plain(before).is_empty(), plain(after).is_empty()) {
        (false, true) => (before, BESIDE),
        (true, false) => (
            after.trim_start_matches(|sign: char| OF.contains(&sign) || !sign.is_alphanumeric()),
            0,
        ),
        _ => return None,
    };
    let is_it = |title: &str| {
        // In Arabic a name has no article when it says whose it is.
        let bare = lower_without_marks(title);
        let bare = bare.strip_prefix("ال").unwrap_or(&bare);
        let fits = |title: &str| fit(title, said).is_some() && len(&plain(said)) <= len(&plain(title)) + beside;
        fits(title) || fits(bare)
    };
    Written::all().find_map(|language| {
        let titles = titles(language.texts());
        titles.into_iter().find(|(title, _)| is_it(title)).map(|(_, part)| part)
    })
}

fn titles(texts: &Texts) -> [(&'static str, Part); 6] {
    let window = &texts.window;
    [
        (window.settings, Part::Settings),
        (window.history, Part::History),
        (window.my_words, Part::MyWords),
        (window.shortcuts, Part::Shortcuts),
        (window.news, Part::News),
        (texts.list.title, Part::ToDo),
    ]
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
            (
                &[
                    "Dardo list",
                    "my list in Dardo",
                    "la lista de Dardo",
                    "mi lista de Dardo",
                ],
                Part::ToDo,
            ),
        ] {
            for name in names {
                assert_eq!(part_of(name), Some(part), "{name}");
            }
        }
    }

    /// As the pages of the windows and of the README tell people to say it.
    #[test]
    fn in_every_language_a_window_is_called_as_its_title_is() {
        for (names, part) in [
            (
                &[
                    "les réglages de Dardo",
                    "die Einstellungen von Dardo",
                    "Dardo-Einstellungen",
                    "le impostazioni di Dardo",
                    "as definições do Dardo",
                    "os ajustes do Dardo",
                    "de instellingen van Dardo",
                    "ustawienia Dardo",
                    "τις ρυθμίσεις του Dardo",
                    "إعدادات Dardo",
                    "Dardoの設定",
                    "Dardo의 설정",
                    "Dardo 설정",
                    "Dardo 的设置",
                    "Dardo设置",
                    "cài đặt của Dardo",
                ][..],
                Part::Settings,
            ),
            (
                &[
                    "l’historique de Dardo",
                    "den Verlauf von Dardo",
                    "la cronologia di Dardo",
                    "o histórico do Dardo",
                    "de geschiedenis van Dardo",
                    "historię Dardo",
                    "το ιστορικό του Dardo",
                    "سجل Dardo",
                    "Dardoの履歴",
                    "Dardo의 기록",
                    "Dardo 的历史记录",
                    "Dardo 的歷史記錄",
                    "lịch sử của Dardo",
                ],
                Part::History,
            ),
            (&["les raccourcis de Dardo", "die Kürzel von Dardo"], Part::Shortcuts),
            (&["le mie parole di Dardo", "Dardo 的我的词汇"], Part::MyWords),
            (&["les nouveautés de Dardo", "Dardoの新機能"], Part::News),
            (&["ma liste dans Dardo", "Dardoの自分のリスト"], Part::ToDo),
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
            // It may be on the page that they look at.
            "my list",
            "Dardo Pro",
            "Dardo Pro settings",
            "Réglages Dardo Pro",
            "Dardo Pro Einstellungen",
            "die alten Einstellungen von Dardo",
            "Dardos Einstellungen",
            "Einstellungen",
            "設定",
            "the Dardo folder",
            "Ana's settings",
            "https://dardo.example/settings",
        ] {
            assert_eq!(part_of(name), None, "{name}");
        }
    }
}
