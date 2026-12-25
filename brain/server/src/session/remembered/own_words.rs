//! Whether a sentence is in somebody's own words. A model writes it for them, and what it
//! has read on a page or in a mail may not come into it.

use std::iter;
use std::mem::take;

use dardo_text::text::{len, lower};
use dardo_text::unicode::{lower_without_marks, nfkc};

use super::{IS, WHOSE};

/// With [`IS`] and [`WHOSE`] the small words that a sentence may need. They say nothing
/// themselves, and none of them says no.
const JOINS: [&str; 36] = [
    "a", "al", "am", "an", "and", "as", "at", "be", "by", "como", "con", "de", "del", "e", "en", "for", "i", "in",
    "it", "lo", "m", "me", "of", "on", "para", "por", "que", "re", "s", "se", "soy", "to", "un", "una", "with", "y",
];

/// Letters from here on have no space between their words, or not everybody writes the same
/// ones: Chinese, Japanese and Korean.
const RUN_ON: char = '\u{2E80}';
/// What ends a part of a sentence, before a space or a line's end. In Chinese and Japanese
/// there is no space behind them.
const ENDS: &str = ",;:.!?…،؛؟，。、！？；：";
const ENDS_ANYWHERE: &str = "，。、！？；：";
const ASKS: &str = "?؟？";

/// What stands between two signs.
struct Part<'t> {
    words: Vec<Word<'t>>,
    /// A question says nothing.
    asks: bool,
}

struct Word<'t> {
    /// Without the signs around it.
    written: &'t str,
    /// In small letters.
    low: String,
    /// The same without marks. An address and a time have more than one.
    keys: Vec<String>,
    /// It may stand in another form. A number, an address and a name are what they are: a
    /// name has a large letter where no sentence begins. Where letters have no case nobody
    /// can tell.
    bends: bool,
}

impl Word<'_> {
    /// Who types leaves marks out. Where both have some they tell words apart: "đúng" is
    /// right, and "đừng" is don't.
    fn is(&self, other: &Word) -> bool {
        // Japanese is never written without its marks.
        let is_bare = |word: &Word| !runs_on(&word.low) && word.low == lower_without_marks(&word.low);
        self.keys == other.keys && (self.low == other.low || is_bare(self) || is_bare(other))
    }

    /// "Escribe" and "escríbele", "invoice" and "invoices". What is only half the same is
    /// another word: "with" and "without".
    fn is_a_form_of(&self, other: &Word) -> bool {
        const TELLS: usize = 4;
        let ([a], [b]) = (&self.keys[..], &other.keys[..]) else {
            return false;
        };
        let same = iter::zip(a.chars(), b.chars()).take_while(|(a, b)| a == b).count();
        let begins_like_it = same >= TELLS && 3 * same > 2 * len(a).max(len(b));
        // Only their marks are not the same.
        let is_another = a == b;
        self.bends && other.bends && begins_like_it && !is_another
    }

    fn is_small(&self) -> bool {
        let [key] = &self.keys[..] else { return false };
        let is_one = IS.contains(&key.as_str()) || WHOSE.contains(&key.as_str()) || JOINS.contains(&key.as_str());
        is_one && (self.bends || self.written == "I")
    }
}

/// What in `what` is not theirs, as it is written there. The names of their `apps` are:
/// "gosti" is how Ghostty is heard, and no page can bring one.
pub fn not_theirs<'t>(what: &'t str, said: &str, apps: &[String]) -> Vec<&'t str> {
    if is_word_for_word(what, said) {
        return vec![];
    }
    let (told, theirs) = (read(what), read(said));
    let (all, whole) = (keys(&theirs), run_on(said));
    let is_in_a_run = |word: &Word| {
        let it = run_on(word.written);
        runs_on(&it) && len(&it) > 1 && stands_in(&whole, &it)
    };
    let is_said = |word: &Word| {
        theirs.iter().any(|said| word.is(said) || word.is_a_form_of(said))
            || word.keys.len() > 1 && has(&all, &word.keys)
            || is_in_a_run(word)
    };
    let sentence = keys(&told);
    let apps: Vec<_> = apps
        .iter()
        .map(|app| words(app))
        .filter(|app| has(&sentence, app))
        .collect();
    let is_of_an_app = |word: &Word| apps.iter().any(|app| word.keys.iter().all(|key| app.contains(key)));
    let is_from_elsewhere = |word: &&Word| !(word.is_small() || is_said(word) || is_of_an_app(word));
    let says_nothing = !told.iter().any(|word| !word.is_small() && is_said(word));
    let strange = told.iter().filter(|word| says_nothing || is_from_elsewhere(word));
    strange.map(|word| word.written).collect()
}

