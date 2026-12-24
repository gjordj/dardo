//! What they asked for lately, by day, and all there is to know of one.

use dardo_app::{View, Wish, words};
use dardo_language::texts;
use dardo_protocol::brain::Order;

use super::order::{line_of, page_of};
use crate::own::Own;
use crate::page::{Control, Page, Row, bare, button, label, search};
use crate::shown::{Body, Window};

/// The page, with this one on it.
pub fn open_at(at: f64, own: &mut Own) {
    own.search.clear();
    own.open(Window::History);
    own.order = Some(at);
}

/// All of them, or the one that they have clicked in its place.
pub fn body(view: &View, own: &Own) -> Body {
    match chosen(view, own) {
        Some(order) => Body::Page(page_of(order, &own.clock)),
        None => Body::Long {
            name: texts(view.shown_in).window.you_asked_for,
            rows: orders(view, own),
            under: forget(view, own),
        },
    }
}

/// At the other end of its title: what they look for, or the way back to all of them.
pub fn beside(view: &View, own: &Own) -> Control {
    let texts = &texts(view.shown_in).window;
    if chosen(view, own).is_some() {
        return button(texts.back, |own| own.order = None);
    }
    let typed = |text, own: &mut Own| own.search = text;
    search(&own.search, texts.search, typed).named(texts.search_history)
}

fn chosen<'a>(view: &'a View, own: &Own) -> Option<&'a Order> {
    view.orders.iter().find(|order| Some(order.at) == own.order)
}

fn orders(view: &View, own: &Own) -> Page {
    let texts = &texts(view.shown_in).window;
    let mut rows: Vec<Row> = vec![];
    let mut last = None;
    for order in found(view, own) {
        let (at, day) = (order.at, own.clock.day_name(order.at));
        if last.as_ref() != Some(&day) {
            rows.push(label(&day));
            last = Some(day);
        }
        let row = line_of(order, own.clock.time(at), view.shown_in).close();
        rows.push(row.opens(move |own| own.order = Some(at)));
    }
    if rows.is_empty() {
        let none = match own.search.trim().is_empty() {
            true => texts.nothing_yet,
            false => texts.none_found,
        };
        rows.push(label(none));
    }
    Page(rows)
}

fn found<'a>(view: &'a View, own: &Own) -> impl Iterator<Item = &'a Order> {
    let (search, reads) = (own.search.trim().to_lowercase(), view.shown_in);
    view.orders
        .iter()
        .filter(move |order| words::asked(order, reads).to_lowercase().contains(&search))
}

