//! What a language lacks, as a file that somebody fills in, and what they wrote back in its
//! place.

use crate::check::wrong;
use crate::file::{File, Item, Mistake, Said, Written};
use crate::form::Form;
use crate::language::{HEAD, Language, Languages, Text, is_a_text};
use crate::line::{Value, shown};

/// Over all that is to be filled in.
const HOW: [&str; 7] = [
    "What Dardo says in this language, and has not yet. Write each text between its marks.",
    "",
    "\"en:\" is the English text. What stands over that says where it is, and for whom.",
    "What is in braces is filled in by Dardo: it stays as it is, wherever the language needs it.",
    "A \" in a text is written \\\". A text is on one line, however long it is.",
    "What you leave empty is shown in English.",
    "",
];

/// Which of the texts that a language lacks somebody writes now.
#[derive(Debug, Clone, Default)]
pub struct Asked<'a> {
    /// A variant is given every text, as its language has it, for whoever looks for what
    /// differs.
    pub every: bool,
    /// None of these tables: `learn`, `news`.
    pub without: Vec<&'a str>,
    /// Of what is new only so many versions, the newest ones.
    pub news: Option<usize>,
}

/// The table with what is new. It has one for each version, the newest first.
const NEWS: &str = "news";

/// The texts of a language, form by form.
struct One<'a> {
    text: &'a Text<'a>,
    form: Form,
    /// Those that the form is for, where a number says it.
    numbers: &'a [u64],
}

impl One<'_> {
    fn is_good(&self, words: &str, room: Option<usize>) -> bool {
        wrong(words, self.text, self.form, self.numbers, room).is_none()
    }
}

/// The numbers that a form is for. `None`: no number is in the text.
fn which(numbers: &[u64]) -> Option<String> {
    let (first, last) = (numbers.first()?, numbers.last()?);
    let some: Vec<_> = numbers.iter().take(6).map(u64::to_string).collect();
    Some(match numbers.len() {
        1 => format!("For {first} alone."),
        2..=6 => format!("For {}.", some.join(", ")),
        all if all as u64 == last - first + 1 => format!("For every number from {first} on."),
        _ => format!("For {} and so on.", some.join(", ")),
    })
}

/// English from its start to its end: `one` writes what there is to write of each text.
/// `notes`: whose stand above a table.
fn walk(
    all: &Languages,
    language: &Language,
    notes: &Language,
    written: &mut Written,
    mut one: impl FnMut(One, &mut Written),
) {
    let mut texts = all.english().texts().into_iter().peekable();
    for item in &all.english().file.items {
        match item {
            Item::Empty => written.apart(),
            Item::Table { place, .. } if is_a_text(place) => written.table(place, notes.above(place)),
            Item::Table { .. } => (),
            Item::Says(said) => {
                let (place, _) = Form::split(&said.place);
                let Some(text) = texts.next_if(|text| text.place == place) else {
                    continue;
                };
                for (form, numbers) in text.needed(&language.rules) {
                    let one_of_them = One {
                        text: &text,
                        form,
                        numbers: &numbers,
                    };
                    one(one_of_them, written);
                }
            }
        }
    }
}

impl Languages {
    /// A file with all that this language lacks, or has to look at again since the English
    /// text is another one. `None`: nothing.
    pub fn lacks(&self, language: &Language, asked: &Asked) -> Option<(usize, String)> {
        let base = language.belongs_to().and_then(|base| self.find(base));
        let mut news = vec![];
        let mut is_asked = |place: &[String]| {
            let is_new = match (place, asked.news) {
                ([table, version, _, ..], Some(count)) if table == NEWS => {
                    if !news.contains(version) {
                        news.push(version.clone());
                    }
                    news.iter().take(count).any(|newest| newest == version)
                }
                _ => true,
            };
            is_new && !asked.without.contains(&&*place[0])
        };
        let mut written = Written::default();
        for line in HOW.into_iter().map(str::to_owned).chain(language.file.about.clone()) {
            written.note(&line);
        }
        written.apart();
        let mut count = 0;
        walk(self, language, self.english(), &mut written, |one, written| {
            if !is_asked(one.text.place) {
                return;
            }
            let place = one.form.of(one.text.place);
            let (english, room) = (one.text.english(one.form), self.english().room(one.text.place));
            let said = language.said(&place);
            let words = language.text(&place);
            let is_of_now = said
                .and_then(|said| said.made_from.as_deref())
                .is_none_or(|from| from == english);
            if words.is_some_and(|words| is_of_now && one.is_good(words, room)) {
                return;
            }
            // A variant reads it from its language.
            if words.is_none() && base.is_some() && !asked.every {
                return;
            }
            let there = base.filter(|_| words.is_none()).and_then(|base| base.text(&place));
            // Who has another word after some number writes that one too.
            if words.or(there).is_none() && one.text.is_alike() && one.form != Form::Other {
                return;
            }
            count += 1;
            one.text.notes.iter().for_each(|note| written.note(note));
            if let Some(words) = words {
                written.note(&format!("Until now: {words}"));
            }
            if !one.text.is_alike() {
                which(one.numbers).iter().for_each(|which| written.note(which));
            }
            if let Some(room) = room {
                written.note(&format!("There is room for {room} letters."));
            }
            written.english(english);
            written.says(&place, &Value::Text(there.unwrap_or_default().to_owned()));
        });
        (count > 0).then(|| (count, written.into_text()))
    }

