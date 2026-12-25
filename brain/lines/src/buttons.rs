//! A control by the name that is written on it, as somebody says it: "save" is "Save…", "SAVE (⌘S)" and, where the app
//! talks another language, "Guardar".
//!
//! Only a whole name counts. "System Settings" is not what they mean by "Settings", and whoever is not sure asks a
//! model.

use std::collections::HashMap;
use std::sync::LazyLock;

pub use dardo_text::Language;
use dardo_text::text::{rstrip, strip};
use dardo_text::unicode::{casefold, nfkc, without_marks};

use crate::keys::combo;
use crate::names::NAMES;

/// What a button does that nobody takes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Nothing,
    /// It says yes to whatever the page asks: OK, Done.
    Agrees,
    /// The same, and an amount beside it is what goes out.
    Confirms,
    /// To other people.
    Sends,
    Deletes,
    Pays,
    /// It costs money in one place and nothing in the next: a film and a channel, a room and a table.
    Orders,
    SignsIn,
    /// A list or a contract.
    Leaves,
    /// The app is gone.
    Quits,
}

/// What they say that it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Button,
    Tab,
    Link,
    /// To tick, or to write in.
    Box,
    Menu,
}

/// What somebody calls a control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// As [`plain`] writes it.
    plain: String,
    /// The one that they say it in.
    language: Language,
    /// `None`: they did not say.
    pub kind: Option<Kind>,
}

impl Name {
    /// `None`: there is no letter in it.
    pub fn new(said: &str, language: Language, kind: Option<Kind>) -> Option<Name> {
        let plain = plain(said);
        (!plain.is_empty()).then_some(Name { plain, language, kind })
    }

    /// Whether just that is written there. `written`: as [`plain`] writes it.
    pub fn is(&self, written: &str) -> bool {
        self.plain == written
    }

    /// Whether what is written there means the same, in whatever language. What they say counts in the language of
    /// their sentence and in English, which people mix into all of them.
    pub fn means(&self, written: &str) -> bool {
        let Some(written) = MEANINGS.get(written) else {
            return false;
        };
        let said = MEANINGS.get(&self.plain).into_iter().flatten();
        let mut said = said.filter(|said| [self.language, Language::English].contains(&said.language));
        said.any(|said| written.iter().any(|written| written.row == said.row))
    }
}

/// A word of the table.
struct Meaning {
    language: Language,
    /// Of `NAMES`.
    row: usize,
}

/// By the word, as [`plain`] writes it.
static MEANINGS: LazyLock<HashMap<String, Vec<Meaning>>> = LazyLock::new(|| {
    let mut meanings: HashMap<String, Vec<Meaning>> = HashMap::new();
    for (row, name) in NAMES.iter().enumerate() {
        for (language, words) in Language::ALL.into_iter().zip(name.words) {
            for word in words.split('|') {
                meanings.entry(plain(word)).or_default().push(Meaning { language, row });
            }
        }
    }
    // Some languages have none for a meaning.
    meanings.remove("");
    meanings
});

/// What a button of this name does, in any of the languages.
pub fn does(name: &str) -> Does {
    let meanings = MEANINGS.get(&plain(name));
    // A word with two meanings does the same in both.
    let meaning = meanings.and_then(|meanings| meanings.first());
    meaning.map_or(Does::Nothing, |meaning| NAMES[meaning.row].does)
}

/// Whether a button of this name puts one thing into a basket, in any of the languages: also "Add to cart, Ethiopia,
/// 250 g".
pub fn fills_a_basket(name: &str) -> bool {
    static WORDS: LazyLock<Vec<String>> = LazyLock::new(|| of_row("Add to Cart"));
    has_any(&WORDS, name)
}

/// The same of what did not work: also "Try again with another card".
pub fn tries_again(name: &str) -> bool {
    static WORDS: LazyLock<Vec<String>> = LazyLock::new(|| of_row("Retry"));
    has_any(&WORDS, name)
}

