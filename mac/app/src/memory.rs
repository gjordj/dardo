//! What the app knows of the user from before: short, in a file of theirs, and only
//! while they want it.

use std::fs;
use std::io;
use std::path::Path;

use dardo_data::counted;
use dardo_kernel::private;
use dardo_kernel::redact::{names_a_secret, without_all_numbers, without_codes};
use serde::{Deserialize, Serialize};

const TASKS: usize = 12;
const MAX_CHARS: usize = 200;
/// Of all the tasks and notes together.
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
    /// What an older app noted by itself when somebody began with "remember" or "never".
    /// "To send the invoice to Ana" can be among it, so nobody goes by these: they are
    /// read as the tasks are, and no new ones come.
    #[serde(rename = "preferences", skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Entry>,
    /// What they told it to remember for good. Under a name that the older app does not
    /// know: it would put its notes among these.
    #[serde(rename = "remembered")]
    kept: Vec<Entry>,
}

impl Memory {
    pub fn load(file: &Path) -> Memory {
        let mut memory: Memory = serde_json::from_slice(&fs::read(file).unwrap_or_default()).unwrap_or_default();
        // An older app kept numbers of cards, and codes.
        let may_stay = |entry: &Entry| clean(&entry.text).is_some();
        memory.tasks.retain(may_stay);
        memory.notes.retain(may_stay);
        memory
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

    /// Something that they asked for is over, and this is what may be kept of its words. What went into a field that
    /// hides it is not in them, and nobody knew that when it began. The answer is whether that was here.
    pub fn is_over(&mut self, said: &str) -> bool {
        let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
        let holds_more = |entry: &Entry| {
            let without = without_all_numbers(&entry.text);
            // A long one is cut off here.
            without != entry.text && said.starts_with(&without) || said == counted(&entry.text)
        };
        let before = self.tasks.len();
        self.tasks.retain(|entry| !holds_more(entry));
        self.tasks.len() != before
    }

    /// What they told it to remember, the newest last.
    pub fn kept(&self) -> Vec<String> {
        self.kept.iter().rev().map(|entry| entry.text.clone()).collect()
    }

    /// All of that, as the brain has it now. When nothing is left of it, they have
    /// forgotten what they told the older app as well.
    pub fn keep(&mut self, all: Vec<String>) {
        if all.is_empty() {
            self.notes.clear();
        }
        self.kept = all.into_iter().rev().map(|text| Entry { text }).collect();
    }

    /// What they asked for lately, and the notes, for the model that plans. Empty when it
    /// is nothing.
    pub fn context(&self) -> String {
        let kinds = [
            ("Stated preferences: ", &self.notes),
            ("Recent tasks (newest first): ", &self.tasks),
        ];
        let lines = kinds.into_iter().filter(|(_, entries)| !entries.is_empty());
        let lines = lines.map(|(title, entries)| {
            let texts: Vec<&str> = entries.iter().map(|entry| entry.text.as_str()).collect();
            format!("{title}{}", texts.join(" | "))
        });
        let all = lines.collect::<Vec<_>>().join("\n");
        all.chars().take(MAX_CONTEXT).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.notes.is_empty() && self.kept.is_empty()
    }
}

/// One line without anything that may be a key or a password. Of a card or a code nothing is left.
fn clean(text: &str) -> Option<String> {
    if names_a_secret(text) || without_codes(text) != text {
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
            "my card is 4242 4242 4242 4242",
            "paga con la 4242424242424242",
            "its cvv is 123",
            "the code they sent is 482913",
        ] {
            assert_eq!(after(&[said]), Memory::default(), "{said}");
        }
        for said in [
            "pinta el panel de Opinión",
            "Dile a Claude Code que mire el PR 1234",
            "ejecuta el código de la línea 120",
        ] {
            assert_ne!(after(&[said]), Memory::default(), "{said}");
        }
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

    /// They called it neither a password nor a code, and only its field did.
    #[test]
    fn what_went_into_a_field_that_hides_it_is_forgotten() {
        let long = format!("type 482913 there {}", "and then go on ".repeat(20));
        let hidden = long.replace("482913", "•••");
        for (asked, over) in [
            ("type  482913 there", "type ••• there"),
            ("log me in with hunter2", "(22 letters)"),
            (long.as_str(), hidden.as_str()),
        ] {
            let mut memory = after(&["open Notes 2026", asked]);
            assert!(memory.is_over(over), "{asked}");
            assert_eq!(memory, after(&["open Notes 2026"]), "{asked}");
            assert!(!memory.is_over(over), "{asked}");
        }
        let mut memory = after(&["open Notes 2026"]);
        assert!(!memory.is_over("open Notes 2026") && !memory.is_empty());
    }

    #[test]
    fn comes_back() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("memory.json");
        let mut memory = after(&["open Notes"]);
        memory.keep(vec!["I use Safari".into(), "I use Arc".into()]);
        memory.save(&file).unwrap();
        assert_eq!(Memory::load(&file), memory);
        fs::write(&file, "{half").unwrap();
        assert_eq!(Memory::load(&file), Memory::default());
    }

    #[test]
    fn a_number_that_an_older_app_kept_does_not_come_back() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("memory.json");
        let older = r#"{"tasks": [{"text": "my card is 4242 4242 4242 4242"}, {"text": "open Notes"}],
            "preferences": [{"text": "the code they sent is 482913"}, {"text": "I use Arc"}]}"#;
        fs::write(&file, older).unwrap();
        assert_eq!(
            Memory::load(&file).context(),
            "Stated preferences: I use Arc\nRecent tasks (newest first): open Notes"
        );
    }

    /// It noted what was to be done as well, and cut off how that began.
    #[test]
    fn nobody_goes_by_what_an_older_app_noted() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("memory.json");
        let older = r#"{"version": 1, "tasks": [{"text": "open Notes", "at": "2026-12-20T10:00:00Z"}],
            "preferences": [{"text": "to send the invoice to Ana", "at": "2026-12-20T10:00:00Z"}, {"text": "I use Arc"}]}"#;
        fs::write(&file, older).unwrap();
        let mut memory = Memory::load(&file);
        assert_eq!(memory.kept(), [""; 0]);
        let context = "Stated preferences: to send the invoice to Ana | I use Arc\n\
                       Recent tasks (newest first): open Notes";
        assert_eq!(memory.context(), context);
        memory.keep(vec!["I walk".into()]);
        memory.save(&file).unwrap();
        assert_eq!(
            (Memory::load(&file).context().as_str(), &memory),
            (context, &Memory::load(&file))
        );
        // When they go back to it, it does not count this among its notes.
        let file: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert!(!file["preferences"].to_string().contains("I walk"), "{file}");
        // They have all of it forgotten.
        memory.keep(vec![]);
        assert_eq!(memory, after(&["open Notes"]));
        let only_notes: Memory = serde_json::from_str(r#"{"preferences": [{"text": "I use Arc"}]}"#).unwrap();
        assert!(!only_notes.is_empty() && only_notes.context() == "Stated preferences: I use Arc");
    }
}