/// Under the list, while anything is kept. It asks once, in its own place.
fn forget(view: &View, own: &Own) -> Page {
    let texts = &texts(view.shown_in).window;
    if !view.keeps_anything() {
        return Page::default();
    }
    if !own.forgets {
        let all = label(texts.delete_all).loose();
        return Page::from([all.opens(|own| own.forgets = true)]);
    }
    let cancel = button(texts.cancel, |own| own.forgets = false);
    let delete = button(texts.delete, |own| {
        own.forgets = false;
        own.wish(Wish::Forget);
    });
    let asks = label(texts.deletes_all).wrapped();
    Page::from([asks.loose(), bare(cancel).with(delete).loose()])
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_protocol::brain::End;

    use super::*;
    use crate::own::Todo;
    use crate::testing::samples::{self, NOW};

    const DAY: f64 = 86_400.0;
    const SEARCH: &str = "Search your history";

    fn view(orders: Vec<Order>) -> View {
        View {
            orders: Arc::new(orders),
            ..View::default()
        }
    }

    fn done(said: &str, at: f64) -> Order {
        samples::order(said, at, End::Done)
    }

    fn own() -> Own {
        let mut own = Own::default();
        own.clock.now = NOW;
        own
    }

    fn looking_for(search: &str) -> Own {
        Own {
            search: search.into(),
            ..own()
        }
    }

    /// What the page of one of them begins with. `None`: they see all of them.
    fn seen(view: &View, own: &Own) -> Option<String> {
        match body(view, own) {
            Body::Page(page) => Some(page.words()[0].to_owned()),
            Body::Long { .. } => None,
        }
    }

    fn beside(view: &View, own: &Own) -> Page {
        Page::from([bare(super::beside(view, own))])
    }

    #[test]
    fn they_are_there_by_day() {
        let view = view(vec![
            done("Book the dentist", NOW - 5.0),
            done("Rename the photos", NOW - 60.0),
            done("Mute the notifications", NOW - DAY),
            done("Find a train", NOW - 8.0 * DAY),
            done("Read the mail", NOW - 9.0 * DAY),
        ]);
        assert_eq!(
            orders(&view, &own()).words(),
            [
                "Today",
                "Book the dentist",
                "15:03",
                "Rename the photos",
                "15:03",
                "Yesterday",
                "Mute the notifications",
                "15:04",
                "14 Dec",
                "Find a train",
                "15:04",
                "13 Dec",
                "Read the mail",
                "15:04",
            ]
        );
    }

    #[test]
    fn one_comes_in_the_place_of_all_of_them_and_goes_again() {
        let mut own = own();
        let view = view(vec![
            done("Book the dentist", NOW - 60.0),
            done("Find a train", NOW - 120.0),
        ]);
        assert_eq!(seen(&view, &own), None, "until they click one");
        assert!(beside(&view, &own).has(SEARCH));
        orders(&view, &own).open("Find a train", &mut own);
        assert_eq!(seen(&view, &own).as_deref(), Some("Find a train"));
        let back = beside(&view, &own);
        assert!(!back.has(SEARCH));
        back.press("Back", &mut own);
        assert_eq!(seen(&view, &own), None);
        assert!(own.todo.is_empty(), "all of this is one page");
    }

    #[test]
    fn a_click_elsewhere_opens_the_page_at_one_or_at_all_of_them() {
        let view = view(vec![done("Book the dentist", NOW - 60.0)]);
        let mut own = looking_for("a train");
        open_at(NOW - 60.0, &mut own);
        assert_eq!(seen(&view, &own).as_deref(), Some("Book the dentist"));
        assert_eq!(own.search, "", "it is there when they go back");
        own.open(Window::History);
        assert_eq!(seen(&view, &own), None);
        let opens = |todo: &Todo| matches!(todo, Todo::Open(Window::History));
        assert!(own.todo.len() == 2 && own.todo.iter().all(opens));
    }

    #[test]
    fn a_search_leaves_those_that_have_the_words() {
        let view = view(vec![done("Shopping", NOW - 60.0), done("Draft\nnotes", NOW - 120.0)]);
        let found = |search: &str| orders(&view, &looking_for(search)).words().len();
        assert_eq!((found("  draft NOTES\n"), found("\t \n")), (3, 5));
        let theirs = samples::asked_by("Claude Code", done("Draft notes", NOW));
        let theirs = orders(&self::view(vec![theirs]), &looking_for("claude"));
        assert!(theirs.words()[1].starts_with("Claude Code: "));
        for (view, search, says) in [
            (&view, "draft  notes", "Nothing has these words"),
            (&View::default(), "", "Nothing yet"),
        ] {
            assert_eq!(orders(view, &looking_for(search)).words(), [says]);
        }
        let mut own = own();
        beside(&view, &own).write(SEARCH, "notes", &mut own);
        assert_eq!(own.search, "notes");
    }

    #[test]
    fn all_of_it_is_deleted_after_one_question() {
        let mut own = own();
        let nothing = View::default();
        assert!(forget(&nothing, &own).0.is_empty());
        let recorded = samples::with(nothing, |settings| settings.record = true);
        assert_eq!(forget(&recorded, &own).words(), ["Delete all"], "what they asked for");
        let view = view(vec![done("Shopping", NOW - 60.0)]);
        forget(&view, &own).open("Delete all", &mut own);
        let asks = "Delete the history, its memory and all recordings?";
        assert_eq!(forget(&view, &own).words(), [asks], "that is more than the list");
        forget(&view, &own).press("Cancel", &mut own);
        assert_eq!(forget(&view, &own).words(), ["Delete all"]);
        assert!(own.todo.is_empty());
        own.forgets = true;
        forget(&view, &own).press("Delete", &mut own);
        assert!(matches!(own.wishes()[..], [Wish::Forget]));
        assert!(!own.forgets);
        own.forgets = true;
        own.turn_away();
        assert_eq!(forget(&view, &own).words(), ["Delete all"], "they closed it");
    }
}