    /// The file of this language once more, with what somebody has `filled` in. What is wrong
    /// of that is left out. So is what English has no longer.
    pub fn put(&self, language: &Language, filled: &str) -> (String, Vec<Mistake>) {
        let (new, mut mistakes) = File::read(&language.code, filled);
        let base = language.belongs_to().and_then(|base| self.find(base));
        let mut written = Written::default();
        language.file.about.iter().for_each(|note| written.note(note));
        written.apart();
        head(language, &mut written);
        let mut known = vec![];
        walk(self, language, language, &mut written, |one, written| {
            let place = one.form.of(one.text.place);
            let (english, room) = (one.text.english(one.form), self.english().room(one.text.place));
            let words = |said: &Said| match &said.value {
                Value::Text(words) if !words.trim().is_empty() => Some(words.clone()),
                _ => None,
            };
            let new = new
                .said()
                .find(|said| said.place == place)
                .and_then(|said| Some((said, words(said)?)));
            known.push(place.clone());
            let new = new.filter(|(said, words)| {
                let what = wrong(words, one.text, one.form, one.numbers, room);
                mistakes.extend(what.as_ref().map(|what| mistake(language, said, what)));
                what.is_none()
            });
            let old = || language.said(&place).and_then(|said| Some((said, words(said)?)));
            let Some((said, words)) = new.or_else(old) else { return };
            if base.and_then(|base| base.text(&place)) == Some(&*words) {
                return;
            }
            let notes = language.said(&place).map_or(&[][..], |said| &said.notes[..]);
            notes.iter().for_each(|note| written.note(note));
            written.english(said.made_from.as_deref().unwrap_or(english));
            written.says(&place, &Value::Text(words));
        });
        let unknown = new.said().filter(|said| !known.contains(&said.place));
        let unknown = unknown.map(|said| mistake(language, said, "the English texts have none of this name"));
        mistakes.extend(unknown);
        (written.into_text(), mistakes)
    }
}

/// What it says of itself stays as it is.
fn head(language: &Language, written: &mut Written) {
    for item in &language.file.items {
        match item {
            Item::Table { place, notes } if place[0] == HEAD => written.table(place, notes),
            Item::Says(said) if said.place[0] == HEAD => {
                said.notes.iter().for_each(|note| written.note(note));
                written.says(&said.place, &said.value);
            }
            _ => (),
        }
    }
    written.apart();
}

