//! The one control on the screen, or else the one command in the closed menus, that has the name that somebody said,
//! all of it: "Save", and not "Save As". No model, and no guess: with none of that name, or with two, nobody here knows
//! which they mean.

use dardo_lines::Element;
use dardo_lines::buttons::{Kind, Name, plain};
use dardo_lines::way::titles;

use crate::matching::{BUTTON, CHECKBOX, LINK, MENU, TAB, TEXT, is_icon};

/// In a list they are clicked, too.
const ROW: &[&str] = &["AXCell", "AXRow", "cell", "row"];
/// "The Search button" is none of the others that `BUTTON` has.
const ONLY_BUTTON: &[&str] = &["AXButton", "AXMenuButton", "AXPopUpButton", "button"];
/// Over a window: whatever is behind them waits. A notice is a "dialog", and the window under it does not.
const COVERS: [&str; 3] = ["menu", "popover", "sheet"];

/// With all that it is called.
type Called<'a> = (&'a Element, Vec<String>);

/// `names`: every way to read what they said, the most literal one first.
pub fn one_named<'a>(names: &[Name], elements: &'a [Element]) -> Option<&'a Element> {
    let (name, found) = on_screen(names, elements, is_usable)?;
    let found = without_what_is_around(in_front(found, elements)?);
    only(&found).or_else(|| only(&of_kind(name.kind?, &found)))
}

/// Whether a control there has that name, be it one of several or one that cannot be used now. Then they mean that, and
/// no command of a menu.
pub fn is_named(names: &[Name], elements: &[Element]) -> bool {
    on_screen(names, elements, is_control).is_some()
}

/// The same among the switches, when it says how it stands. A page or a row of its name is not what they want on.
pub fn one_switch<'a>(names: &[Name], elements: &'a [Element]) -> Option<&'a Element> {
    let is_switch = |element: &Element| is_usable(element) && CHECKBOX.contains(&&*element.role);
    let (_, found) = on_screen(names, elements, is_switch)?;
    only(&in_front(found, elements)?).filter(|switch| switch.is_on().is_some())
}

/// The same among the `commands` of the closed menus. They go by their own name, and by that behind those of the menus
/// they are in: "PDF", "Export PDF", "File Export PDF". Nobody sees there which are dim, so they may mean one of those.
pub fn one_command<'a>(names: &[Name], commands: &'a [Element]) -> Option<&'a Element> {
    let is_for_menus = |name: &&Name| matches!(name.kind, None | Some(Kind::Menu));
    let names: Vec<Name> = names.iter().filter(is_for_menus).cloned().collect();
    let with_menus = |command: &'a Element| {
        let way = command.way();
        let titles = titles(&way);
        let names = (0..titles.len()).map(|first| plain(&titles[first..].join(" ")));
        (command, names.collect::<Vec<String>>())
    };
    let (_, found) = first_found(&names, &commands.iter().map(with_menus).collect::<Vec<_>>())?;
    only(&found).filter(|command| !command.is_disabled)
}

/// Those of a kind that go by all that is written on them. When there is none, those that have the name as the first of
/// the texts in them: a row says "Deliveries", and below that "12 Elm Street".
fn on_screen<'n, 'a>(
    names: &'n [Name],
    elements: &'a [Element],
    is_one: impl Fn(&Element) -> bool,
) -> Option<(&'n Name, Vec<&'a Element>)> {
    let called = |by: fn(&Element) -> Vec<String>| {
        let there = elements.iter().filter(|element| is_one(element));
        there.map(|element| (element, by(element))).collect::<Vec<_>>()
    };
    first_found(names, &called(written)).or_else(|| first_found(names, &called(first_text)))
}

/// What the first of these names finds that finds any. What is written there goes before what only means the same in
/// another language.
fn first_found<'n, 'a>(names: &'n [Name], there: &[Called<'a>]) -> Option<(&'n Name, Vec<&'a Element>)> {
    let called = |fits: &dyn Fn(&str) -> bool| -> Vec<&'a Element> {
        let has_it = there.iter().filter(|(_, names)| names.iter().any(|name| fits(name)));
        has_it.map(|(element, _)| *element).collect()
    };
    let by_name = names.iter().map(|name| (name, called(&|written| name.is(written))));
    let by_meaning = names.iter().map(|name| (name, called(&|written| name.means(written))));
    by_name.chain(by_meaning).find(|(_, found)| !found.is_empty())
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

fn is_control(element: &Element) -> bool {
    [BUTTON, TEXT, ROW].iter().any(|roles| roles.contains(&&*element.role))
}

