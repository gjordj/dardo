//! One line of a file of texts. The files are TOML, so every editor knows them, and they need
//! little of it: a text is on one line, however long it is, and so is a note. That way what
//! somebody wrote above a text is still there when the file is written once more.

/// The names that lead to a text: `notices`, `screen`, `short`.
pub type Place = Vec<String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    Empty,
    /// What is after its `#`.
    Note(String),
    /// `[notices]`: the names below it are in there.
    Table(Place),
    /// `stopped = "Dardo stopped"`.
    Says(Place, Value),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Texts(Vec<String>),
    /// For the code, as it is written: `true`, `40`, `2026-12-25`.
    Sign(String),
}

pub(crate) fn read(line: &str) -> Result<Line, String> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(Line::Empty);
    }
    if let Some(note) = line.strip_prefix('#') {
        return Ok(Line::Note(note.trim().to_owned()));
    }
    if let Some(table) = line.strip_prefix('[') {
        let (place, rest) = names(table)?;
        return match rest {
            "]" => Ok(Line::Table(place)),
            _ => Err("only a ] can be after the name of a table".into()),
        };
    }
    let (place, rest) = names(line)?;
    let value = rest
        .trim_start()
        .strip_prefix('=')
        .ok_or("a = is missing after the name")?;
    Ok(Line::Says(place, read_value(value.trim())?))
}

/// The names at the start, and what is after them.
fn names(text: &str) -> Result<(Place, &str), String> {
    let mut place = vec![];
    let mut rest = text;
    loop {
        let (name, after) = if rest.starts_with('"') {
            quoted(rest)?
        } else {
            let end = rest.find(|letter| !is_plain(letter)).unwrap_or(rest.len());
            (rest[..end].to_owned(), &rest[end..])
        };
        if name.is_empty() {
            return Err("a name is missing".into());
        }
        place.push(name);
        match after.strip_prefix('.') {
            Some(next) => rest = next,
            None => return Ok((place, after)),
        }
    }
}

/// Of a name that needs no marks around it.
fn is_plain(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || "_-".contains(letter)
}

fn read_value(written: &str) -> Result<Value, String> {
    if written.starts_with('"') {
        let (text, rest) = quoted(written)?;
        return match rest {
            "" => Ok(Value::Text(text)),
            _ => Err("only the end of the line can be after a text: a \" in it is \\\"".into()),
        };
    }
    let Some(mut rest) = written.strip_prefix('[') else {
        return match written {
            "" => Err("there is nothing after the =".into()),
            sign => Ok(Value::Sign(sign.to_owned())),
        };
    };
    let mut texts = vec![];
    loop {
        rest = rest.trim_start();
        if rest == "]" {
            return Ok(Value::Texts(texts));
        }
        let (text, after) = quoted(rest)?;
        texts.push(text);
        let after = after.trim_start();
        rest = after.strip_prefix(',').unwrap_or(after);
    }
}

/// What is between the marks at the start, and what is after them.
fn quoted(from: &str) -> Result<(String, &str), String> {
    let inside = from.strip_prefix('"').ok_or("a text needs a \" before it")?;
    let mut text = String::new();
    let mut letters = inside.char_indices();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '"' => return Ok((text, &inside[at + 1..])),
            '\\' => match letters.next() {
                Some((_, sign @ ('"' | '\\'))) => text.push(sign),
                _ => return Err("after a \\ there is only a \" or another \\".into()),
            },
            _ => text.push(letter),
        }
    }
    Err("the \" at the end of a text is missing".into())
}

/// As it is in a file.
pub(crate) fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `news."0.4.82"`.
pub(crate) fn shown(place: &[String]) -> String {
    let names = place.iter().map(|name| match name.chars().all(is_plain) {
        true => name.clone(),
        false => quote(name),
    });
    names.collect::<Vec<_>>().join(".")
}

impl Value {
    pub(crate) fn shown(&self) -> String {
        match self {
            Value::Text(text) => quote(text),
            Value::Texts(texts) => {
                let texts: Vec<_> = texts.iter().map(|text| quote(text)).collect();
                format!("[{}]", texts.join(", "))
            }
            Value::Sign(sign) => sign.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(place: &[&str], value: Value) -> Line {
        Line::Says(place.iter().map(|name| name.to_string()).collect(), value)
    }

    #[test]
    fn a_line_is_a_text_a_table_or_a_note() {
        for (line, read_as) in [
            ("", Line::Empty),
            ("# For a button.", Line::Note("For a button.".into())),
            ("[news.\"0.4.82\"]", Line::Table(vec!["news".into(), "0.4.82".into()])),
            (
                "screen.short = \"Say \\\"hi\\\" \\\\ # and = wait\"",
                says(&["screen", "short"], Value::Text("Say \"hi\" \\ # and = wait".into())),
            ),
            (
                "halves = [\"AM\", \"PM\"]",
                says(&["halves"], Value::Texts(vec!["AM".into(), "PM".into()])),
            ),
            ("date = 2026-12-25", says(&["date"], Value::Sign("2026-12-25".into()))),
        ] {
            assert_eq!(read(line), Ok(read_as), "{line}");
        }
    }

    #[test]
    fn what_is_written_wrong_is_said() {
        for line in [
            "stop",
            "= \"no name\"",
            "stop = ",
            "stop = \"no end",
            "stop = \"one\" \"two\"",
            "stop = \"a \\n in it\"",
            "[stop",
            "names = [\"one\"",
        ] {
            assert!(read(line).is_err(), "{line}");
        }
    }

    #[test]
    fn it_is_written_as_it_was_read() {
        for line in [
            "news.\"0.4.82\".better = \"Say \\\"hi\\\" \\\\ now\"",
            "halves = [\"AM\", \"PM\"]",
            "tried = true",
        ] {
            let Ok(Line::Says(place, value)) = read(line) else {
                panic!("{line} says nothing");
            };
            assert_eq!(format!("{} = {}", shown(&place), value.shown()), line);
        }
    }
}