/// In the file that was filled in.
fn mistake(language: &Language, said: &Said, what: &str) -> Mistake {
    Mistake {
        code: language.code.clone(),
        line: said.line,
        what: format!("{}: {what}", shown(&said.place)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "\
[language.forms]
one = \"n = 1\"

[room]
\"window.quit\" = 8

# The window.
[window]
# On a button.
quit = \"Quit\"

steps.one = \"{count} step\"
steps.other = \"{count} steps\"

[menu]
copy = \"Copy\"
";
    const POLISH: &str = "\
# As to a friend.

[language]
name = \"Polski\"

[language.forms]
one = \"n = 1\"
few = \"n % 10 = 2..4 and n % 100 != 12..14\"

[window]
# en: Leave
quit = \"Wyjdź\"
# Short.
# en: {count} step
steps.one = \"{count} krok\"
gone = \"Nie ma\"

[menu]
# en: Copy
copy = \"Kopiuj\"
";

    fn all(others: &[(&str, &str)]) -> Languages {
        let files: Vec<_> = others.iter().copied().chain([("en", ENGLISH)]).collect();
        Languages::of(&files).unwrap()
    }

    #[test]
    fn a_language_is_asked_for_what_it_lacks_and_for_what_is_another_text_now() {
        let all = all(&[("pl", POLISH)]);
        let (count, file) = all.lacks(all.find("pl").unwrap(), &Asked::default()).unwrap();
        assert_eq!(count, 3);
        let (_, texts) = file.split_once("# As to a friend.\n").unwrap();
        assert_eq!(
            texts,
            "\n\
# The window.
[window]
# On a button.
# Until now: Wyjdź
# There is room for 8 letters.
# en: Quit
quit = \"\"

# For 2, 3, 4, 22, 23, 24 and so on.
# en: {count} steps
steps.few = \"\"
# For 0, 5, 6, 7, 8, 9 and so on.
# en: {count} steps
steps.other = \"\"
"
        );
        assert!(all.lacks(all.english(), &Asked::default()).is_none(), "it has them all");
    }

    #[test]
    fn some_of_it_can_wait() {
        let english = format!(
            "{ENGLISH}
[news]
older = \"Older\"

[news.\"0.4.8\"]
date = 2026-12-05
better.look = \"A new look\"

[news.\"0.4.7\"]
date = 2026-12-04
better.list = \"A longer list\"
better.pen = \"A finer pen\"
"
        );
        let all = Languages::of(&[("en", &english), ("pl", "[language]\nname = \"Polski\"\n")]).unwrap();
        let lacks = |without: &[&'static str], news| {
            let asked = Asked {
                without: without.to_vec(),
                news,
                ..Asked::default()
            };
            let (count, file) = all.lacks(all.find("pl").unwrap(), &asked).unwrap();
            let there = ["Quit", "Copy", "Older", "A new look", "A finer pen"].map(|text| file.contains(text));
            (count, there)
        };
        assert_eq!(lacks(&[], None), (7, [true; 5]));
        assert_eq!(lacks(&[], Some(1)), (5, [true, true, true, true, false]));
        assert_eq!(lacks(&["window"], Some(0)), (2, [false, true, true, false, false]));
        assert_eq!(lacks(&["news", "menu"], None), (2, [true, false, false, false, false]));
    }

    #[test]
    fn what_was_filled_in_is_put_where_it_belongs() {
        let before = all(&[("pl", POLISH)]);
        let filled = "\
[window]
# en: Quit
quit = \"Zakończ\"
# en: {count} steps
steps.few = \"{count} kroki\"
steps.other = \"\"
[menu]
copy = \"{copy}\"
paste = \"Wklej\"
";
        let (after, mistakes) = before.put(before.find("pl").unwrap(), filled);
        assert_eq!(
            after,
            "\
# As to a friend.

[language]
name = \"Polski\"

[language.forms]
one = \"n = 1\"
few = \"n % 10 = 2..4 and n % 100 != 12..14\"

[window]
# en: Quit
quit = \"Zakończ\"

# Short.
# en: {count} step
steps.one = \"{count} krok\"
# en: {count} steps
steps.few = \"{count} kroki\"

[menu]
# en: Copy
copy = \"Kopiuj\"
"
        );
        let told: Vec<_> = mistakes.iter().map(Mistake::to_string).collect();
        assert_eq!(
            told,
            [
                "pl.toml:8: menu.copy: {copy} is not in the English one",
                "pl.toml:9: menu.paste: the English texts have none of this name",
            ]
        );
        let after = all(&[("pl", &after)]);
        let (count, _) = after.lacks(after.find("pl").unwrap(), &Asked::default()).unwrap();
        assert_eq!(count, 1, "the one that was left empty");
    }

    #[test]
    fn what_is_alike_after_every_number_is_asked_for_once() {
        let english = format!("{ENGLISH}\n[clock]\nuntil.other = \"until {{time}}\"\n");
        let all = Languages::of(&[("en", &english), ("pl", POLISH)]).unwrap();
        let polish = all.find("pl").unwrap();
        let (_, file) = all.lacks(polish, &Asked::default()).unwrap();
        assert!(
            file.ends_with("[clock]\n# en: until {time}\nuntil.other = \"\"\n"),
            "{file}"
        );
        let two = [("one", "do {time} w nocy"), ("other", "do {time}")];
        let two = two.map(|(form, words)| format!("until.{form} = \"{words}\"\n"));
        let (after, mistakes) = all.put(polish, &format!("[clock]\n{}", two.concat()));
        assert!(mistakes.is_empty(), "{mistakes:?}");
        let its_own = two.map(|line| format!("# en: until {{time}}\n{line}")).concat();
        assert!(after.ends_with(&format!("[clock]\n{its_own}")), "{after}");
        // Who looks what differs in a variant has to see both.
        let files = [
            ("en", &*english),
            ("pl", &*after),
            ("szl", "[language]\nbelongs_to = \"pl\"\n"),
        ];
        let all = Languages::of(&files).unwrap();
        let asked = Asked {
            every: true,
            ..Asked::default()
        };
        let (_, file) = all.lacks(all.find("szl").unwrap(), &asked).unwrap();
        assert!(file.ends_with(&format!("[clock]\n{its_own}")), "{file}");
    }

    #[test]
    fn a_variant_has_only_what_differs() {
        let silesian = "[language]\nbelongs_to = \"pl\"\n";
        let all = all(&[("pl", POLISH), ("szl", silesian)]);
        let variant = all.find("szl").unwrap();
        let asked = Asked::default();
        assert!(all.lacks(variant, &asked).is_none(), "it reads all from the other");
        let (_, file) = all.lacks(variant, &Asked { every: true, ..asked }).unwrap();
        assert!(file.contains("copy = \"Kopiuj\""), "to look what differs: {file}");
        let (after, _) = all.put(variant, "[menu]\ncopy = \"Kopiuj\"\n[window]\nquit = \"Wyńdź\"\n");
        assert_eq!(
            after,
            "[language]\nbelongs_to = \"pl\"\n\n[window]\n# en: Quit\nquit = \"Wyńdź\"\n"
        );
    }
}
