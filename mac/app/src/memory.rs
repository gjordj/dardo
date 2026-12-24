//! What the app knows of the user from before: short, in a file of theirs, and only
//! while they want it.

use std::fs;
use std::io;
use std::path::Path;

use dardo_kernel::private;
use dardo_kernel::redact::names_a_secret;
use serde::{Deserialize, Serialize};

const TASKS: usize = 12;
const MAX_CHARS: usize = 200;
/// Of all the tasks together.
const MAX_CONTEXT: usize = 1500;

/// An older app wrote when, too.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    text: String,
}

/// Of each kind the newest stands first.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    tasks: Vec<Entry>,
    /// What they told it to remember for good. Before that could be said in any words,
    /// these were what they prefer.
    #[serde(rename = "preferences")]
    kept: Vec<Entry>,
}

impl Memory {
    pub fn load(file: &Path) -> Memory {
        serde_json::from_slice(&fs::read(file).unwrap_or_default()).unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        private::replace(file, &serde_json::to_vec_pretty(self)?)
    }

    /// The user asked for something. What was asked again is the newest again.
    pub fn remember(&mut self, task: &str) {
        let Some(text) = clean(task) else { return };
        self.tasks
            .retain(|entry| entry.text.to_lowercase() != text.to_lowercase());
        self.tasks.insert(0, Entry { text });
        self.tasks.truncate(TASKS);
    }

    /// What they told it to remember, the newest last.
    pub fn kept(&self) -> Vec<String> {
        self.kept.iter().rev().map(|entry| entry.text.clone()).collect()
    }

    /// All of that, as the brain has it now.
    pub fn keep(&mut self, all: Vec<String>) {
        self.kept = all.into_iter().rev().map(|text| Entry { text }).collect();
    }

    /// What they asked for lately, for the model that plans. Empty when it is nothing.
    pub fn context(&self) -> String {
        if self.tasks.is_empty() {
            return String::new();
        }
        let tasks: Vec<&str> = self.tasks.iter().map(|entry| entry.text.as_str()).collect();
        let all = format!("Recent tasks (newest first): {}", tasks.join(" | "));
        all.chars().take(MAX_CONTEXT).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.kept.is_empty()
    }
}

/// One line without anything that may be a key or a password.
fn clean(text: &str) -> Option<String> {
    if names_a_secret(text) {
        return None;
    }
    let words: Vec<&str> = text.split_whitespace().filter(|word| !may_be_a_key(word)).collect();
    let line: String = words.join(" ").chars().take(MAX_CHARS).collect();
    (!line.is_empty()).then_some(line)
}

fn may_be_a_key(word: &str) -> bool {
    let word = word.trim_matches(|c: char| c.is_ascii_punctuation());
    word.chars().count() >= 20
        && word.chars().all(|c| c.is_alphanumeric() || "-_./+=".contains(c))
        && word.chars().any(char::is_numeric)
        && word.chars().any(char::is_alphabetic)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(said: &[&str]) -> Memory {
        let mut memory = Memory::default();
        said.iter().for_each(|text| memory.remember(text));
        memory
    }

    #[test]
    fn the_model_hears_what_they_asked_for() {
        assert_eq!(after(&[]).context(), "");
        let memory = after(&["open  Notes\n", "read the mail", "open notes"]);
        assert_eq!(
            memory.context(),
            "Recent tasks (newest first): open notes | read the mail"
        );
    }

    #[test]
    fn what_they_told_it_to_remember_is_kept_as_it_is() {
        let mut memory = after(&["open Notes"]);
        assert_eq!(memory.kept(), [""; 0]);
        let all = ["I take the train", "My station is Riverside"].map(String::from);
        memory.keep(all.clone().into());
        assert_eq!(memory.kept(), all);
        assert_eq!(memory.context(), "Recent tasks (newest first): open Notes");
        memory.keep(vec![]);
        assert_eq!(memory, after(&["open Notes"]));
        memory = Memory::default();
        memory.keep(all.into());
        assert!(!memory.is_empty() && memory.context().is_empty());
    }

    #[test]
    fn little_is_kept() {
        let long = "é".repeat(300);
        let many: Vec<String> = (0..30).map(|n| format!("open {n} {long}")).collect();
        let memory = after(&many.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(memory.tasks.len(), TASKS);
        assert!(memory.tasks[0].text.starts_with("open 29 "));
        assert_eq!(memory.tasks[0].text.chars().count(), MAX_CHARS);
        assert_eq!(memory.context().chars().count(), MAX_CONTEXT);
    }

    #[test]
    fn keys_and_passwords_are_not() {
        for said in [
            "my Password is hunter2",
            "remember the API key",
            "recuerda que mi contraseña es hunter2",
            "acuérdate de que el pin es 1234",
            "a partir de ahora la clave es hunter2",
            "la CLAVE del wifi es hunter2",
            "el código es 123456",
            "mein Passwort ist hunter2",
            "my pin is 1234",
        ] {
            assert_eq!(after(&[said]), Memory::default(), "{said}");
        }
        assert_ne!(after(&["pinta el panel de Opinión"]), Memory::default());
        let key = ["abcdef", "ghijkl", "0123456789"].concat();
        let memory = after(&[
            &format!("use \"{key}\" for the build"),
            "see https://example.com/a/long/path",
        ]);
        assert_eq!(
            memory.context(),
            "Recent tasks (newest first): see https://example.com/a/long/path | use for the build"
        );
        assert_eq!(after(&[&key]), Memory::default());
    }

    #[test]
    fn comes_back_also_from_an_older_app() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("memory.json");
        let mut memory = after(&["open Notes"]);
        memory.keep(vec!["I use Safari".into(), "I use Arc".into()]);
        memory.save(&file).unwrap();
        assert_eq!(Memory::load(&file), memory);
        let older = r#"{"version": 1, "tasks": [{"text": "open Notes", "at": "2026-12-20T10:00:00Z"}],
            "preferences": [{"text": "I use Arc", "at": "2026-12-20T10:00:00Z"}, {"text": "I use Safari"}]}"#;
        fs::write(&file, older).unwrap();
        assert_eq!(Memory::load(&file), memory);
        fs::write(&file, "{half").unwrap();
        assert_eq!(Memory::load(&file), Memory::default());
    }
}