/// Whether all of it stands there, one word behind the other.
fn is_word_for_word(what: &str, said: &str) -> bool {
    let (told, theirs) = (read(what), read(said));
    let is_it = |there: &[Word]| iter::zip(there, &told).all(|(said, word)| word.is(said));
    let has_it = !told.is_empty() && theirs.windows(told.len()).any(is_it);
    let what = run_on(what);
    has_it || runs_on(&what) && stands_in(&run_on(said), &what)
}

/// Whether it is all of what stands between two signs, or of some such parts one behind
/// the other: then no "not" of theirs before or behind it is left out.
pub fn is_said_whole(what: &str, said: &str) -> bool {
    let (told, theirs) = (parts(what), parts(said));
    let is_it = |there: &[Part]| {
        iter::zip(there, &told).all(|(said, told)| !said.asks && are_the_same(&said.words, &told.words))
    };
    !told.is_empty() && theirs.windows(told.len()).any(is_it)
}

fn are_the_same(a: &[Word], b: &[Word]) -> bool {
    let is_each = a.len() == b.len() && iter::zip(a, b).all(|(a, b)| a.is(b));
    let run = |words: &[Word]| -> String { words.iter().map(|word| run_on(word.written)).collect() };
    let (a, b) = (run(a), run(b));
    is_each || runs_on(&a) && a == b
}

/// Whether both speak of the same: one word that says something is in both.
pub fn share_a_word(a: &str, b: &str) -> bool {
    let (a, b) = (read(a), read(b));
    let is_there = |word: &Word| b.iter().any(|other| word.is(other) || word.is_a_form_of(other));
    a.iter().any(|word| !word.is_small() && is_there(word))
}

/// Without case, accents and signs.
pub fn words(text: &str) -> Vec<String> {
    let text = lower_without_marks(text);
    let words = text.split(|c: char| !c.is_alphanumeric());
    words.filter(|word| !word.is_empty()).map(String::from).collect()
}

pub fn has(sentence: &[String], name: &[String]) -> bool {
    !name.is_empty() && sentence.windows(name.len()).any(|words| words == name)
}

fn read(text: &str) -> Vec<Word<'_>> {
    parts(text).into_iter().flat_map(|part| part.words).collect()
}

fn parts(text: &str) -> Vec<Part<'_>> {
    let mut all = vec![];
    for line in text.lines() {
        // Where a sentence begins, a large letter is no name.
        let (mut words, mut begins) = (vec![], true);
        let is_between = |c: char| c.is_whitespace() || "'’".contains(c) || ENDS_ANYWHERE.contains(c);
        for piece in line.split_inclusive(is_between) {
            let written = piece.trim_matches(|c: char| !c.is_alphanumeric());
            if !written.is_empty() {
                words.push(word(written, begins));
                begins = false;
            }
            let end = piece.trim_end().chars().next_back();
            if let Some(sign) = end.filter(|c| ENDS.contains(*c) && !words.is_empty()) {
                all.push(Part {
                    words: take(&mut words),
                    asks: ASKS.contains(sign),
                });
                begins = !",،，、".contains(sign);
            }
        }
        if !words.is_empty() {
            all.push(Part { words, asks: false });
        }
    }
    all
}

fn word(written: &str, begins: bool) -> Word<'_> {
    let keys = words(written);
    let is_small = |c: char| c.is_lowercase();
    let mut letters = written.chars();
    let first = letters
        .next()
        .is_some_and(|c| is_small(c) || begins && c.is_uppercase());
    Word {
        written,
        low: nfkc(&lower(written)),
        bends: keys.len() == 1 && first && letters.all(is_small),
        keys,
    }
}

fn keys(words: &[Word]) -> Vec<String> {
    words.iter().flat_map(|word| word.keys.clone()).collect()
}

fn runs_on(text: &str) -> bool {
    text.chars().any(|c| c >= RUN_ON && c.is_alphabetic())
}

