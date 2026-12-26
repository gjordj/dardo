//! The languages: each has its file, and English says which texts there are.

use std::collections::HashMap;
use std::path::Path;
use std::{fs, io};

use crate::file::{File, Item, Mistake, Said};
use crate::form::{Form, Rules};
use crate::gaps::{self, COUNT};
use crate::line::{Place, Value};

const ENGLISH: &str = "en";
/// How it writes a list, a number, a day: not one of the texts.
pub(crate) const HEAD: &str = "language";
/// For how many letters there is room. English alone says it.
const ROOM: &str = "room";

pub struct Language {
    /// As a computer names it: `es`, `pt-BR`.
    pub code: String,
    pub file: File,
    /// Which one of the items of its file is at a place.
    places: HashMap<Place, usize>,
    pub rules: Rules,
}

pub struct Languages {
    /// English first, and the others by their codes.
    all: Vec<Language>,
    /// Of lines that nobody can read.
    pub mistakes: Vec<Mistake>,
}

/// One that English has, and that the others are made from.
#[derive(Debug, Clone)]
pub(crate) struct Text<'a> {
    pub place: &'a [String],
    pub forms: Vec<(Form, &'a str)>,
    pub notes: &'a [String],
}

impl Language {
    fn new(code: &str, written: &str) -> (Language, Vec<Mistake>) {
        let (file, mut mistakes) = File::read(code, written);
        let mut places = HashMap::new();
        for (at, item) in file.items.iter().enumerate() {
            if let Item::Says(said) = item
                && places.insert(said.place.clone(), at).is_some()
            {
                mistakes.push(mistake(code, said, "it is there twice"));
            }
        }
        let is_rule = |said: &&Said| matches!(&said.place[..], [head, forms, _] if head == HEAD && forms == "forms");
        let mut rules = Rules::default();
        for said in file.said().filter(is_rule) {
            let Value::Text(rule) = &said.value else { continue };
            if let Err(what) = rules.add(&said.place[2], rule) {
                mistakes.push(mistake(code, said, &what));
            }
        }
        let code = code.to_owned();
        let language = Language {
            code,
            file,
            places,
            rules,
        };
        (language, mistakes)
    }

    pub fn said(&self, place: &[String]) -> Option<&Said> {
        match self.file.items.get(*self.places.get(place)?)? {
            Item::Says(said) => Some(said),
            Item::Empty | Item::Table { .. } => None,
        }
    }

    pub fn text(&self, place: &[String]) -> Option<&str> {
        match &self.said(place)?.value {
            Value::Text(text) => Some(text),
            Value::Texts(_) | Value::Sign(_) => None,
        }
    }

    /// The notes of this table.
    pub(crate) fn above(&self, table: &[String]) -> &[String] {
        let notes = self.file.items.iter().find_map(|item| match item {
            Item::Table { place, notes } if place == table => Some(&notes[..]),
            _ => None,
        });
        notes.unwrap_or_default()
    }

    /// What its head says under this name.
    pub fn head(&self, name: &str) -> Option<&Value> {
        self.said(&[HEAD.to_owned(), name.to_owned()]).map(|said| &said.value)
    }

    /// The language that this one is a variant of.
    pub fn belongs_to(&self) -> Option<&str> {
        match self.head("belongs_to")? {
            Value::Text(code) => Some(code),
            Value::Texts(_) | Value::Sign(_) => None,
        }
    }

    /// Somebody has begun to write it.
    pub fn has_texts(&self) -> bool {
        self.file.said().any(|said| is_a_text(&said.place))
    }

    /// All that this one has, when it is English.
    pub(crate) fn texts(&self) -> Vec<Text<'_>> {
        let mut texts: Vec<Text> = vec![];
        for said in self.file.said().filter(|said| is_a_text(&said.place)) {
            let Value::Text(words) = &said.value else { continue };
            let words = words.as_str();
            let (place, form) = Form::split(&said.place);
            match texts.last_mut() {
                Some(last) if last.place == place => last.forms.push((form, words)),
                _ => texts.push(Text {
                    place,
                    forms: vec![(form, words)],
                    notes: &said.notes,
                }),
            }
        }
        texts
    }

    /// For how many letters there is room at this place, in English. `None`: a second line is
    /// no trouble there.
    pub(crate) fn room(&self, place: &[String]) -> Option<usize> {
        let fits = |pattern: &str| {
            let names: Vec<&str> = pattern.split('.').collect();
            names.len() == place.len()
                && names
                    .iter()
                    .zip(place)
                    .all(|(name, there)| *name == "*" || name == there)
        };
        self.file.said().find_map(|said| match (&said.place[..], &said.value) {
            ([room, pattern], Value::Sign(letters)) if room == ROOM && fits(pattern) => letters.parse().ok(),
            _ => None,
        })
    }
}

