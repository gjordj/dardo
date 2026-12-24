//! One pure function for each page: what the app says and what only the
//! windows know, as rows.

use crate::page::{Row, label};

pub mod first_steps;
pub mod history;
pub mod how;
pub mod menu_box;
mod mute_keys;
pub mod my_words;
mod order;
pub mod settings;
mod tokens;
mod version;

/// Something else begins with the first of them.
fn apart(mut rows: Vec<Row>) -> Vec<Row> {
    if let Some(first) = rows.first_mut() {
        *first = first.clone().apart();
    }
    rows
}

/// The note is small, under the row that it is about.
fn with_a_note(row: Row, note: Option<String>) -> Vec<Row> {
    let note = note.map(|note| label(note).wrapped().close());
    [Some(row), note].into_iter().flatten().collect()
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|first| first.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}
