//! The texts as Rust: a type for each table of the English file, and a value of all of them for
//! each language. A text without a gap is a field, and one with gaps a method that has them by
//! name: `texts.window.quit` and `texts.window.updating(version)`.

use std::borrow::Cow;

use crate::check::{gaps_of_the_head, wrong};
use crate::form::Form;
use crate::gaps::{self, COUNT, Part, is_drawn};
use crate::language::{Language, Languages, Text, is_a_text};
use crate::line::Value;

/// What the English file has at one name.
enum Node<'a> {
    Table(Table<'a>),
    Text(Text<'a>),
    /// `true`, `2026-12-25`.
    Sign(&'a str),
}

/// By their names, as the file has them.
#[derive(Default)]
struct Table<'a>(Vec<(&'a str, Node<'a>)>);

/// How the program has a text.
enum Kind<'a> {
    /// As it is.
    Plain,
    /// So many parts, with what is drawn between them.
    Around(usize),
    /// To be filled in. Some of it may be missing: then the text is another one.
    Filled { gaps: Vec<&'a str>, may_lack: Vec<&'a str> },
}

impl<'a> Table<'a> {
    fn put(&mut self, place: &'a [String], node: Node<'a>) {
        let [name, rest @ ..] = place else { return };
        if rest.is_empty() {
            return self.0.push((name, node));
        }
        if self.find(name).is_none() {
            self.0.push((name, Node::Table(Table::default())));
        }
        let mut tables = self.0.iter_mut().filter_map(|(other, node)| match node {
            Node::Table(table) if *other == name.as_str() => Some(table),
            _ => None,
        });
        if let Some(table) = tables.next() {
            table.put(rest, node);
        }
    }

    fn find(&self, name: &str) -> Option<&Node<'a>> {
        self.0.iter().find(|(other, _)| *other == name).map(|(_, node)| node)
    }

    fn names(&self) -> Vec<&'a str> {
        self.0.iter().map(|(name, _)| *name).collect()
    }

    fn tables(&self) -> impl Iterator<Item = (&'a str, &Table<'a>)> {
        self.0.iter().filter_map(|(name, node)| match node {
            Node::Table(table) => Some((*name, table)),
            Node::Text(_) | Node::Sign(_) => None,
        })
    }

    /// A line, and all of it.
    fn is_told(&self) -> bool {
        self.names() == ["short", "full"]
    }

    /// It has things that one can say, or it is a version: both are in a list.
    fn is_listed(&self) -> bool {
        self.find("title").is_some_and(|_| self.tables().next().is_some()) || self.find("date").is_some()
    }
}