pub(crate) fn is_a_text(place: &[String]) -> bool {
    !place.first().is_some_and(|topic| topic == HEAD || topic == ROOM)
}

fn mistake(code: &str, said: &Said, what: &str) -> Mistake {
    Mistake {
        code: code.to_owned(),
        line: said.line,
        what: format!("{}: {what}", crate::line::shown(&said.place)),
    }
}

impl Languages {
    /// Every file of the folder is a language, and its name is the code of that.
    pub fn read(folder: &Path) -> io::Result<Languages> {
        let mut files = vec![];
        for file in fs::read_dir(folder)? {
            let path = file?.path();
            if path.extension().is_some_and(|end| end == "toml")
                && let Some(code) = path.file_stem().and_then(|code| code.to_str())
            {
                files.push((code.to_owned(), fs::read_to_string(&path)?));
            }
        }
        let files: Vec<_> = files.iter().map(|(code, written)| (&**code, &**written)).collect();
        Languages::of(&files).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "there is no en.toml"))
    }

    /// `None`: English is not there.
    pub fn of(files: &[(&str, &str)]) -> Option<Languages> {
        let mut files = files.to_vec();
        files.sort_by_key(|(code, _)| (*code != ENGLISH, *code));
        files.first().filter(|(code, _)| *code == ENGLISH)?;
        let read = files.into_iter().map(|(code, written)| Language::new(code, written));
        let (mut all, mistakes): (Vec<_>, Vec<_>) = read.unzip();
        for at in 0..all.len() {
            let base = all[at]
                .belongs_to()
                .and_then(|base| all.iter().find(|other| other.code == base));
            if let Some(rules) = base.map(|base| base.rules.clone())
                && all[at].rules == Rules::default()
            {
                all[at].rules = rules;
            }
        }
        let mistakes = mistakes.into_iter().flatten().collect();
        Some(Languages { all, mistakes })
    }

    pub fn english(&self) -> &Language {
        &self.all[0]
    }

    /// English is the first of them.
    pub fn all(&self) -> &[Language] {
        &self.all
    }

    pub fn find(&self, code: &str) -> Option<&Language> {
        self.all.iter().find(|language| language.code == code)
    }

    /// Where a text of this language is looked for, one after another: a variant has only
    /// what differs, and what nobody has written yet is in English.
    pub(crate) fn ways(&self, language: &Language) -> Vec<&Language> {
        let base = language.belongs_to().and_then(|base| self.find(base));
        let ways = [self.find(&language.code), base, Some(self.english())];
        ways.into_iter().flatten().collect()
    }
}