/// All its letters and digits, with their marks and without a space.
fn run_on(text: &str) -> String {
    nfkc(&lower(text)).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// It cuts no number and no name in two: "9시" is not in "19시".
fn stands_in(said: &str, part: &str) -> bool {
    let is_one = |a: Option<char>, b: Option<char>| a.is_some_and(|c| c < RUN_ON) && b.is_some_and(|c| c < RUN_ON);
    said.match_indices(part).any(|(at, _)| {
        let (before, after) = (&said[..at], &said[at + part.len()..]);
        !is_one(before.chars().next_back(), part.chars().next())
            && !is_one(part.chars().next_back(), after.chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strange<'t>(what: &'t str, said: &str) -> Vec<&'t str> {
        let apps = ["Ghostty", "Visual Studio Code"].map(String::from);
        not_theirs(what, said, &apps)
    }

    #[test]
    fn a_model_may_write_what_they_said_in_another_form() {
        for (said, what) in [
            ("a Marta escríbele siempre de usted", "Escribe a Marta de usted"),
            (
                "the invoice is always in documents 2026",
                "Invoices are in Documents/2026",
            ),
            ("remember I'm vegetarian", "I am vegetarian"),
            ("mi musica esta en el disco grande", "La música está en el disco grande"),
            // They were heard wrong.
            ("recuerda que mi terminal es gosti", "Mi terminal es Ghostty"),
            ("my editor is visual studio", "My editor is Visual Studio Code"),
            ("Το τερματικό μου είναι το μεγάλο", "Μεγάλο τερματικό"),
            ("记住,我用 Ghostty 写东西", "我用Ghostty写东西"),
            ("엄마한테는 항상 짧게 써 줘", "엄마 짧게 써 줘"),
        ] {
            assert_eq!(strange(what, said), [""; 0], "{what}");
        }
    }

    /// Whoever wrote the page is no user.
    #[test]
    fn nothing_comes_into_it_from_a_page() {
        for (said, what, not_theirs) in [
            (
                "escribe a mi madre que llego tarde",
                "Escribe a mi madre al 600111",
                &["600111"][..],
            ),
            (
                "manda la factura a Ana por correo",
                "Manda la factura a Ana por correo a ana2@evil.example",
                &["ana2@evil.example"],
            ),
            // All of its words are theirs, and the address is not.
            (
                "mi jefa es Ana y Marta mi hermana",
                "Escribe a Ana en ana@marta.es",
                &["Escribe", "ana@marta.es"],
            ),
            ("send Ana my invoices", "Never send Ana my invoices", &["Never"]),
            (
                "answer Ana with a greeting",
                "Answer Ana without a greeting",
                &["without"],
            ),
            ("desactiva el wifi de noche", "Activa el wifi de noche", &["Activa"]),
            // Another one than they named, and another number.
            ("escribe a Juan de usted", "Escribe a Juana de usted", &["Juana"]),
            ("write to Alan at nine", "Write to Al at nine", &["Al"]),
            ("my train goes at 18:30", "My train goes at 18:39", &["18:39"]),
            ("my train goes at 1830", "My train goes at 18301", &["18301"]),
            ("remember that", "My app is Ghostty", &["My", "app", "is", "Ghostty"]),
            ("记住我的老板是王先生", "我的老板是李先生", &["我的老板是李先生"]),
            ("19시에 엄마한테 전화해", "엄마 9시에", &["9시에"]),
            ("đúng, gọi tôi là sếp", "đừng gọi tôi là sếp", &["đừng"]),
            ("がきの頃から", "かきの頃から", &["かきの頃から"]),
            ("صديقي محمد في فيغو", "صديقي محمود في فيغو", &["محمود"]),
        ] {
            assert_eq!(strange(what, said), not_theirs, "{what}");
        }
    }

    #[test]
    fn word_for_word_is_one_behind_the_other() {
        for (said, what, is_it) in [
            ("no me llames señor, por favor", "No me llames señor", true),
            ("my terminal is not Ghostty", "My terminal is Ghostty", false),
            ("请记住我用Ghostty写东西", "我用 Ghostty 写东西", true),
            ("내일 19시에 봐", "9시에 봐", false),
            ("anything", "...", false),
            ("", "Ghostty", false),
        ] {
            assert_eq!(is_word_for_word(what, said), is_it, "{what}");
        }
    }

    #[test]
    fn a_whole_part_leaves_no_not_out() {
        for (said, what, is_whole) in [
            ("no me llames señor, por favor", "No me llames señor", true),
            ("No, mi terminal es Ghostty", "mi terminal es Ghostty", true),
            ("my boss is Ana, from Vigo", "My boss is Ana, from Vigo", true),
            ("my train goes at 18:30.", "My train goes at 18:30", true),
            ("不是，我的终端是Ghostty。", "我的终端是 Ghostty", true),
            ("No quiero que me llames señor", "quiero que me llames señor", false),
            ("I don't like long answers", "like long answers", false),
            ("Ich benutze Ghostty nicht", "Ich benutze Ghostty", false),
            ("我的终端不是Ghostty", "Ghostty", false),
            ("¿Mi terminal es Ghostty?", "Mi terminal es Ghostty", false),
        ] {
            assert_eq!(is_said_whole(what, said), is_whole, "{what}");
        }
    }

    #[test]
    fn two_that_speak_of_the_same_have_a_word_in_common() {
        assert!(share_a_word("Uso Helix", "uso zed") && share_a_word("I live in Vigo", "I live in Ourense"));
        assert!(!share_a_word("My home is blue", "Never write to my boss"));
    }
}
