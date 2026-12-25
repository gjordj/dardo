//! One pure function for each page: what the app says and what only the
//! windows know, as rows.

use dardo_text::text::capital;

use crate::page::{Row, label};

pub mod before_it_acts;
pub mod first_steps;
pub mod general;
pub mod history;
pub mod how;
pub mod limits;
pub mod menu_box;
mod mute_keys;
pub mod my_words;
pub mod news;
mod order;
pub mod privacy;
pub mod say;
pub mod shortcuts;
mod tokens;
pub mod version;

/// Something else begins with the first of them.
fn apart(mut rows: Vec<Row>) -> Vec<Row> {
    if let Some(first) = rows.first_mut() {
        *first = first.clone().apart();
    }
    rows
}

/// The note is small, under the row that it is about.
fn with_a_note(row: Row, note: Option<String>) -> Vec<Row> {
    let note = note.map(|note| {
        let note = label(note).wrapped().close();
        if row.sign.is_some() { note.under() } else { note }
    });
    [Some(row), note].into_iter().flatten().collect()
}