impl<'a> Kind<'a> {
    fn of(text: &Text<'a>) -> Kind<'a> {
        match &text.gaps()[..] {
            [] => Kind::Plain,
            gaps if text.forms.len() == 1 && gaps.iter().all(|gap| is_drawn(gap)) => Kind::Around(gaps.len() + 1),
            gaps => Kind::Filled {
                gaps: gaps.to_vec(),
                may_lack: text.may_lack(),
            },
        }
    }
}

/// In the head, for one that is read from the right, and for one that writes a noun with a
/// capital wherever it stands.
const FROM_RIGHT: &str = "is_from_right";
const CAPITAL: &str = "nouns_are_capital";

/// `written` in `dardo-language`.
pub fn rust(all: &Languages) -> String {
    let texts = all.english().texts();
    let mut english = Table::default();
    for said in all.english().file.said().filter(|said| is_a_text(&said.place)) {
        if let Value::Sign(sign) = &said.value {
            english.put(&said.place, Node::Sign(sign));
        } else if let Some(text) = texts.iter().find(|text| Form::split(&said.place).0 == text.place)
            && said.place == text.forms[0].0.of(text.place)
        {
            english.put(text.place, Node::Text(text.clone()));
        }
    }
    let mut out = String::from("// Out of the files in `texts`, by build.rs.\n\n");
    types(&english, &mut out);
    // One with its head alone would be offered to them, and say all in English.
    let written: Vec<_> = all.all().iter().filter(|language| language.has_texts()).collect();
    for language in &written {
        value(all, language, &english, &mut out);
    }
    for language in &written {
        let form = form(language);
        // A variant can lack all texts that are filled in.
        if out.contains(&format!("form: {form} }}")) {
            out += &format!("const {form}: fn(u64) -> usize = {};\n", language.rules.rust());
        }
    }
    let names: Vec<_> = written
        .iter()
        .map(|language| format!("&{}", constant(&language.code)))
        .collect();
    let count = names.len();
    out + &format!("pub static WRITTEN: [&Texts; {count}] = [{}];\n", names.join(", "))
}

/// `pt-BR` is `PT_BR`.
fn constant(code: &str) -> String {
    code.replace('-', "_").to_uppercase()
}

/// What tells which form a word has there after a number.
fn form(language: &Language) -> String {
    format!("FORM_{}", constant(&language.code))
}

/// `used_for` is `UsedFor`.
fn type_name(name: &str) -> String {
    let words = name.split('_').map(|word| {
        let (first, rest) = word.split_at(1.min(word.len()));
        first.to_uppercase() + rest
    });
    words.collect()
}

// ------------------------------------------------------------------------------- the types

fn types(english: &Table, out: &mut String) {
    let mut fields = String::from("    pub writing: crate::writing::Writing,\n");
    for (topic, table) in english.tables() {
        fields += &format!("    pub {topic}: {topic}::Texts,\n");
        *out += &format!("pub mod {topic} {{\n");
        type_of("Texts", table, out);
        *out += "}\n\n";
    }
    *out += &format!("#[derive(Debug)]\npub struct Texts {{\n{fields}}}\n\n");
}

fn type_of(name: &str, table: &Table, out: &mut String) {
    let (mut fields, mut methods) = (String::new(), String::new());
    for (name, node) in &table.0 {
        match node {
            Node::Text(text) => match Kind::of(text) {
                Kind::Plain => fields += &format!("    pub {name}: &'static str,\n"),
                Kind::Around(parts) => fields += &format!("    pub {name}: [&'static str; {parts}],\n"),
                Kind::Filled { gaps, may_lack } => {
                    fields += &format!("    pub(super) {name}: crate::sentence::Sentence,\n");
                    methods += &method(name, &gaps, &may_lack);
                }
            },
            Node::Table(table) if table.is_listed() => (),
            Node::Table(table) if table.is_told() => {
                let is_plain = matches!(table.find("full"), Some(Node::Text(full)) if full.gaps().is_empty());
                let told = if is_plain { "Told" } else { "Failed" };
                fields += &format!("    pub {name}: crate::{told},\n");
            }
            Node::Table(table) => {
                fields += &format!("    pub {name}: {},\n", type_name(name));
                type_of(&type_name(name), table, out);
            }
            Node::Sign(_) => (),
        }
    }
    if let Some((_, listed)) = table.tables().find(|(_, table)| table.is_listed()) {
        fields += match listed.find("date") {
            Some(_) => "    pub versions: &'static [crate::news::Version],\n",
            None => "    pub groups: &'static [crate::learn::Group],\n",
        };
    }
    *out += &format!("#[derive(Debug)]\npub struct {name} {{\n{fields}}}\n\n");
    if !methods.is_empty() {
        *out += &format!("impl {name} {{\n{methods}}}\n\n");
    }
}

/// The number says which form it is, and what is not there does, too.
fn method(name: &str, gaps: &[&str], may_lack: &[&str]) -> String {
    let filled: Vec<_> = gaps.iter().filter(|gap| !is_drawn(gap)).collect();
    let mut takes = String::new();
    let mut gives = vec![];
    for gap in &filled {
        let (kind, given) = match **gap {
            COUNT => ("u64", "&count.to_string()".to_owned()),
            gap if may_lack.contains(&gap) => ("Option<&str>", format!("{gap}.unwrap_or_default()")),
            gap => ("&str", gap.to_owned()),
        };
        takes += &format!(", {gap}: {kind}");
        gives.push(given);
    }
    let is_there: Vec<_> = may_lack.iter().map(|gap| format!("{gap}.is_some()")).collect();
    let form = match (gaps.contains(&COUNT), &is_there[..]) {
        (true, _) => "after(count)".to_owned(),
        (false, []) => "whole()".to_owned(),
        (false, there) => format!("whole_if({})", there.join(" && ")),
    };
    let (gives_back, fills) = match gaps.len() - filled.len() {
        0 => ("String".to_owned(), "filled"),
        drawn => (format!("[String; {}]", drawn + 1), "around"),
    };
    format!(
        "    pub fn {name}(&self{takes}) -> {gives_back} {{\n        crate::sentence::{fills}(self.{name}.{form}, &[{}])\n    }}\n",
        gives.join(", ")
    )
}

// ------------------------------------------------------------------------------ the values

fn value(all: &Languages, language: &Language, english: &Table, out: &mut String) {
    let name = constant(&language.code);
    *out += &format!(
        "static {name}: Texts = Texts {{\n    writing: {},\n",
        writing(all, language)
    );
    for (topic, table) in english.tables() {
        let fields = Values { all, language, topic }.fields(table);
        *out += &format!("    {topic}: {topic}::Texts {{\n{fields}    }},\n");
    }
    *out += "};\n\n";
}

struct Values<'a> {
    all: &'a Languages,
    language: &'a Language,
    topic: &'a str,
}

