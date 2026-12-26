//! A file of texts, line by line, with its notes.

use crate::line::{self, Line, Place, Value};

/// Above a text in every language but English: what it was made from. When the English
/// text is another one now, somebody has to look at this one again.
const ENGLISH: &str = "en: ";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct File {
    /// Above everything: how this language speaks to them.
    pub about: Vec<String>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Empty,
    Table { place: Place, notes: Vec<String> },
    Says(Said),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub place: Place,
    pub value: Value,
    pub notes: Vec<String>,
    /// The English text that this one was made from.
    pub made_from: Option<String>,
    /// From one.
    pub line: usize,
}

/// Something in a file is wrong. The rest of it can be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    pub code: String,
    pub line: usize,
    pub what: String,
}

impl std::fmt::Display for Mistake {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "{}.toml:{}: {}", self.code, self.line, self.what)
    }
}

impl File {
    /// `code`: of its language. A line that cannot be read is left out.
    pub fn read(code: &str, written: &str) -> (File, Vec<Mistake>) {
        let mut file = File::default();
        let mut mistakes = vec![];
        let (mut table, mut notes) = (vec![], vec![]);
        for (at, line) in written.lines().enumerate() {
            match line::read(line) {
                Ok(Line::Note(note)) => notes.push(note),
                Ok(Line::Empty) if file.items.is_empty() => file.about.append(&mut notes),
                Ok(Line::Empty) => file.items.push(Item::Empty),
                Ok(Line::Table(place)) => {
                    table.clone_from(&place);
                    let notes = std::mem::take(&mut notes);
                    file.items.push(Item::Table { place, notes });
                }
                Ok(Line::Says(names, value)) => {
                    let place = table.iter().cloned().chain(names).collect();
                    let (english, notes) = std::mem::take(&mut notes)
                        .into_iter()
                        .partition::<Vec<String>, _>(|note| note.starts_with(ENGLISH));
                    let made_from = english.last().map(|note| note[ENGLISH.len()..].to_owned());
                    file.items.push(Item::Says(Said {
                        place,
                        value,
                        notes,
                        made_from,
                        line: at + 1,
                    }));
                }
                Err(what) => mistakes.push(Mistake {
                    code: code.to_owned(),
                    line: at + 1,
                    what,
                }),
            }
        }
        (file, mistakes)
    }

    pub fn said(&self) -> impl Iterator<Item = &Said> {
        self.items.iter().filter_map(|item| match item {
            Item::Says(said) => Some(said),
            Item::Empty | Item::Table { .. } => None,
        })
    }
}

/// The lines of a file, as they are put together.
#[derive(Debug, Default)]
pub(crate) struct Written {
    lines: String,
    /// The names here are those of the last table.
    table: Place,
    /// A table that has nothing in it yet, with its notes. It comes with its first text.
    waits: Vec<String>,
    /// An empty line does so too: there are never two of them.
    is_apart: bool,
}

impl Written {
    pub fn note(&mut self, note: &str) {
        self.begin();
        self.line(format!("# {note}").trim_end());
    }

    pub fn apart(&mut self) {
        self.is_apart = true;
    }

    pub fn table(&mut self, place: &[String], notes: &[String]) {
        self.table = place.to_vec();
        let notes = notes.iter().map(|note| format!("# {note}"));
        self.waits = notes.chain([format!("[{}]", line::shown(place))]).collect();
    }

    pub fn english(&mut self, text: &str) {
        self.note(&format!("{ENGLISH}{text}"));
    }

    /// `place`: from the start of the file.
    pub fn says(&mut self, place: &[String], value: &Value) {
        self.begin();
        let names = place.strip_prefix(&self.table[..]).unwrap_or(place);
        self.line(&format!("{} = {}", line::shown(names), value.shown()));
    }

    fn begin(&mut self) {
        let waits = std::mem::take(&mut self.waits);
        if (self.is_apart || !waits.is_empty()) && !self.lines.is_empty() {
            self.lines.push('\n');
        }
        self.is_apart = false;
        waits.iter().for_each(|line| self.line(line));
    }

    fn line(&mut self, line: &str) {
        self.lines.push_str(line);
        self.lines.push('\n');
    }

    pub fn into_text(self) -> String {
        self.lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRITTEN: &str = "\
# As to a friend.

[language]
name = \"Español\"

[window]
# Of a page.
# en: History
history = \"Historial\"
wrong
# en: Quit
quit = \"Salir\"
";

    #[test]
    fn a_text_has_its_place_its_notes_and_the_english_that_it_was_made_from() {
        let (file, mistakes) = File::read("es", WRITTEN);
        assert_eq!(file.about, ["As to a friend."]);
        let said: Vec<_> = file
            .said()
            .map(|said| (line::shown(&said.place), said.made_from.as_deref()))
            .collect();
        assert_eq!(
            said,
            [
                ("language.name".to_owned(), None),
                ("window.history".to_owned(), Some("History")),
                ("window.quit".to_owned(), Some("Quit")),
            ]
        );
        assert_eq!(file.said().nth(1).unwrap().notes, ["Of a page."]);
        let told: Vec<_> = mistakes.iter().map(Mistake::to_string).collect();
        assert_eq!(told, ["es.toml:10: a = is missing after the name"]);
    }

    #[test]
    fn a_table_is_written_with_its_first_text_and_never_without_one() {
        let name = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Place>();
        let mut written = Written::default();
        written.table(&name(&["menu"]), &["Nobody sees it.".into()]);
        written.apart();
        written.table(&name(&["window"]), &[]);
        written.english("Quit");
        written.says(&name(&["window", "quit"]), &Value::Text("Salir".into()));
        written.apart();
        written.apart();
        written.says(&name(&["window", "copy"]), &Value::Text("Copiar".into()));
        written.apart();
        assert_eq!(
            written.into_text(),
            "[window]\n# en: Quit\nquit = \"Salir\"\n\ncopy = \"Copiar\"\n"
        );
    }
}
