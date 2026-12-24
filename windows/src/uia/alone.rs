//! One element told alone, of whatever app: what a click would press, and what
//! has the keys. The brain asks the user before it presses "Delete", and nobody
//! lists the elements of a whole screen.

use dardo_console::privacy::{AxNode, dialog_text};

use super::{UiaElement, is_dialog, non_empty, role, to_ax};

/// How far out from what is at a place the one that takes a click there is: an
/// icon in a button, a text in a link.
const TAKES: usize = 4;
/// How far out from a control without a name the group that names it is.
const NAMES: usize = 12;
/// The window class of the desktop, which every window is in.
const DESKTOP_CLASS: &str = "#32769";

/// An element and all that it is in, from the inside out, as far as a password field.
pub trait Outwards {
    /// What each of them is, and no word of it: of a text in a password field
    /// that may be the password.
    fn kinds(&self) -> &[UiaElement];
    /// One of them with its names. `None`: it is gone.
    fn named(&self, nth: usize) -> Option<UiaElement>;
    /// The same with what is in it, as much of it as says what a dialog asks.
    fn whole(&self, nth: usize) -> Option<UiaElement>;
}

/// What a click on the first of them presses, and no word of what is written in
/// it. `None`: nothing there takes one, or nothing says what it is.
pub fn clicked(around: &dyn Outwards, start_time: &dyn Fn(u32) -> Option<u64>) -> Option<AxNode> {
    let kinds = around.kinds();
    let nth = password(kinds).or_else(|| takes_a_click(kinds))?;
    let node = tell(around, nth, start_time)?;
    let is_named = node.title.is_some() || node.label.is_some();
    (is_named || is_written_in(&kinds[nth])).then_some(node)
}

/// What has the keys, whatever it is. The first of them says that it has.
pub fn focused(around: &dyn Outwards, start_time: &dyn Fn(u32) -> Option<u64>) -> Option<AxNode> {
    tell(around, password(around.kinds()).unwrap_or(0), start_time)
}

/// Whatever is in a password field counts as that field.
fn password(kinds: &[UiaElement]) -> Option<usize> {
    kinds.iter().position(|kind| kind.is_password)
}

/// The nearest that is a control, or says that a click does something.
fn takes_a_click(kinds: &[UiaElement]) -> Option<usize> {
    let near = || kinds.iter().take(TAKES);
    let is_control = |kind: &UiaElement| match role(kind.control_type) {
        // A page is under everything on it. One to write in takes the caret.
        "document" => kind.patterns.value,
        "window" | "group" | "image" | "text" => false,
        _ => true,
    };
    let does_something = |kind: &UiaElement| {
        let does = kind.patterns;
        does.invoke || does.toggle || does.selection_item
    };
    let control = near().position(is_control);
    let inside = near().take(control.unwrap_or(TAKES)).position(does_something);
    match control.map(|nth| role(kinds[nth].control_type)) {
        // A row has buttons of its own in it. What is in any other is a part of it.
        Some("row" | "cell") | None => inside.or(control),
        Some(_) => control,
    }
}

fn is_written_in(kind: &UiaElement) -> bool {
    kind.is_password || matches!(role(kind.control_type), "field" | "combobox" | "document")
}

/// A text of many lines, as the one of Notepad. Its role is that of a page to read,
/// too, and the brain looks after every text whether such a page has taken it.
fn is_open(kind: &UiaElement) -> bool {
    role(kind.control_type) == "document" && kind.patterns.value
}

fn tell(around: &dyn Outwards, nth: usize, start_time: &dyn Fn(u32) -> Option<u64>) -> Option<AxNode> {
    let kinds = around.kinds();
    let mut node = to_ax(&around.named(nth)?, start_time);
    // That it is one is enough, and a picture waits to have it black: nobody asks
    // what is around it.
    if node.secure {
        return Some(node);
    }
    node.takes_text = is_open(&kinds[nth]).then_some(true);
    // The brain goes by every name that it is told.
    if node.label.is_none() {
        node.label = name_inside(around, nth).filter(|name| node.title.as_ref() != Some(name));
    }
    if node.title.is_none() && node.label.is_none() {
        node.label = name_around(around, nth);
    }
    // An "OK" means what the dialog around it asks. One that does not answer is
    // no reason to tell of the "OK" alone.
    for outer in (nth..kinds.len()).filter(|outer| is_dialog(&kinds[*outer])) {
        let dialog = to_ax(&around.whole(outer)?, start_time);
        let text = dialog_text(&dialog, dialog.owner?);
        if !text.is_empty() {
            node.in_dialog = Some(text);
            break;
        }
    }
    Some(node)
}