impl Values<'_> {
    fn fields(&self, table: &Table) -> String {
        let mut fields = String::new();
        let mut listed = vec![];
        for (name, node) in &table.0 {
            let value = match node {
                Node::Text(text) => self.text(text),
                Node::Table(table) if table.is_listed() => {
                    listed.push((*name, table));
                    continue;
                }
                Node::Table(table) if table.is_told() => {
                    let is_plain = matches!(table.find("full"), Some(Node::Text(full)) if full.gaps().is_empty());
                    let told = if is_plain { "Told" } else { "Failed" };
                    format!("crate::{told} {{\n{}}}", self.fields(table))
                }
                Node::Table(table) => format!("{}::{} {{\n{}}}", self.topic, type_name(name), self.fields(table)),
                Node::Sign(_) => continue,
            };
            fields += &format!("{name}: {value},\n");
        }
        if let Some((_, first)) = listed.first() {
            let is_version = first.find("date").is_some();
            let list: String = listed.iter().map(|(name, table)| self.listed(name, table)).collect();
            fields += &format!("{}: &[\n{list}],\n", if is_version { "versions" } else { "groups" });
        }
        fields
    }

    /// A group of what one can say, or a version.
    fn listed(&self, name: &str, table: &Table) -> String {
        let things = |table: &Table| table.tables().map(|(_, thing)| self.thing(thing)).collect::<String>();
        if let Some(Node::Sign(date)) = table.find("date") {
            let date: Vec<_> = date.split('-').map(|number| number.trim_start_matches('0')).collect();
            let new = match table.find("new") {
                Some(Node::Table(new)) => things(new),
                _ => String::new(),
            };
            let better: String = match table.find("better") {
                Some(Node::Table(better)) => better
                    .0
                    .iter()
                    .map(|(_, node)| self.plain(Some(node)) + ",\n")
                    .collect(),
                _ => String::new(),
            };
            return format!(
                "crate::news::Version {{ number: {name:?}, date: crate::news::on({}), new: &[\n{new}], better: \
                 &[\n{better}] }},\n",
                date.join(", ")
            );
        }
        let title = self.plain(table.find("title"));
        format!(
            "crate::learn::Group {{ title: {title}, things: &[\n{}] }},\n",
            things(table)
        )
    }

    fn thing(&self, thing: &Table) -> String {
        let how = match thing.find("first") {
            Some(first) => format!("Needs({})", self.plain(Some(first))),
            None if thing.find("tried").is_some() => "Tried".into(),
            None if thing.find("mutes").is_some() => "Mutes".into(),
            None if thing.find("pressed").is_some() => "Pressed".into(),
            None => "Always".into(),
        };
        let is_borrowed = matches!(thing.find("says"), Some(Node::Text(says)) if self.is_borrowed(says));
        let [says, does] = ["says", "does"].map(|name| self.plain(thing.find(name)));
        format!(
            "crate::learn::Thing {{ says: {says}, does: {does}, how: crate::learn::How::{how}, is_borrowed: \
             {is_borrowed} }},\n"
        )
    }

    /// Neither the language has it nor the one that it is a variant of: it is in English there.
    fn is_borrowed(&self, text: &Text) -> bool {
        let english = &self.all.english().code;
        self.language.code != *english && self.said(text).0.code == *english
    }

    /// One without gaps. What is not there is empty.
    fn plain(&self, node: Option<&Node>) -> String {
        match node {
            Some(Node::Text(text)) => self.text(text),
            _ => "\"\"".into(),
        }
    }

    fn text(&self, text: &Text) -> String {
        let (language, forms) = self.said(text);
        let is_from_right = is_true(self.all, language, FROM_RIGHT);
        let read = |words| match is_from_right {
            true => begun_from_the_right(&closed_from_the_right(words)).into_owned().into(),
            false => Cow::Borrowed(words),
        };
        let whole = forms.last().map_or("", |(_, words)| *words);
        match Kind::of(text) {
            Kind::Plain => format!("{:?}", read(whole)),
            Kind::Around(_) => {
                let parts = whole.split('{');
                let parts = parts.map(|part| part.split_once('}').map_or(part, |(_, after)| after));
                format!("{:?}", parts.collect::<Vec<_>>())
            }
            Kind::Filled { gaps, .. } => {
                let gaps: Vec<_> = gaps.into_iter().filter(|gap| !is_drawn(gap)).collect();
                let written = |words| parts(&read(words), &gaps, is_from_right);
                let none = forms.iter().find(|(form, _)| *form == Form::Nothing);
                let none = none.map_or("None".to_owned(), |(_, words)| format!("Some({})", written(words)));
                let forms = forms.iter().filter(|(form, _)| *form != Form::Nothing);
                let forms: Vec<_> = forms.map(|(_, words)| written(words)).collect();
                format!(
                    "crate::sentence::Sentence {{ none: {none}, forms: &[{}], form: {} }}",
                    forms.join(", "),
                    form(language)
                )
            }
        }
    }

    /// The text of this language, or of the one that it is read in there: with the rules of
    /// the same.
    fn said<'a>(&'a self, text: &Text<'a>) -> (&'a Language, Vec<(Form, &'a str)>) {
        let room = self.all.english().room(text.place);
        let there = |language: &'a Language| {
            let forms = text.needed(&language.rules).into_iter().map(|(form, numbers)| {
                let words = text.places(form).iter().find_map(|place| language.text(place))?;
                wrong(words, text, form, &numbers, room)
                    .is_none()
                    .then_some((form, words))
            });
            Some((language, forms.collect::<Option<Vec<_>>>()?))
        };
        let mut ways = self.all.ways(self.language).into_iter();
        ways.find_map(there)
            .unwrap_or_else(|| (self.all.english(), text.forms.clone()))
    }
}