fn is_usable(element: &Element) -> bool {
    let is_seen = element.area.w > 0 && element.area.h > 0;
    is_control(element) && is_seen && !element.is_disabled && !is_icon(element)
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

/// The app tells of it by itself. No name is cut: "Save, then close" is another one than "Save".
fn first_text(element: &Element) -> Vec<String> {
    let text = Some(plain(&element.first_text)).filter(|text| !text.is_empty());
    text.into_iter().collect()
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
    use std::slice;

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
    fn a_row_goes_by_the_first_text_in_it_when_nobody_has_the_whole_name() {
        let row = |first: &str, below: &str, x: i64| Element {
            first_text: first.into(),
            ..button(&format!("{first}, {below}"), x, 0)
        };
        let deliveries = [name("deliveries", English, None)];
        let rows = [
            row("Privacy", "Hidden profile", 0),
            row("Deliveries", "12 Elm Street", 50),
            row("Last order", "Deliveries", 100),
        ];
        assert_eq!(finds(&deliveries, &rows), Some(50));
        assert_eq!(
            finds(&[name("entregas", Spanish, None)], &rows),
            None,
            "no name of every app"
        );
        assert_eq!(
            finds(
                &[name("einstellungen", German, None)],
                &[row("Settings", "Version 2", 0)]
            ),
            Some(0)
        );
        // The whole name goes first, in whatever language it is.
        let screen = [row("Settings", "Version 2", 0), button("Ajustes", 50, 0)];
        assert_eq!(finds(&[name("settings", English, None)], &screen), Some(50));
        // One text is never cut.
        let screen = [button("Save, then close", 0, 0), button("Save As…", 50, 0)];
        assert_eq!(finds(&[name("save", English, None)], &screen), None);
        // Two of them are nobody's guess, and they mean no command of a menu.
        let twice = [rows[1].clone(), row("Deliveries", "3 Oak Road", 100)];
        assert!(one_named(&deliveries, &twice).is_none() && is_named(&deliveries, &twice));
        // What is open over them goes before them, as for any other.
        let sheet = over("sheet", button("Later", 100, 0));
        assert_eq!(finds(&deliveries, &[rows[1].clone(), sheet]), None);
    }

    #[test]
    fn a_control_that_cannot_be_used_has_its_name_all_the_same() {
        let save = [name("save", English, None)];
        let dim = Element {
            is_disabled: true,
            ..button("Save", 0, 0)
        };
        let twice = [button("Guardar", 0, 0), button("Sichern", 50, 0)];
        for screen in [&[dim][..], &twice] {
            assert!(one_named(&save, screen).is_none() && is_named(&save, screen));
        }
        let others = [
            button("Save As…", 0, 0),
            with("AXStaticText", button("Save", 50, 0)),
            // The menu bar has names as well, and no button.
            with("AXMenuBarItem", button("Save", 100, 0)),
        ];
        assert!(!is_named(&save, &others));
    }

    #[test]
    fn a_switch_is_found_when_it_says_how_it_stands() {
        let switch = |title: &str, x: i64, value: &str| Element {
            value: value.into(),
            ..with("AXCheckBox", button(title, x, 0))
        };
        let wifi = [name("wi fi", English, None)];
        let page = with("AXRow", button("Wi-Fi", 0, 0));
        let finds = |elements: &[Element]| one_switch(&wifi, elements).map(|switch| (switch.area.x, switch.is_on()));
        let bluetooth = switch("Bluetooth", 100, "0");
        assert_eq!(
            finds(&[page.clone(), switch("Wi-Fi", 50, "1"), bluetooth.clone()]),
            Some((50, Some(true)))
        );
        assert_eq!(finds(&[switch("WLAN", 50, "0")]), Some((50, Some(false))));
        for screen in [
            &[page, button("Wi-Fi", 50, 0)][..],
            // Some of it is on, or nobody knows.
            &[switch("Wi-Fi", 50, "2")],
            &[switch("Wi-Fi", 50, "")],
            &[switch("Wi-Fi", 50, "1"), switch("Wi-Fi", 100, "0")],
            &[switch("Wi-Fi", 50, "1"), over("sheet", bluetooth)],
        ] {
            assert_eq!(finds(screen), None, "{screen:?}");
        }
    }

    fn command(way: &str) -> Element {
        let (menus, title) = way.rsplit_once(" > ").unwrap();
        Element {
            role: "AXMenuItem".into(),
            title: title.into(),
            ancestor: menus.into(),
            ..Element::default()
        }
    }

    /// The way to the one command that they mean.
    fn chooses(names: &[Name], ways: &[&str]) -> Option<String> {
        let commands: Vec<Element> = ways.iter().map(|way| command(way)).collect();
        one_command(names, &commands).map(Element::way)
    }

    #[test]
    fn a_command_goes_by_its_name_and_by_those_of_its_menus() {
        let menus = [
            "Notes > Settings…",
            "File > New Note",
            "File > Export > PDF…",
            "File > Print…",
            "Edit > Find > Find…",
            "Edit > Delete",
            "Format > Font > Delete",
        ];
        for (said, language, kind, way) in [
            ("print", English, None, Some("File > Print…")),
            ("new note", English, None, Some("File > New Note")),
            ("pdf", English, None, Some("File > Export > PDF…")),
            ("export pdf", English, None, Some("File > Export > PDF…")),
            ("file export pdf", English, None, Some("File > Export > PDF…")),
            ("find", English, None, Some("Edit > Find > Find…")),
            ("imprimir", Spanish, None, Some("File > Print…")),
            ("einstellungen", German, Some(Kind::Menu), Some("Notes > Settings…")),
            // They mean what they see.
            ("print", English, Some(Kind::Button), None),
            // A menu is no command, half a name is none, and two of a name are nobody's guess.
            ("export", English, None, None),
            ("note", English, None, None),
            ("delete", English, None, None),
            ("edit delete", English, None, Some("Edit > Delete")),
        ] {
            let found = chooses(&[name(said, language, kind)], &menus);
            assert_eq!(found.as_deref(), way, "{said}");
        }
        // As it is written there goes first.
        let both = ["File > Close", "File > Cerrar"];
        let close = [name("cerrar", Spanish, None)];
        assert_eq!(chooses(&close, &both).as_deref(), Some("File > Cerrar"));
    }

    #[test]
    fn a_command_that_is_dim_may_be_the_one_they_mean() {
        let delete = [name("delete", English, None)];
        let dim = Element {
            is_disabled: true,
            ..command("Edit > Delete")
        };
        let other = command("Mailbox > Delete");
        assert!(one_command(&delete, slice::from_ref(&other)).is_some());
        assert_eq!(one_command(&delete, slice::from_ref(&dim)), None);
        assert_eq!(one_command(&delete, &[dim, other]), None);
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
