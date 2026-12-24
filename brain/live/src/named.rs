//! The one control on the screen that has the name that somebody said, all of it: "Save", and not "Save As". No model,
//! and no guess: with none of that name, or with two, nobody here knows which they mean.

use dardo_lines::Element;
use dardo_lines::buttons::{Kind, Name, plain};

use crate::matching::{BUTTON, CHECKBOX, LINK, MENU, TAB, TEXT, is_icon};

/// In a list they are clicked, too.
const ROW: &[&str] = &["AXCell", "AXRow", "cell", "row"];
/// "The Search button" is none of the others that `BUTTON` has.
const ONLY_BUTTON: &[&str] = &["AXButton", "AXMenuButton", "AXPopUpButton", "button"];
/// Over a window: whatever is behind them waits. A notice is a "dialog", and the window under it does not.
const COVERS: [&str; 3] = ["menu", "popover", "sheet"];

/// `names`: every way to read what they said, the most literal one first. What is written on the screen goes before
/// what only means the same in another language.
pub fn one_named<'a>(names: &[Name], elements: &'a [Element]) -> Option<&'a Element> {
    let usable = elements.iter().filter(|element| is_usable(element));
    let written: Vec<(&Element, Vec<String>)> = usable.map(|element| (element, written(element))).collect();
    let called = |fits: &dyn Fn(&str) -> bool| -> Vec<&'a Element> {
        let has_it = written.iter().filter(|(_, names)| names.iter().any(|name| fits(name)));
        has_it.map(|(element, _)| *element).collect()
    };
    let by_name = names.iter().map(|name| (name, called(&|written| name.is(written))));
    let by_meaning = names.iter().map(|name| (name, called(&|written| name.means(written))));
    let (name, found) = by_name.chain(by_meaning).find(|(_, found)| !found.is_empty())?;
    let found = without_what_is_around(in_front(found, elements)?);
    only(&found).or_else(|| only(&of_kind(name.kind?, &found)))
}

/// Whether both go by one name: what was found is still there.
pub fn is_still(found: &Element, there: &Element) -> bool {
    let names = written(there);
    written(found).iter().any(|name| names.contains(name))
}

fn only<'a>(found: &[&'a Element]) -> Option<&'a Element> {
    match found {
        [one] => Some(one),
        _ => None,
    }
}

fn is_usable(element: &Element) -> bool {
    let is_control = [BUTTON, TEXT, ROW].iter().any(|roles| roles.contains(&&*element.role));
    let is_seen = element.area.w > 0 && element.area.h > 0;
    is_control && is_seen && !element.is_disabled && !is_icon(element)
}

/// What can be read on it, or what its app calls it when there is nothing to read.
fn written(element: &Element) -> Vec<String> {
    let names = [&element.title, &element.label, &element.placeholder].map(|name| plain(name));
    let mut names: Vec<String> = names.into_iter().filter(|name| !name.is_empty()).collect();
    if names.is_empty() {
        names.extend(Some(plain(&element.help)).filter(|name| !name.is_empty()));
    }
    names
}

/// What is open over the app goes first. `None`: something is, and they are behind it.
fn in_front<'a>(found: Vec<&'a Element>, elements: &[Element]) -> Option<Vec<&'a Element>> {
    let (open, behind): (Vec<_>, Vec<_>) = found.into_iter().partition(|element| !element.layer.is_empty());
    let is_covered = elements.iter().any(|element| COVERS.contains(&&*element.layer));
    match open.is_empty() {
        false => Some(open),
        true => (!is_covered).then_some(behind),
    }
}

/// A link around a button of its name is that button, and so is the row that both are in.
fn without_what_is_around(mut found: Vec<&Element>) -> Vec<&Element> {
    found.sort_by_key(|element| element.area.w.saturating_mul(element.area.h));
    let mut inner: Vec<&Element> = vec![];
    for element in found {
        if !inner.iter().any(|one| element.area.contains(one.area.center())) {
            inner.push(element);
        }
    }
    inner
}

fn of_kind<'a>(kind: Kind, found: &[&'a Element]) -> Vec<&'a Element> {
    let roles: &[&[&str]] = match kind {
        Kind::Button => &[ONLY_BUTTON],
        Kind::Tab => &[TAB],
        Kind::Link => &[LINK],
        Kind::Box => &[CHECKBOX, TEXT],
        Kind::Menu => &[MENU],
    };
    let is_one = |element: &&&Element| roles.iter().any(|roles| roles.contains(&&*element.role));
    found.iter().filter(is_one).copied().collect()
}

#[cfg(test)]
mod tests {
    use dardo_lines::Area;
    use dardo_lines::buttons::Language::{self, English, German, Spanish};

    use super::*;
    use crate::testing::button;

    fn name(said: &str, language: Language, kind: Option<Kind>) -> Name {
        Name::new(said, language, kind).unwrap()
    }

    /// Where the one is that they mean, from the left.
    fn finds(names: &[Name], elements: &[Element]) -> Option<i64> {
        one_named(names, elements).map(|element| element.area.x)
    }