/// Whether the head says so, or that of the language that this is a variant of.
fn is_true(all: &Languages, language: &Language, name: &str) -> bool {
    all.ways(language).into_iter().any(|way| way.head(name).is_some())
}

/// A line is read from the side of its first letter, and what is filled in is none of its own.
/// One that begins with that, or with a name in the letters of English, would stand in the order
/// of English. A mark that nobody sees is a letter from the right.
fn begun_from_the_right(words: &str) -> Cow<'_, str> {
    let parts = gaps::parts(words).unwrap_or_default();
    let is_there = |letter: char| letter.is_alphabetic() && matches!(letter, '\u{590}'..='\u{8FF}');
    let letters = parts.iter().flat_map(|part| match part {
        Part::Words(words) => words.chars(),
        Part::Gap(_) => "".chars(),
    });
    let mut letters = letters.filter(|letter| letter.is_alphabetic());
    let begins = letters.next();
    let is_said = begins.is_some_and(is_there);
    // Around keys that are drawn there are two lines.
    let is_whole = !parts.iter().any(|part| matches!(part, Part::Gap(gap) if is_drawn(gap)));
    let is_other = letters.any(is_there) || words.contains('،') || matches!(parts[..], [Part::Gap(_), ..]);
    match !is_said && is_whole && is_other {
        true => format!("\u{200F}{words}").into(),
        false => words.into(),
    }
}

/// What stands between two words of English is painted as a part of them, and a quote would close
/// at the wrong end when such a word comes next. The same mark behind it keeps it at its own.
fn closed_from_the_right(words: &str) -> String {
    const CLOSES: [char; 5] = ['“', '”', '»', '״', '"'];
    let is_english = |letter: char| letter.is_alphabetic() && !matches!(letter, '\u{590}'..='\u{8FF}');
    let first_letter = |words: &str| {
        let parts = gaps::parts(words).unwrap_or_default().into_iter();
        let mut letters = parts.flat_map(|part| match part {
            Part::Words(words) => words.chars(),
            Part::Gap(_) => "".chars(),
        });
        letters.find(|letter| letter.is_alphabetic())
    };
    let mut read = String::new();
    for (at, sign) in words.char_indices() {
        let is_behind_english = CLOSES.contains(&sign) && read.ends_with(is_english);
        read.push(sign);
        if is_behind_english && first_letter(&words[at + sign.len_utf8()..]).is_some_and(is_english) {
            read.push('\u{200F}');
        }
    }
    read
}

