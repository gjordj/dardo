//! The texts of every language, from the files in `brain/language/texts`. This reads them,
//! finds what is wrong in one, says what a language lacks, and writes them as Rust for
//! `dardo-language`. So a program has all of them in it and reads no file, and none has this
//! crate in it. What macOS shows of the app by itself goes into the package from here.

mod check;
mod file;
mod filling;
mod form;
mod gaps;
mod language;
mod line;
mod macos;
mod rust;

pub use file::Mistake;
pub use filling::Asked;
pub use language::{Language, Languages};
pub use macos::Localized;
pub use rust::rust;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;
    use std::{fs, io};

    use super::*;
    use crate::line::Value;

    fn folder() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../language/texts")
    }

    #[test]
    fn nothing_is_wrong_in_any_language() {
        let mistakes = Languages::read(&folder()).unwrap().check();
        let told: Vec<_> = mistakes.iter().map(Mistake::to_string).collect();
        assert!(told.is_empty(), "{}", told.join("\n"));
    }

    /// They are read here line by line, and every other program that knows TOML reads the same.
    #[test]
    fn every_file_is_toml() -> io::Result<()> {
        for language in Languages::read(&folder())?.all() {
            let written = fs::read_to_string(folder().join(format!("{}.toml", language.code)))?;
            let mut there = HashMap::new();
            take(&mut vec![], &toml::Value::Table(written.parse().unwrap()), &mut there);
            for said in language.file.said() {
                assert_eq!(
                    there.remove(&said.place).as_ref(),
                    Some(&said.value),
                    "{}: {:?}",
                    language.code,
                    said.place
                );
            }
            assert!(there.is_empty(), "{}: {there:?}", language.code);
        }
        Ok(())
    }

    fn take(place: &mut Vec<String>, value: &toml::Value, to: &mut HashMap<Vec<String>, Value>) {
        let value = match value {
            toml::Value::Table(table) => {
                for (name, value) in table {
                    place.push(name.clone());
                    take(place, value, to);
                    place.pop();
                }
                return;
            }
            toml::Value::String(text) => Value::Text(text.clone()),
            toml::Value::Array(texts) => Value::Texts(
                texts
                    .iter()
                    .map(|text| text.as_str().expect("a text").to_owned())
                    .collect(),
            ),
            other => Value::Sign(other.to_string()),
        };
        to.insert(place.clone(), value);
    }
}