/// "Buy now", in any of the languages. "Pay" and "Place order" are for all that somebody has chosen, and this can be for
/// the one thing that stands beside it.
pub fn buys(name: &str) -> bool {
    static BUY: LazyLock<usize> = LazyLock::new(|| row_of("Buy"));
    let meanings = MEANINGS.get(&plain(name)).into_iter().flatten();
    meanings.map(|meaning| meaning.row).any(|row| row == *BUY)
}

/// "Copy" or "Cut", in any of the languages.
pub fn copies(name: &str) -> bool {
    static ROWS: LazyLock<[usize; 2]> = LazyLock::new(|| ["Copy", "Cut"].map(row_of));
    let meanings = MEANINGS.get(&plain(name)).into_iter().flatten();
    meanings.map(|meaning| meaning.row).any(|row| ROWS.contains(&row))
}

/// "Copy password", in any of the languages.
pub fn names_a_copy(name: &str) -> bool {
    static WORDS: LazyLock<Vec<String>> = LazyLock::new(|| [of_row("Copy"), of_row("Cut")].concat());
    has_any(&WORDS, name)
}

/// `word`: an English one of the table.
fn row_of(word: &str) -> usize {
    MEANINGS[&plain(word)][0].row
}

/// All that mean the same as that one, as [`plain`] writes them.
fn of_row(word: &str) -> Vec<String> {
    let words = NAMES[row_of(word)].words.into_iter();
    let words = words.flat_map(|words| words.split('|')).map(plain);
    words.filter(|word| !word.is_empty()).collect()
}

/// There can be more in the name.
fn has_any(words: &[String], name: &str) -> bool {
    let name = plain(name);
    words.iter().any(|words| name.contains(words.as_str()))
}

/// What is written on the buttons that do this, in all of the languages.
pub fn words_for(does: Does) -> impl Iterator<Item = &'static str> {
    let rows = NAMES.iter().filter(move |row| row.does == does);
    let words = rows.flat_map(|row| row.words).flat_map(|words| words.split('|'));
    words.filter(|word| !word.is_empty())
}

/// The letters and digits of a name. Capitals, accents, signs and spaces do not count, nor does the key beside it or
/// the article that Arabic writes onto its words.
pub fn plain(name: &str) -> String {
    let name = nfkc(name);
    let name = without_marks(&casefold(without_key(&name)));
    let words = name.split(|c: char| !c.is_alphanumeric());
    words.map(without_article).collect()
}

/// "Save" for "Save (⌘S)", "Save ⌘S" and "Save (Ctrl+S)", and "保存" for "保存(S)".
fn without_key(name: &str) -> &str {
    let name = strip(name);
    let in_brackets = || name.strip_suffix(')')?.rsplit_once('(');
    let bare = match (name.find(['⌘', '⌥', '⌃', '⇧']), in_brackets()) {
        (Some(sign), _) => name[..sign].trim_end_matches('('),
        // A number is no key there: "Photo (2)".
        (None, Some((bare, key))) if combo(key, false).is_some() && key.parse::<u32>().is_err() => bare,
        _ => name,
    };
    match rstrip(bare) {
        "" => name,
        bare => bare,
    }
}

/// "حفظ" for "الحفظ". Shorter words begin so by themselves.
fn without_article(word: &str) -> &str {
    let bare = word.strip_prefix("ال").filter(|bare| bare.chars().count() >= 3);
    bare.unwrap_or(word)
}

#[cfg(any(test, feature = "testing"))]
pub mod testing {
    use std::iter::repeat;

    use super::{Does, NAMES};
    use crate::names::Row;

