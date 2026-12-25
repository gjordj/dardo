//! The texts of one language: a file of Markdown where each heading of the
//! second level is the name of a text, and what follows is the text.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Texts {
    /// As the language calls itself: the title of the file.
    pub name: String,
    texts: BTreeMap<String, String>,
}

impl Texts {
    pub fn read(written: &str) -> Result<Texts, String> {
        let mut parts = written.split("\n## ");
        let head = parts.next().unwrap_or_default();
        let name = head.lines().next().and_then(|line| line.strip_prefix("# "));
        let mut texts = BTreeMap::new();
        for part in parts {
            let (key, text) = part.split_once('\n').unwrap_or((part, ""));
            let (key, text) = (key.trim(), text.trim());
            if text.is_empty() {
                return Err(format!("{key} is empty"));
            }
            if texts.insert(key.to_owned(), text.to_owned()).is_some() {
                return Err(format!("{key} is there twice"));
            }
        }
        let name = name.ok_or("the first line is not the name of the language")?.to_owned();
        Ok(Texts { name, texts })
    }

    pub fn get(&self, key: &str) -> Result<&str, String> {
        let text = self.texts.get(key).map(String::as_str);
        text.ok_or_else(|| format!("no text is called {key}"))
    }

    #[cfg(test)]
    pub fn keys(&self) -> Vec<&String> {
        self.texts.keys().collect()
    }

    /// As the pictures read them.
    pub fn as_json(&self) -> String {
        let quoted = |text: &str| {
            let text = text.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{}\"", text.replace('\n', "\\n"))
        };
        let all = self.texts.iter();
        let all: Vec<_> = all
            .map(|(key, text)| format!("{}: {}", quoted(key), quoted(text)))
            .collect();
        format!("{{\n{}\n}}", all.join(",\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_is_the_name_of_a_text() {
        let texts = Texts::read("# Español\n\nTodo.\n\n## one\nUno\n\n## two\nDos,\n\ny «más»\n").unwrap();
        assert_eq!(
            (texts.name.as_str(), texts.get("one"), texts.get("two")),
            ("Español", Ok("Uno"), Ok("Dos,\n\ny «más»"))
        );
        assert_eq!(texts.get("three"), Err("no text is called three".into()));
        assert_eq!(
            texts.as_json(),
            "{\n\"one\": \"Uno\",\n\"two\": \"Dos,\\n\\ny «más»\"\n}"
        );
    }

    #[test]
    fn what_is_empty_or_there_twice_is_told() {
        let why = |written| Texts::read(written).unwrap_err();
        assert_eq!(why("# A\n\n## one\n\n## two\nb"), "one is empty");
        assert_eq!(why("# A\n\n## one\na\n\n## one\nb"), "one is there twice");
        assert_eq!(why("A\n\n## one\na"), "the first line is not the name of the language");
    }
}