/// What the pointer is on says what a row or a button is about. Not of a field:
/// the text in one is what somebody wrote.
fn name_inside(around: &dyn Outwards, nth: usize) -> Option<String> {
    if is_written_in(&around.kinds()[nth]) {
        return None;
    }
    (0..nth).find_map(|inner| name_of(around, inner))
}

/// Of the nearest group with one. The title of a window or of a page says
/// nothing of what is in it.
fn name_around(around: &dyn Outwards, nth: usize) -> Option<String> {
    let kinds = around.kinds();
    let is_title = |outer: usize| {
        let next = kinds.get(outer + 1);
        matches!(role(kinds[outer].control_type), "window" | "document")
            || next.is_none_or(|next| next.class_name == DESKTOP_CLASS)
    };
    let mut groups = (nth + 1..kinds.len()).take(NAMES).take_while(|outer| !is_title(*outer));
    groups.find_map(|outer| name_of(around, outer))
}

fn name_of(around: &dyn Outwards, nth: usize) -> Option<String> {
    non_empty(&around.named(nth)?.name)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::super::control::*;
    use super::super::{DIALOG_CLASS, Patterns};
    use super::*;

    /// Two that are no more than a group to this program.
    const GROUP: i32 = 50026;
    const PANE: i32 = 50033;
    const APP: u32 = 10;

    fn some(control_type: i32, name: &str) -> UiaElement {
        UiaElement {
            control_type,
            name: name.into(),
            process_id: APP,
            is_enabled: true,
            ..UiaElement::default()
        }
    }

    fn pressable(of: UiaElement) -> UiaElement {
        UiaElement {
            patterns: Patterns {
                invoke: true,
                ..Patterns::default()
            },
            ..of
        }
    }

    fn password_field(name: &str) -> UiaElement {
        UiaElement {
            is_password: true,
            ..some(EDIT, name)
        }
    }

    fn dialog(title: &str, says: &str) -> UiaElement {
        UiaElement {
            class_name: DIALOG_CLASS.into(),
            children: vec![some(TEXT, says), some(BUTTON, "OK")],
            ..some(WINDOW, title)
        }
    }

    /// What an app shows, from the inside out. It tells what it was asked for.
    struct App {
        all: Vec<UiaElement>,
        kinds: Vec<UiaElement>,
        named: RefCell<Vec<usize>>,
        /// It does not say what is in anything.
        hangs: bool,
    }

    impl App {
        /// In a window.
        fn new(all: impl IntoIterator<Item = UiaElement>) -> App {
            App::on_the_desktop(all.into_iter().chain([some(WINDOW, "Delete it all")]))
        }

        fn on_the_desktop(all: impl IntoIterator<Item = UiaElement>) -> App {
            let desktop = UiaElement {
                class_name: DESKTOP_CLASS.into(),
                ..some(PANE, "Desktop 1")
            };
            let all: Vec<UiaElement> = all.into_iter().chain([desktop]).collect();
            let without_words = |of: &UiaElement| UiaElement {
                name: String::new(),
                help_text: String::new(),
                automation_id: String::new(),
                children: vec![],
                ..of.clone()
            };
            App {
                kinds: all.iter().map(without_words).collect(),
                all,
                named: RefCell::default(),
                hangs: false,
            }
        }

        fn clicked(&self) -> Option<AxNode> {
            clicked(self, &|pid| Some(pid.into()))
        }

        fn focused(&self) -> Option<AxNode> {
            focused(self, &|pid| Some(pid.into()))
        }
    }

    impl Outwards for App {
        fn kinds(&self) -> &[UiaElement] {
            &self.kinds
        }
        fn named(&self, nth: usize) -> Option<UiaElement> {
            self.named.borrow_mut().push(nth);
            Some(UiaElement {
                children: vec![],
                ..self.all[nth].clone()
            })
        }
        fn whole(&self, nth: usize) -> Option<UiaElement> {
            (!self.hangs).then(|| self.all[nth].clone())
        }
    }

    /// Its role and the first of its names.
    fn is(node: Option<AxNode>) -> Option<(String, String)> {
        node.map(|node| (node.role, node.title.or(node.label).unwrap_or_default()))
    }

    fn told(role: &str, name: &str) -> Option<(String, String)> {
        Some((role.into(), name.into()))
    }

    #[test]
    fn a_click_on_the_text_of_a_button_is_for_the_button() {
        let app = App::new([some(TEXT, "Send"), some(BUTTON, "Send the note")]);
        assert_eq!(is(app.clicked()), told("button", "Send the note"));
        for control in [HYPERLINK, TAB_ITEM, MENU_ITEM, LIST_ITEM, CHECK_BOX, EDIT, SLIDER] {
            let app = App::new([some(IMAGE, ""), some(GROUP, ""), some(control, "Trains")]);
            let clicked = app.clicked().expect("one that takes it");
            assert_eq!(clicked.title.as_deref(), Some("Trains"));
        }
    }

    #[test]
    fn what_no_click_is_for_is_told_by_nobody() {
        for nothing in [some(TEXT, "Delete"), some(IMAGE, "Delete"), some(PANE, "Delete")] {
            assert_eq!(App::new([nothing]).clicked(), None);
        }
        // A page is under all that is on it, and its title is not what is there.
        let page = some(DOCUMENT, "How to delete a note");
        assert_eq!(App::new([some(TEXT, "Notes"), page.clone()]).clicked(), None);
        let mut to_write_in = page;
        to_write_in.patterns.value = true;
        let app = App::new([some(TEXT, "Notes"), to_write_in]);
        assert_eq!(is(app.clicked()), told("document", "How to delete a note"));
        // Far out it is something else.
        let far = (0..TAKES).map(|_| some(GROUP, "")).chain([some(BUTTON, "Delete")]);
        assert_eq!(App::new(far).clicked(), None);
    }

    #[test]
    fn a_document_to_write_in_says_that_a_text_goes_into_it() {
        let to_read = some(DOCUMENT, "Text Editor");
        let mut to_write_in = to_read.clone();
        to_write_in.patterns.value = true;
        for (of, says) in [(to_write_in, Some(true)), (to_read, None), (some(EDIT, "To"), None)] {
            let node = App::new([of]).focused().expect("what has the keys");
            assert_eq!(node.takes_text, says, "{node:?}");
        }
    }

    #[test]
    fn what_says_that_a_click_does_something_takes_one() {
        let app = App::new([some(TEXT, "Delete"), pressable(some(GROUP, ""))]);
        let says_it = "the text in it says what it is";
        assert_eq!(is(app.clicked()), told("group", "Delete"), "{says_it}");
        // In a row it is not the row that is pressed.
        let delete = pressable(some(GROUP, "Delete"));
        let app = App::new([some(IMAGE, ""), delete.clone(), some(LIST_ITEM, "Bob: Trains")]);
        assert_eq!(is(app.clicked()), told("group", "Delete"));
        // In a button or a link it is. Both names are told: nobody knows which
        // of them says what it does.
        for control in [BUTTON, HYPERLINK, TAB_ITEM] {
            let app = App::new([delete.clone(), some(control, "Bob")]);
            let node = app.clicked().expect("the outer one");
            let names = [node.title.as_deref(), node.label.as_deref()];
            assert_eq!(names, [Some("Bob"), Some("Delete")]);
        }
    }

    #[test]
    fn what_is_in_a_password_field_is_that_field_and_no_word_of_it_is_asked_for() {
        let eye = pressable(some(BUTTON, "hunter2"));
        for inner in [some(TEXT, "hunter2"), eye] {
            let app = App::new([inner, password_field("Password"), some(GROUP, "Sign in")]);
            for node in [app.clicked(), app.focused()] {
                let node = node.expect("the field");
                assert!(node.secure && node.value.is_none(), "{node:?}");
                assert_eq!(node.title.as_deref(), Some("Password"));
                assert!(!format!("{node:?}").contains("hunter2"), "{node:?}");
            }
            assert!(!app.named.borrow().contains(&0), "asked for what is in it");
        }
    }

    /// Else the next picture would show what is written in it.
    #[test]
    fn a_password_field_is_told_whatever_is_around_it() {
        let around = [
            some(TEXT, "hunter2"),
            password_field(""),
            dialog("Sign in", "Who are you?"),
        ];
        let mut app = App::new(around);
        app.hangs = true;
        for node in [app.clicked(), app.focused()] {
            assert!(node.is_some_and(|node| node.secure));
        }
        assert_eq!(*app.named.borrow(), [1, 1], "asked for something else");
    }

    #[test]
    fn a_control_without_a_name_goes_by_what_is_nearest_to_it() {
        let icon = || some(IMAGE, "");
        let named = App::new([icon(), some(BUTTON, " "), some(GROUP, ""), some(GROUP, "Actions")]);
        assert_eq!(is(named.clicked()), told("button", "Actions"));
        // The window is called "Delete it all", and a page has a title too.
        assert_eq!(App::new([icon(), some(BUTTON, "")]).clicked(), None);
        let page = some(DOCUMENT, "How to delete a note");
        assert_eq!(App::new([some(BUTTON, ""), page]).clicked(), None);
        let calls_itself_a_pane = App::on_the_desktop([some(BUTTON, ""), some(PANE, "Delete it all")]);
        assert_eq!(calls_itself_a_pane.clicked(), None);
        // A number that an app gives it is no name.
        let numbered = UiaElement {
            automation_id: "3".into(),
            ..some(BUTTON, "")
        };
        assert_eq!(App::new([numbered]).clicked(), None);
        // Of a field it is enough that it is one, and what is written in it is
        // not its name.
        let field = App::new([some(TEXT, "Dear Bob"), some(EDIT, "")]);
        assert_eq!(is(field.clicked()), told("field", ""));
    }

    #[test]
    fn what_has_the_keys_is_told_whatever_it_is() {
        assert_eq!(is(App::new([some(EDIT, "To")]).focused()), told("field", "To"));
        let page = some(DOCUMENT, "News");
        assert_eq!(is(App::new([page]).focused()), told("document", "News"));
        assert_eq!(is(App::new([]).focused()), told("window", "Delete it all"));
        let nameless = App::new([some(BUTTON, "")]).focused();
        assert_eq!(is(nameless), told("button", ""));
    }

    #[test]
    fn an_ok_says_what_its_dialog_asks() {
        let ask = "Delete report? This cannot be undone.";
        let around = || [some(BUTTON, "OK"), dialog("Delete report?", "This cannot be undone.")];
        let app = App::new(around());
        for node in [app.clicked(), app.focused()] {
            assert_eq!(node.expect("the button").in_dialog.as_deref(), Some(ask));
        }
        // Return there presses its first button.
        let itself = App::new([dialog("Delete report?", "This cannot be undone.")]);
        let node = itself.focused().expect("the dialog");
        assert_eq!(node.in_dialog.as_deref(), Some(ask));
        // One that says nothing is in another one.
        let [ok, outer] = around();
        let silent = dialog("", "");
        let app = App::new([ok, silent, outer]);
        assert_eq!(app.clicked().expect("the button").in_dialog.as_deref(), Some(ask));
        // It is no OK to nothing when its dialog does not answer.
        let mut hangs = App::new(around());
        hangs.hangs = true;
        assert_eq!(hangs.clicked(), None);
        // An ordinary window asks nothing.
        let app = App::new([some(BUTTON, "OK")]);
        assert_eq!(app.clicked().expect("the button").in_dialog, None);
    }
}