    fn with(role: &str, element: Element) -> Element {
        Element {
            role: role.into(),
            ..element
        }
    }

    fn over(layer: &str, element: Element) -> Element {
        Element {
            layer: layer.into(),
            ..element
        }
    }

    #[test]
    fn only_a_whole_name_counts() {
        let screen = [
            button("Save As…", 0, 0),
            button("Save", 50, 0),
            button("System Settings…", 100, 0),
            button("Don’t Save", 150, 0),
            Element {
                help: "Print (⌘P)".into(),
                ..button("", 200, 0)
            },
            // Its text is read already, and the rest is a hint.
            Element {
                help: "Undo".into(),
                ..button("Typing", 250, 0)
            },
            with("AXStaticText", button("Total", 300, 0)),
        ];
        for (said, x) in [
            ("save", Some(50)),
            ("save as", Some(0)),
            ("dont save", Some(150)),
            ("print", Some(200)),
            ("settings", None),
            ("undo", None),
            ("total", None),
        ] {
            assert_eq!(finds(&[name(said, English, None)], &screen), x, "{said}");
        }
    }

    #[test]
    fn what_is_written_there_goes_before_what_means_the_same() {
        let cancel = [name("cancelar", Spanish, None)];
        let screen = [button("Cancel", 0, 0), button("Cancelar", 50, 0)];
        assert_eq!(finds(&cancel, &screen), Some(50));
        assert_eq!(finds(&cancel, &screen[..1]), Some(0));
        assert_eq!(finds(&[name("abbrechen", German, None)], &screen), None, "both mean it");
        let names = [name("buy now", English, None), name("buy", English, None)];
        let screen = [button("Comprar ahora", 0, 0), button("Buy", 50, 0)];
        assert_eq!(finds(&names, &screen), Some(50));
        assert_eq!(
            finds(&names, &[button("Buy", 0, 0), button("Buy now", 50, 0)]),
            Some(50)
        );
    }

    #[test]
    fn two_of_a_name_are_nobody_s_guess() {
        let screen = [
            button("Search", 0, 0),
            with("AXTextField", button("", 50, 0)),
            button("Delete", 100, 0),
            button("Delete", 150, 0),
        ];
        let mut screen = screen.to_vec();
        screen[1].placeholder = "Search…".into();
        assert_eq!(finds(&[name("search", English, None)], &screen), None);
        assert_eq!(finds(&[name("search", English, Some(Kind::Button))], &screen), Some(0));
        assert_eq!(finds(&[name("search", English, Some(Kind::Box))], &screen), Some(50));
        assert_eq!(finds(&[name("search", English, Some(Kind::Tab))], &screen), None);
        assert_eq!(finds(&[name("delete", English, Some(Kind::Button))], &screen), None);
        // People call a link a button, and the only one is it.
        let link = [with("AXLink", button("Search", 0, 0))];
        assert_eq!(finds(&[name("search", English, Some(Kind::Button))], &link), Some(0));
        // One of them cannot be used.
        screen[2].is_disabled = true;
        assert_eq!(finds(&[name("delete", English, None)], &screen), Some(150));
    }

    #[test]
    fn one_in_another_is_the_same() {
        let around = |role: &str, w: i64, h: i64| {
            let area = Area { x: 0, y: 0, w, h };
            with(
                role,
                Element {
                    area,
                    ..button("Save", 0, 0)
                },
            )
        };
        let screen = [
            around("AXRow", 300, 40),
            around("AXLink", 60, 30),
            around("AXButton", 40, 20),
        ];
        let found = one_named(&[name("save", English, None)], &screen).unwrap();
        assert_eq!(found.role, "AXButton");
        assert_eq!(
            finds(
                &[name("save", English, None)],
                &[around("AXButton", 40, 20), around("AXLink", 40, 20)]
            ),
            Some(0)
        );
    }

    #[test]
    fn what_is_open_over_the_app_goes_first() {
        let save = [name("save", English, None)];
        let behind = button("Save", 0, 0);
        assert_eq!(
            finds(&save, &[behind.clone(), over("sheet", button("Save", 50, 0))]),
            Some(50)
        );
        for (layer, x) in [("sheet", None), ("menu", None), ("popover", None), ("dialog", Some(0))] {
            let screen = [behind.clone(), over(layer, button("Later", 50, 0))];
            assert_eq!(finds(&save, &screen), x, "{layer}");
        }
        let nowhere = Element {
            area: Area::default(),
            ..behind
        };
        assert_eq!(
            finds(&save, &[nowhere, with("AXMenuBarItem", button("Save", 0, 0))]),
            None
        );
    }

    #[test]
    fn what_was_found_is_there_until_something_else_is() {
        let save = button("Save…", 0, 0);
        let same = Element {
            title: String::new(),
            label: "save".into(),
            ..save.clone()
        };
        assert!(is_still(&save, &same));
        assert!(!is_still(&save, &button("Delete", 0, 0)) && !is_still(&save, &button("", 0, 0)));
    }
}