    /// All of the table, with what a button of that name does.
    pub fn every_word() -> impl Iterator<Item = (&'static str, Does)> {
        let of_row = |row: &'static Row| {
            row.words
                .iter()
                .flat_map(|words| words.split('|'))
                .zip(repeat(row.does))
        };
        NAMES.iter().flat_map(of_row).filter(|(word, _)| !word.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn said(name: &str, language: Language) -> Name {
        Name::new(name, language, None).unwrap()
    }

    #[test]
    fn a_name_is_its_letters() {
        let same: [&[&str]; 6] = [
            &[
                "Save",
                "SAVE",
                "Save…",
                "Save...",
                " save (⌘S)",
                "Save ⇧⌘S",
                "Save (Ctrl+S)",
                "“Save”",
            ],
            &[
                "Don’t Save",
                "Don't Save",
                "dont save",
                "DON’T SAVE…",
                "Don’t  Save (⌘D)",
                "don t save",
            ],
            &[
                "Añadir página",
                "anadir pagina",
                "AÑADIR\u{a0}PÁGINA",
                "an\u{303}adir página…",
                "Añadir página:",
            ],
            &[
                "Schließen",
                "schliessen",
                "SCHLIESSEN",
                "Schließen (Esc)",
                "Schließen ⌘W",
            ],
            &[
                "保存",
                "保存…",
                " 保存 ",
                "保存(S)",
                "保存（S）",
                "保存 (Ctrl+S)",
                "「保存」",
            ],
            &["حفظ", "الحفظ", "حِفظ", "الحفظ (⌘S)", "«حفظ»"],
        ];
        for same in same {
            for other in same {
                assert_eq!(plain(same[0]), plain(other), "{other}");
            }
        }
    }

    #[test]
    fn what_buys_one_thing_and_what_fills_a_basket() {
        for (name, buys_it, fills) in [
            ("Buy Now", true, false),
            ("Jetzt kaufen", true, false),
            ("今すぐ買う", true, false),
            ("Add to Cart", false, true),
            ("Add to Shopping Cart", false, true),
            ("Add to cart, Ethiopia, 250 g", false, true),
            ("Añadir al carrito (2)", false, true),
            ("カートに入れる", false, true),
            ("Pay now", false, false),
            ("Place order", false, false),
            ("Finalizar compra", false, false),
            ("Cart", false, false),
            ("", false, false),
        ] {
            assert_eq!((buys(name), fills_a_basket(name)), (buys_it, fills), "{name}");
        }
    }

    #[test]
    fn what_takes_out_a_selection_is_known_in_every_language() {
        for (name, is_it) in [
            ("Copy", true),
            ("Cortar", true),
            ("コピー", true),
            ("Wytnij", true),
            ("Paste", false),
            ("Copy Link", false),
            ("Duplicate", false),
        ] {
            assert_eq!(copies(name), is_it, "{name}");
        }
        for name in [
            "Copy Password",
            "Passwort kopieren",
            "Copiar contraseña",
            "パスワードをコピー",
        ] {
            assert!(names_a_copy(name) && !copies(name), "{name}");
        }
        assert!(!names_a_copy("Paste") && !names_a_copy("Show Password"));
    }

    #[test]
    fn what_did_not_work_is_tried_again() {
        for name in [
            "Try Again",
            "Retry payment",
            "Reintentar",
            "Volver a intentarlo",
            "Inténtalo otra vez con otra tarjeta",
            "Erneut versuchen",
            "もう一度試す",
            "Spróbuj ponownie",
        ] {
            assert!(tries_again(name), "{name}");
        }
        for name in ["Cancel", "Volver a la tienda", "Pay now", "Again", ""] {
            assert!(!tries_again(name), "{name}");
        }
    }

    #[test]
    fn what_is_more_than_a_name_is_another_one() {
        for (written, other) in [
            ("Save", "Save As"),
            ("Photo", "Photo (2)"),
            ("Settings", "System Settings"),
            ("Turn on", "Turn off"),
            ("Año", "Ano 2"),
            ("⌘S", "⌘W"),
        ] {
            assert_ne!(plain(written), plain(other));
        }
        assert_eq!(plain("+"), "", "a sign is no name");
        assert!(Name::new("…", Language::English, None).is_none());
    }

    #[test]
    fn it_is_the_same_in_every_language() {
        use Language::{English, German, Japanese, Polish, Spanish};
        for (name, language, written) in [
            ("guardar", Spanish, "Save"),
            ("guardar", Spanish, "Speichern"),
            ("save", English, "Guardar"),
            ("save", English, "Enregistrer"),
            ("no guardar", Spanish, "Don’t Save"),
            // English is mixed into every language.
            ("save", Spanish, "Sichern"),
            ("abbrechen", German, "取消"),
            ("保存", Japanese, "Zapisz"),
            ("Zapisz", Polish, "حفظ"),
        ] {
            let name = said(name, language);
            assert!(name.means(&plain(written)), "{name:?} {written}");
            assert!(!name.is(&plain(written)));
        }
        for (name, language, written) in [
            ("guardar", Spanish, "Don’t Save"),
            ("save", English, "Guardar como"),
            ("save", English, "Save the date"),
            // "Weiter" is no word of a sentence in Spanish.
            ("weiter", Spanish, "Next"),
            ("my report", English, "Mi informe"),
        ] {
            let name = said(name, language);
            assert!(!name.means(&plain(written)), "{name:?} {written}");
        }
        assert!(said("mi informe", Spanish).is(&plain("Mi informe…")));
    }

    #[test]
    fn what_it_does_is_known_in_every_language() {
        for (name, does_it) in [
            ("Delete", Does::Deletes),
            ("Löschen…", Does::Deletes),
            ("ゴミ箱を空にする", Does::Deletes),
            ("Vaciar la papelera…", Does::Deletes),
            ("Envoyer", Does::Sends),
            ("إرسال", Does::Sends),
            ("立即购买", Does::Pays),
            ("Confirmar pedido", Does::Pays),
            ("Reservar", Does::Orders),
            ("レンタル", Does::Orders),
            ("Potwierdź", Does::Confirms),
            // In Korean it is the word for OK, too.
            ("확인", Does::Agrees),
            ("Hoàn tất", Does::Agrees),
            ("Alle akzeptieren", Does::Nothing),
            ("Zaloguj się", Does::SignsIn),
            ("Darse de baja", Does::Leaves),
            ("Beenden", Does::Quits),
            ("Guardar", Does::Nothing),
            ("Don’t Save", Does::Nothing),
            // The gate reads the names that the table does not have.
            ("Delete my account", Does::Nothing),
            ("🗑", Does::Nothing),
        ] {
            assert_eq!(does(name), does_it, "{name}");
        }
    }

    /// Who says it in one language must not press what it is in another.
    #[test]
    fn a_word_means_the_same_wherever_it_is_one() {
        for (word, meanings) in &*MEANINGS {
            let rows_of = |language| -> HashSet<usize> {
                let of_it = meanings.iter().filter(|meaning| meaning.language == language);
                of_it.map(|meaning| meaning.row).collect()
            };
            let everywhere: Vec<_> = Language::ALL
                .into_iter()
                .map(rows_of)
                .filter(|rows| !rows.is_empty())
                .collect();
            assert!(
                everywhere.iter().all(|rows| *rows == everywhere[0]),
                "{word} is not one thing"
            );
            let does: Vec<Does> = meanings.iter().map(|meaning| NAMES[meaning.row].does).collect();
            assert!(does.iter().all(|one| *one == does[0]), "{word} does {does:?}");
        }
    }

    /// Beside each of them stands why.
    #[test]
    fn a_language_has_its_word_for_nearly_everything() {
        let mut missing = vec![];
        for row in NAMES {
            for (language, words) in Language::ALL.into_iter().zip(row.words) {
                if words.is_empty() {
                    missing.push((row.words[0], language));
                }
            }
        }
        use Language::{Arabic, Dutch, French, German, Greek, Italian, Japanese, Korean, Polish, Vietnamese};
        let left_out = [
            ("Confirm", Korean),
            ("Got It|I Understand", Arabic),
            ("Undo", French),
            ("Undo", Italian),
            ("Print", Vietnamese),
            ("Follow", Arabic),
            ("Order|Order Again|Reorder", French),
            ("Order|Order Again|Reorder", German),
            ("Order|Order Again|Reorder", Italian),
            ("Order|Order Again|Reorder", Dutch),
            ("Order|Order Again|Reorder", Polish),
            ("Order|Order Again|Reorder", Greek),
            ("Order|Order Again|Reorder", Vietnamese),
            ("Subscribe|Subscribe Now", Arabic),
            ("Subscribe|Subscribe Now", Vietnamese),
            ("Renew|Renew Now", Greek),
            ("Renew|Renew Now", Japanese),
            ("Install", Vietnamese),
            ("Record", French),
            ("Record", Greek),
        ];
        assert_eq!(missing, left_out);
    }
}