/// `gaps`: in the order in which the program gives them. `is_apart`: what is filled in can be
/// read from the other side than the words around it.
fn parts(words: &str, gaps: &[&str], is_apart: bool) -> String {
    let parts = gaps::parts(words)
        .unwrap_or_default()
        .into_iter()
        .map(|part| match part {
            Part::Words(words) => format!("Words({words:?})"),
            Part::Gap(gap) if is_drawn(gap) => "Drawn".into(),
            Part::Gap(gap) => format!(
                "{}({})",
                if is_apart { "Apart" } else { "Gap" },
                gaps.iter().position(|other| *other == gap).unwrap_or_default()
            ),
        });
    format!("&[{}]", parts.collect::<Vec<_>>().join(", "))
}

/// How it writes a list, a day, a number.
fn writing(all: &Languages, language: &Language) -> String {
    let find = |name: &str| all.ways(language).into_iter().find_map(|language| language.head(name));
    let text = |name: &str| match find(name) {
        Some(Value::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let texts = |value: Option<&Value>| match value {
        Some(Value::Texts(texts)) => format!("&{texts:?}"),
        _ => "&[]".into(),
    };
    let also = texts(language.head("also"));
    let mut fields = format!(
        "code: {:?}, name: {:?}, also: {also}",
        language.code,
        own_name(language)
    );
    for name in [FROM_RIGHT, CAPITAL] {
        fields += &format!(", {name}: {}", is_true(all, language, name));
    }
    for name in ["comma", "decimal"] {
        fields += &format!(", {name}: {:?}", text(name));
    }
    for name in [
        "quotes",
        "and",
        "sentences",
        "date",
        "date_with_year",
        "short_date",
        "time",
        "time_of_twelve",
    ] {
        fields += &format!(", {name}: {}", parts(&text(name), gaps_of_the_head(name), false));
    }
    for name in ["months", "short_months", "halves"] {
        fields += &format!(", {name}: {}", texts(find(name)));
    }
    // They go with the "and" that is written there.
    let list = all
        .ways(language)
        .into_iter()
        .find(|language| language.head("and").is_some());
    let of_the_list = |name: &str| list.and_then(|language| language.head(name));
    // Few say it: in the others it is this one.
    let or = |name: &str, usual: &str| match of_the_list(name) {
        Some(Value::Text(own)) => own.clone(),
        _ => text(usual),
    };
    fields += &format!(", between: {:?}", or("between", "comma"));
    for name in ["and_of_three", "other_and"] {
        fields += &format!(", {name}: {}", parts(&or(name, "and"), gaps_of_the_head(name), false));
    }
    for name in ["other_and_before", "other_and_not_before"] {
        fields += &format!(", {name}: {}", texts(of_the_list(name)));
    }
    format!("crate::writing::Writing {{ {fields} }}")
}

fn own_name(language: &Language) -> &str {
    match language.head("name") {
        Some(Value::Text(name)) => name,
        _ => &language.code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "\
[language]
name = \"English\"
quotes = \"“{text}”\"

[language.forms]
one = \"n = 1\"

[window]
quit = \"Quit\"
to_talk = \"Press {drawn_keys} to talk\"
say = \"Say {drawn_yes} or {drawn_no}\"
steps.none = \"No steps\"
steps.one = \"{count} step\"
steps.other = \"{count} steps\"
pressed.none = \"Pressed {drawn_keys}\"
pressed.other = \"Pressed {drawn_keys} in {into}\"
until.other = \"until {time}\"
no_sound.short = \"No sound\"
no_sound.full = \"No sound: {why}.\"

[learn]
try_it = \"Try it\"

[learn.talk]
title = \"Talk\"
milk.says = \"Put milk on my list\"
milk.tried = true

[news.\"0.4.8\"]
date = 2026-12-05
better.look = \"A new look\"
";
    const POLISH: &str = "\
[language]
name = \"Polski\"
also = [\"szl\"]

[language.forms]
one = \"n = 1\"
few = \"n % 10 = 2..4 and n % 100 != 12..14\"

[window]
quit = \"Zakończ\"
to_talk = \"Powiedz coś\"
steps.none = \"Nic\"
steps.one = \"{count} krok\"
steps.few = \"{count} kroki\"
";

    fn written(others: &[(&str, &str)]) -> String {
        let files: Vec<_> = others.iter().copied().chain([("en", ENGLISH)]).collect();
        rust(&Languages::of(&files).unwrap())
    }

    #[test]
    fn a_text_is_a_field_and_one_with_gaps_takes_them_by_name() {
        let rust = written(&[]);
        for line in [
            "pub mod window {",
            "    pub quit: &'static str,",
            "    pub to_talk: [&'static str; 2],",
            "    pub say: [&'static str; 3],",
            "    pub(super) steps: crate::sentence::Sentence,",
            "    pub fn steps(&self, count: u64) -> String {",
            "        crate::sentence::filled(self.steps.after(count), &[&count.to_string()])",
            "    pub fn pressed(&self, into: Option<&str>) -> [String; 2] {",
            "        crate::sentence::around(self.pressed.whole_if(into.is_some()), &[into.unwrap_or_default()])",
            "    pub fn until(&self, count: u64, time: &str) -> String {",
            "        crate::sentence::filled(self.until.after(count), &[&count.to_string(), time])",
            "    pub no_sound: crate::Failed,",
            "    pub groups: &'static [crate::learn::Group],",
            "    pub versions: &'static [crate::news::Version],",
            "const FORM_EN: fn(u64) -> usize = |n| if matches!(n, 1..=1) { 0 } else { 1 };",
            "to_talk: [\"Press \", \" to talk\"],",
            "say: [\"Say \", \" or \", \"\"],",
            "crate::learn::Thing { says: \"Put milk on my list\", does: \"\", how: crate::learn::How::Tried, \
             is_borrowed: false },",
            "crate::news::Version { number: \"0.4.8\", date: crate::news::on(2026, 12, 5), new: &[",
            "\"A new look\",",
            "pub static WRITTEN: [&Texts; 1] = [&EN];",
        ] {
            assert!(rust.lines().any(|there| there == line), "{line}\n\nis not in\n\n{rust}");
        }
    }

    #[test]
    fn a_language_writes_once_what_is_alike_after_every_number() {
        let until = |texts: &str| {
            let head = "[language]\nname = \"X\"\n\n[language.forms]\none = \"n = 1\"\n";
            let rust = written(&[("xx", &format!("{head}\n[window]\n{texts}\n"))]);
            let (_, its_own) = rust.split_once("static XX: Texts").unwrap();
            let line = its_own.lines().find(|line| line.starts_with("until: "));
            line.unwrap().to_owned()
        };
        let sentence = |forms: [&str; 2]| {
            let forms = forms.map(|words| format!("&[Words({words:?}), Gap(1)]")).join(", ");
            format!("until: crate::sentence::Sentence {{ none: None, forms: &[{forms}], form: FORM_XX }},")
        };
        assert_eq!(until("until.other = \"bis {time}\""), sentence(["bis ", "bis "]));
        let two = "until.one = \"hasta la {time}\"\nuntil.other = \"hasta las {time}\"";
        assert_eq!(until(two), sentence(["hasta la ", "hasta las "]));
    }

    /// Its row on a page shows that. Who writes the English words there means them.
    #[test]
    fn what_one_says_knows_whether_it_is_only_borrowed_from_english() {
        let lacks_it = "[language]\nname = \"Čeština\"\n\n[learn]\ntry_it = \"Zkusit\"\n";
        let has_it = format!("{lacks_it}\n[learn.talk]\nmilk.says = \"Put milk on my list\"\n");
        for (czech, is_borrowed) in [(lacks_it, true), (has_it.as_str(), false)] {
            let rust = written(&[("cs", czech)]);
            let (_, czech) = rust.split_once("static CS: Texts").unwrap();
            let line = format!("how: crate::learn::How::Tried, is_borrowed: {is_borrowed} }}");
            assert!(czech.contains(&line), "{line}\n\nis not in\n\n{czech}");
        }
    }

    #[test]
    fn what_is_filled_in_stands_apart_where_one_reads_from_the_right() {
        let hebrew = "\
[language]
name = \"עברית\"
is_from_right = true

[window]
no_sound.short = \"אין צליל\"
no_sound.full = \"אין צליל: {why}.\"
";
        let rust = written(&[("he", hebrew)]);
        let (_, hebrew) = rust.split_once("static HE: Texts").unwrap();
        assert!(
            hebrew.contains("[Words(\"אין צליל: \"), Apart(0), Words(\".\")]"),
            "{hebrew}"
        );
        assert!(hebrew.contains("[Gap(0), Words(\" steps\")]"), "that one is in English");
        let ways = [
            "code: \"en\", name: \"English\", also: &[], is_from_right: false",
            "is_from_right: true",
        ];
        assert!(ways.iter().all(|way| rust.contains(way)), "{rust}");
    }

    #[test]
    fn a_quote_closes_at_its_own_end_where_one_reads_from_the_right() {
        for words in ["بولیں ”open Notes“| (Notes کھولیں)", "”One“|، ”two“|، ”three“ …"]
        {
            assert_eq!(
                closed_from_the_right(&words.replace('|', "")),
                words.replace('|', "\u{200F}")
            );
        }
        for words in [
            "قل «open Notes» (افتح Notes)",
            "”{yes}“ یا ”{no}“",
            "بولیں ”open Notes“ {name}",
            "דו״ח",
        ] {
            assert_eq!(closed_from_the_right(words), words);
        }
    }

    #[test]
    fn a_line_is_read_from_the_right_whatever_it_begins_with() {
        let read = |words: &str| begun_from_the_right(words).into_owned();
        for words in [
            "Dardo בודק",
            "{does} (Dardo میں)",
            "{who}: {said}",
            "{all}.",
            "”One“، ”two“",
        ] {
            assert_eq!(read(words), format!("\u{200F}{words}"));
        }
        for words in [
            "פתח את Mail",
            "\"{name}\" נפתח",
            "{does} (ב-Dardo)",
            // English, a price, and what is before keys and after them.
            "Esc",
            "${number}",
            "{drawn_keys} ב-{into}",
            "",
        ] {
            assert_eq!(read(words), words);
        }
        let urdu = "[language]\nname = \"اردو\"\nis_from_right = true\n\n[window]\nquit = \"Dardo بند کریں\"\n";
        let rust = written(&[("ur", urdu)]);
        assert!(rust.contains("quit: \"\\u{200f}Dardo بند کریں\""), "{rust}");
        assert!(rust.contains("quit: \"Quit\""), "English is as it was");
    }

    #[test]
    fn what_a_language_lacks_or_has_wrong_is_in_english_with_the_rules_of_english() {
        let rust = written(&[("pl", POLISH)]);
        let (_, polish) = rust.split_once("static PL: Texts").unwrap();
        for line in [
            "quit: \"Zakończ\",",
            // It has no keys in it.
            "to_talk: [\"Press \", \" to talk\"],",
            // One of its forms is missing.
            "steps: crate::sentence::Sentence { none: Some(&[Words(\"No steps\")]), forms: &[&[Gap(0), \
             Words(\" step\")], &[Gap(0), Words(\" steps\")]], form: FORM_EN },",
        ] {
            assert!(
                polish.lines().any(|there| there == line),
                "{line}\n\nis not in\n\n{polish}"
            );
        }
        assert!(rust.contains("code: \"pl\", name: \"Polski\", also: &[\"szl\"]"));
        assert!(rust.contains("quotes: &[Words(\"“\"), Gap(0), Words(\"”\")]"));
        assert!(rust.ends_with("pub static WRITTEN: [&Texts; 2] = [&EN, &PL];\n"));
        let rust = written(&[("pl", POLISH), ("sk", "[language]\nname = \"Slovenčina\"\n")]);
        assert!(
            rust.ends_with("[&EN, &PL];\n"),
            "nobody has written a text of that one yet"
        );
    }

    #[test]
    fn a_variant_has_only_the_rules_that_it_uses() {
        let british = |text: &str| {
            let file = format!("[language]\nname = \"English (UK)\"\nbelongs_to = \"en\"\n\n[window]\n{text}\n");
            let rust = written(&[("en-GB", &file)]);
            assert!(rust.contains("static EN_GB: Texts"), "{rust}");
            rust.contains("const FORM_EN_GB")
        };
        assert!(!british("quit = \"Leave\""), "nobody would use them");
        assert!(british("no_sound.full = \"No sound at all: {why}.\""));
    }
}
