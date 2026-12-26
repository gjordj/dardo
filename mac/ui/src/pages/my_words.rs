//! The words of their own that it knows, such as names.

use dardo_app::View;
use dardo_language::texts;

use crate::own::Own;
use crate::page::{Page, bare, button, field, line};

pub fn page(view: &View, own: &Own) -> Page {
    let texts = &texts(view.shown_in).window;
    let typed = |text, own: &mut Own| own.new_word = text;
    let new = field(&own.new_word, texts.add_a_word, typed, |own| {
        let word = std::mem::take(&mut own.new_word);
        own.change(move |settings| settings.words.push(word));
    });
    let mut rows = vec![bare(new.named(texts.add_a_word)).loose()];
    // They see the new one come.
    rows.extend(view.settings.words.iter().rev().map(|word| {
        let gone = word.clone();
        let remove = button("✕", move |own| {
            let gone = gone.clone();
            own.change(move |settings| settings.words.retain(|word| *word != gone));
        });
        line(word).cut().with(remove.named(texts.remove(word)))
    }));
    Page(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::samples::with_words;

    const ADD: &str = "Add a word";

    #[test]
    fn a_word_comes_and_goes() {
        let view = with_words(&["STAGE", "Ada Byron"]);
        let mut own = Own::default();
        assert_eq!(page(&view, &own).words(), ["Ada Byron", "STAGE"]);
        page(&view, &own).write(ADD, "Supabase", &mut own);
        assert!(own.todo.is_empty(), "not before they press Return");
        page(&view, &own).enter(ADD, &mut own);
        assert_eq!(own.changed(&view.settings).words, ["STAGE", "Ada Byron", "Supabase"]);
        assert_eq!(own.new_word, "", "the next one can come");
        page(&view, &own).press("Remove STAGE", &mut own);
        assert_eq!(own.changed(&view.settings).words, ["Ada Byron"]);
    }
}