impl<'a> Text<'a> {
    /// What this form is made from. English may not have it.
    pub fn english(&self, form: Form) -> &'a str {
        let same = self.forms.iter().find(|(other, _)| *other == form);
        same.or(self.forms.last()).map_or("", |(_, words)| *words)
    }

    /// The names of all that is filled in, the number first.
    pub fn gaps(&self) -> Vec<&'a str> {
        let mut gaps: Vec<_> = self.forms.iter().flat_map(|(_, words)| gaps::names(words)).collect();
        gaps.extend(self.is_alike().then_some(COUNT));
        gaps.sort_by_key(|name| (*name != COUNT, *name));
        gaps.dedup();
        gaps
    }

    /// A number in it says which form it has.
    pub fn counts(&self) -> bool {
        self.gaps().contains(&COUNT)
    }

    fn has(&self, form: Form) -> bool {
        self.forms.iter().any(|(other, _)| *other == form)
    }

    /// With `other` alone, and no number in it, English says the same after every number:
    /// "until 1:00", "until 2:00". Spanish has two words for "the" there.
    pub(crate) fn is_alike(&self) -> bool {
        matches!(self.forms[..], [(Form::Other, words)] if !gaps::names(words).contains(&COUNT))
    }

    /// Where a language has this form of it, one place after the other. What is alike in
    /// English may be alike there too.
    pub(crate) fn places(&self, form: Form) -> Vec<Place> {
        let forms = [Some(form), self.is_alike().then_some(Form::Other)];
        forms.into_iter().flatten().map(|form| form.of(self.place)).collect()
    }

    /// What may be missing, for the form that says so.
    pub fn may_lack(&self) -> Vec<&'a str> {
        if self.counts() || !self.has(Form::Nothing) {
            return vec![];
        }
        let there = gaps::names(self.english(Form::Nothing));
        self.gaps().into_iter().filter(|gap| !there.contains(gap)).collect()
    }

    /// The forms that it needs in a language with these rules, and for a number those that
    /// each is for.
    pub fn needed(&self, rules: &Rules) -> Vec<(Form, Vec<u64>)> {
        if !self.counts() {
            return self.forms.iter().map(|(form, _)| (*form, vec![])).collect();
        }
        let mut needed = rules.needed();
        if self.has(Form::Nothing) {
            needed
                .iter_mut()
                .for_each(|(_, numbers)| numbers.retain(|number| *number != 0));
            needed.retain(|(_, numbers)| !numbers.is_empty());
            needed.insert(0, (Form::Nothing, vec![0]));
        }
        needed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line;

    const ENGLISH: &str = "\
[language.forms]
one = \"n = 1\"

[room]
\"notices.*.short\" = 12

[window]
# On a button.
quit = \"Quit\"
steps.none = \"No steps\"
steps.one = \"{count} step\"
steps.other = \"{count} steps\"
went.none = \"Went\"
went.other = \"Went to {place}\"
until.other = \"until {time}\"
";

    #[test]
    fn english_says_which_texts_there_are() {
        let all = Languages::of(&[("en", ENGLISH)]).unwrap();
        let texts = all.english().texts();
        let places: Vec<_> = texts.iter().map(|text| line::shown(text.place)).collect();
        assert_eq!(places, ["window.quit", "window.steps", "window.went", "window.until"]);
        let [quit, steps, went, until] = &texts[..] else {
            panic!("four")
        };
        assert_eq!(quit.notes, ["On a button."]);
        assert!(steps.counts() && !went.counts());
        assert_eq!((steps.may_lack(), went.may_lack()), (vec![], vec!["place"]));
        assert_eq!((until.gaps(), until.may_lack()), (vec!["count", "time"], vec![]));
        assert_eq!(steps.english(Form::Few), "{count} steps", "made from the last one");
    }

    #[test]
    fn a_number_needs_the_forms_of_the_language() {
        let all = Languages::of(&[("en", ENGLISH)]).unwrap();
        let texts = all.english().texts();
        let mut rules = Rules::default();
        rules.add("one", "n = 0,1").unwrap();
        let needed = texts[1].needed(&rules);
        let forms: Vec<_> = needed.iter().map(|(form, numbers)| (*form, numbers[0])).collect();
        assert_eq!(forms, [(Form::Nothing, 0), (Form::One, 1), (Form::Other, 2)]);
        let forms: Vec<_> = texts[2].needed(&rules).into_iter().map(|(form, _)| form).collect();
        assert_eq!(forms, [Form::Nothing, Form::Other], "no number is in it");
        let places = |text: usize| {
            let places = texts[text].places(Form::One);
            places.iter().map(|place| line::shown(place)).collect::<Vec<_>>()
        };
        assert_eq!(places(1), ["window.steps.one"]);
        assert_eq!(
            places(3),
            ["window.until.one", "window.until.other"],
            "it can be alike there too"
        );
    }

    #[test]
    fn a_variant_has_the_rules_of_its_language_and_is_looked_for_there_too() {
        let portuguese = "[language.forms]\none = \"n = 0,1\"\n";
        let variant = "[language]\nbelongs_to = \"pt-BR\"\n";
        let all = Languages::of(&[("pt-PT", variant), ("pt-BR", portuguese), ("en", ENGLISH)]).unwrap();
        let codes: Vec<_> = all.all().iter().map(|language| &*language.code).collect();
        assert_eq!(codes, ["en", "pt-BR", "pt-PT"]);
        let variant = all.find("pt-PT").unwrap();
        assert_eq!(variant.rules.of(0), Form::One);
        let ways: Vec<_> = all.ways(variant).into_iter().map(|language| &*language.code).collect();
        assert_eq!(ways, ["pt-PT", "pt-BR", "en"]);
        assert!(Languages::of(&[("es", portuguese)]).is_none());
    }

    #[test]
    fn a_place_can_have_little_room() {
        let all = Languages::of(&[("en", ENGLISH)]).unwrap();
        let room = |place: &[&str]| {
            all.english()
                .room(&place.iter().map(|name| name.to_string()).collect::<Vec<_>>())
        };
        assert_eq!(room(&["notices", "screen", "short"]), Some(12));
        assert_eq!(room(&["notices", "short"]), None);
    }
}
