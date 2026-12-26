//! What one can say to it, and what comes of that.

use dardo_app::{TalkKey, View, Wish};
use dardo_language::learn::{How, Thing};
use dardo_language::texts;
use dardo_text::unicode::lower_without_marks;

use crate::own::Own;
use crate::page::{Page, Phrase, Row, heading, label, phrase};

/// A card for each group that has something of what they look for: the field for that
/// is beside the title.
pub fn page(view: &View, own: &Own) -> Page {
    let texts = &texts(view.shown_in).learn;
    let mut rows = vec![];
    for (title, things) in texts.found(&own.say, lower_without_marks) {
        rows.push(heading(title));
        rows.extend(things.into_iter().map(|thing| Row::from(line_of(thing, view))));
    }
    if rows.is_empty() {
        rows.push(label(texts.none_found).loose());
    }
    Page(rows)
}

/// With a button that asks for it, where these words alone do it.
pub(super) fn line_of(thing: &'static Thing, view: &View) -> Phrase {
    let all = texts(view.shown_in);
    let texts = &all.learn;
    let says = match (thing.how, view.settings.talk_key()) {
        (How::Tried | How::Needs(_), _) => thing.quoted(&all.writing),
        (How::Mutes, TalkKey::Keys(theirs)) => theirs.shown(&all.keys.names),
        _ => thing.says.to_owned(),
    };
    let line = phrase(says, thing.does);
    match thing.how {
        How::Tried => line.tried(texts.try_it, move |own| own.wish(Wish::Ask(thing.says.into()))),
        How::Needs(first) => line.needing(first),
        How::Mutes | How::Pressed | How::Always => line,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use dardo_app::Shortcut;
    use dardo_language::Written;

    use super::*;
    use crate::page::{Kind, Near};
    use crate::testing::samples;

    pub fn in_language(language: Written) -> View {
        View {
            shown_in: Some(language),
            ..View::default()
        }
    }

    pub fn lines(page: &Page) -> Vec<&Phrase> {
        let controls = page.0.iter().flat_map(|row| &row.controls);
        let lines = controls.filter_map(|control| match &control.kind {
            Kind::Phrase(line) => Some(line),
            _ => None,
        });
        lines.collect()
    }

    pub fn in_spanish() -> View {
        in_language(Written::of("es").unwrap())
    }

    fn found(search: &str, view: &View) -> Vec<String> {
        let own = Own {
            say: search.into(),
            ..Own::default()
        };
        let page = page(view, &own);
        let says = lines(&page).into_iter().map(|line| line.says.clone());
        says.collect()
    }

    #[test]
    fn all_that_one_can_say_is_there_in_groups() {
        for language in Written::all() {
            let page = page(&in_language(language), &Own::default());
            let groups = language.texts().learn.groups;
            let titles: Vec<_> = groups.iter().map(|group| group.title).collect();
            assert_eq!(page.words(), titles);
            let things: usize = groups.iter().map(|group| group.things.len()).sum();
            assert_eq!(lines(&page).len(), things);
            assert_eq!(page.0.len(), titles.len() + things);
        }
    }

    #[test]
    fn a_search_finds_words_in_either_language_and_without_their_accents() {
        let nothing: [&str; 0] = [];
        let (english, spanish) = (in_language(Written::ENGLISH), in_spanish());
        assert_eq!(found("PESTAÑA siguiente", &spanish), ["«Siguiente pestaña»"]);
        assert_eq!(found("pestana siguiente", &english), ["“Next tab”"]);
        assert_eq!(found("next tab", &spanish), ["«Siguiente pestaña»"]);
        assert_eq!(found("a trombone", &english), nothing);
        let own = Own {
            say: "a trombone".into(),
            ..Own::default()
        };
        let none = page(&spanish, &own);
        assert_eq!(none.words(), ["No hay nada con esas palabras"]);
    }

    #[test]
    fn what_can_be_tried_is_asked_for_in_these_words() {
        for language in Written::all() {
            let (page, texts) = (page(&in_language(language), &Own::default()), language.texts());
            let things = texts.learn.groups.iter().flat_map(|group| group.things);
            let mut tried = things.filter(|thing| thing.how == How::Tried);
            for line in lines(&page) {
                let Near::Button(title, press) = &line.near else {
                    continue;
                };
                assert_eq!(title, texts.learn.try_it);
                let mut own = Own::default();
                press.run((), &mut own);
                let wishes = own.wishes();
                let [Wish::Ask(words)] = &wishes[..] else {
                    panic!("{} asks for nothing", line.says);
                };
                let thing = tried.next().unwrap();
                assert_eq!(
                    (words.as_str(), &line.says),
                    (thing.says, &thing.quoted(&texts.writing))
                );
            }
            assert_eq!(tried.next(), None);
        }
    }

    #[test]
    fn who_has_chosen_keys_to_mute_it_reads_these() {
        let says = |view: &View| {
            let page = page(view, &Own::default());
            let first = lines(&page).into_iter().find(|line| line.says.contains("Control"));
            first.map(|line| line.says.clone())
        };
        let view = in_spanish();
        assert_eq!(says(&view).as_deref(), Some("Control dos veces"));
        let keys: Shortcut = "control+option+m".parse().unwrap();
        let theirs = samples::with(view, |settings| settings.talk = Some(keys));
        assert_eq!(says(&theirs), None);
        let page = page(&theirs, &Own::default());
        assert!(lines(&page).iter().any(|line| line.says == "⌃⌥M"));
    }
}
