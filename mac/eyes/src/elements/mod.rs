//! What accessibility lists in a picture: a numbered table of an app for the
//! agent to act on, a search, and what has the keys. The apps are asked and may
//! hang: call these from a thread that can wait.

mod context;
mod icons;
mod on_top;
mod open;
mod takes_text;
mod under;
mod walk;

use std::time::Duration;
use std::{process, thread};

use dardo_lines::closed::is_closed_app;
use dardo_lines::itself;
use dardo_protocol::brain::{AxElement, AxFocus, Hidden};
use dardo_system::{Desk, Facts, Handle, Mapping, Rect};

use self::context::{NAME, cut, dialog_text, is_dialog, name, own_name};
use self::icons::icons;
use self::on_top::on_top;
use self::takes_text::takes_text;
pub use self::under::{clicked, under};
use self::walk::{is_only_named, is_usable, reported_role, state, walk, walk_through};
use crate::budget::{Budget, after};
use crate::closed::is_closed;
use crate::secrets::{Scope, as_it_was, fields_of, is_on_a_closed_page};

/// The brain takes no longer one.
const LONGEST_BUNDLE: usize = 255;
const ROWS: usize = 150;
/// A search has no numbers, so it can be longer.
const FOUND: usize = 300;
/// Elements looked at, and for how long: a table that comes later is one of
/// another picture.
const ELEMENTS: usize = 4000;
const TIME: Duration = Duration::from_secs(2);
/// The brain waits for a search as long as for a table, and looks at nothing
/// when it comes too late.
const SEARCH: Duration = Duration::from_secs(1);
/// For one in front it waits 300 ms, and needs some of them for the rest.
const IN_FRONT: Duration = Duration::from_millis(250);
/// How far up from the element with the keys its name and its dialog are.
const PARENTS: usize = 12;

pub struct Table {
    /// What opened over the app first, and what can be used before what can
    /// only be read.
    pub rows: Vec<Row>,
    /// There is more than fits.
    pub cut: bool,
}

pub struct Row {
    pub info: AxElement,
    pub element: Handle,
    /// To see, before acting on it, that it is still the same.
    pub facts: Facts,
}

/// The bundle id of an app. `None`: it has none, or one that no app would have.
/// Dardo says its own also where it runs without a bundle: the brain asks before
/// a line changes something there.
pub fn bundle_of(desk: &dyn Desk, app: i32) -> Option<String> {
    if is_ours(app) {
        return Some(itself::BUNDLE.into());
    }
    let in_front = desk.front().filter(|front| front.pid == app);
    let found = in_front.or_else(|| desk.running(app));
    found?.bundle.filter(|bundle| bundle.chars().count() <= LONGEST_BUNDLE)
}

fn is_ours(app: i32) -> bool {
    app == process::id() as i32
}

/// At most 150 elements of an app, numbered from 1. None of one that Dardo does not look into.
pub fn table(desk: &dyn Desk, app: i32, picture: Mapping) -> Table {
    let bundle = bundle_of(desk, app);
    if bundle.as_deref().is_some_and(is_closed_app) {
        return Table {
            rows: vec![],
            cut: false,
        };
    }
    let is_late = after(TIME);
    let budget = Budget::new(ELEMENTS, &is_late);
    let root = desk.elements(app);
    // Three times as many, so that the best of them can go first.
    let (mut rows, cut) = walk(&root, root.windows(), picture, 3 * ROWS, budget);
    // What Return does in a field depends on the app.
    for row in rows.iter_mut().filter(|row| is_ours(app) || row.facts.takes_text()) {
        row.info.app = bundle.clone();
    }
    Table {
        cut: cut || rows.len() > ROWS,
        rows: numbered(rows, ROWS),
    }
}

/// Not numbered: at most 300 elements of an app, and whether there may be more. With
/// the whole screen in view what is open over that app comes first, whoever it
/// belongs to, and the icons of the menu bar last. `only_front`: without those icons,
/// and without the windows behind the one in front. Twenty apps have an icon there,
/// and with them the slowest one decides when the list is ready. Whoever asks for it
/// looks for the only one of a name, so that list does not end at 300.
pub fn search(desk: &dyn Desk, scope: Scope, picture: Mapping, only_front: bool) -> (Vec<AxElement>, bool) {
    let (most, time) = if only_front {
        (ELEMENTS, IN_FRONT)
    } else {
        (FOUND, SEARCH)
    };
    let is_late = after(time);
    let budget = || Budget::new(ELEMENTS, &is_late);
    let infos = |(rows, cut): (Vec<Row>, bool)| (rows.into_iter().map(|row| row.info).collect::<Vec<_>>(), cut);
    let of_app = |app| {
        if is_closed(desk, app) {
            return (vec![], false);
        }
        let app = desk.elements(app);
        let windows = if only_front { app.front_windows() } else { app.windows() };
        infos(walk(&app, windows, picture, most, budget()))
    };
    let front = match scope {
        Scope::App(app) => return of_app(app),
        Scope::Screen { front } => front,
    };
    let own = process::id() as i32;
    let windows = desk.windows();
    // The others answer while the app in front does.
    thread::scope(|threads| {
        let over = threads.spawn(|| {
            let open = on_top(desk, &windows, front, picture);
            infos(walk_through(open, vec![], picture, most, budget()))
        });
        let icons = (!only_front).then(|| threads.spawn(|| icons(desk, &windows, own, picture)));
        let (app, is_cut) = front.map(of_app).unwrap_or_default();
        let icons = icons.and_then(|asked| asked.join().ok()).unwrap_or_default();
        let (over, is_over_cut) = over.join().unwrap_or((vec![], true));
        let found = [over, app, icons].into_iter().flatten().collect();
        (found, is_cut || is_over_cut)
    })
}

/// What Return or Space would press, the dialog around it, and whether a text
/// goes into it. Never what is written in it, and what it is called only where
/// Dardo looks. `bundle`: that of the app.
pub fn focus(app: &Handle, bundle: Option<&str>) -> Option<AxFocus> {
    let focused = app.focused()?;
    let focus = focus_on(&focused)?;
    match bundle.is_some_and(is_closed_app) || is_on_a_closed_page(&focused) {
        true => Some(AxFocus {
            title: String::new(),
            context: None,
            hidden: Some(Hidden::Filled),
            ..focus
        }),
        false => Some(focus),
    }
}

fn focus_on(focused: &Handle) -> Option<AxFocus> {
    let mut outwards = focused.clone().outwards();
    let (focused, facts) = outwards.next()?;
    let facts = as_it_was(&focused, facts);
    let around = outwards.take(PARENTS);
    let around: Vec<_> = around.take_while(|(_, facts)| facts.role != "AXApplication").collect();
    let mut title = name(&facts).to_string();
    let mut context = String::new();
    for (element, facts) in &around {
        if title.is_empty() && facts.role != "AXWindow" {
            title = cut(own_name(facts), NAME).to_string();
        }
        if context.is_empty() && is_dialog(facts) {
            context = dialog_text(element, facts);
        }
    }
    Some(AxFocus {
        role: reported_role(&facts).to_string(),
        title,
        context: (!context.is_empty()).then_some(context),
        takes_text: takes_text(&focused, &facts, &around),
        after_cmd: None,
        hidden: is_only_named(&facts).then(|| state(focused.value().as_deref())),
    })
}

/// The title of a dialog and the first words in it, and never what somebody wrote
/// there. `None`: it has no words, or not yet, or it is gone.
pub fn words_of(dialog: &Handle) -> Option<String> {
    let words = dialog_text(dialog, &dialog.facts()?);
    (!words.is_empty()).then_some(words)
}

/// Where the fields of an app are that hide something: nothing is drawn over them.
pub fn secure_fields(app: &Handle) -> Vec<Rect> {
    fields_of(app, &after(TIME))
}

fn numbered(mut rows: Vec<Row>, most: usize) -> Vec<Row> {
    let use_of = |row: &Row| match (is_usable(&row.facts), row.facts.enabled) {
        (true, true) => 0,
        (true, false) => 1,
        (false, _) => 2,
    };
    // Things on one line are rarely at the very same height.
    rows.sort_by_key(|row| (row.info.layer.is_none(), use_of(row), row.info.y / 8, row.info.x));
    rows.truncate(most);
    for (n, row) in (1..).zip(&mut rows) {
        row.info.n = Some(n);
    }
    rows
}

#[cfg(test)]
mod tests {
    use std::slice;
    use std::sync::Arc;

    use dardo_protocol::brain::Hidden;
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{Attribute, Display, OVERLAY, Unanswered, Window};

    use super::*;

    const EDITOR: i32 = 10;
    const CENTER: i32 = 20;
    const CHAT: i32 = 21;

    /// 1440 x 900 points in 720 x 450 pixels, starting at (100, 50).
    const DISPLAY: Display = Display {
        id: 1,
        area: Rect::new(100.0, 50.0, 1440.0, 900.0),
        scale: 1.0,
    };

    fn picture() -> Mapping {
        DISPLAY.picture_of(DISPLAY.area, 720)
    }

    /// 60 x 20 points, at a place in the picture's pixels.
    fn at(element: Arc<FakeElement>, x: f64, y: f64) -> Arc<FakeElement> {
        element.placed(Rect::new(100.0 + 2.0 * x, 50.0 + 2.0 * y, 60.0, 20.0))
    }

    fn button(title: &str, x: f64, y: f64) -> Arc<FakeElement> {
        at(FakeElement::new("AXButton").titled(title), x, y)
    }

    fn text(says: &str, y: f64) -> Arc<FakeElement> {
        at(FakeElement::new("AXStaticText").holding(says), 10.0, y)
    }

    fn with(element: Arc<FakeElement>, name: &str, value: &str) -> Arc<FakeElement> {
        element.with(name, Attribute::Text(value.into()))
    }

    /// Something that opened over the app.
    fn opened(role: &str, children: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        at(FakeElement::new(role), 0.0, 0.0).around(children)
    }

    fn window(children: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        at(FakeElement::new("AXWindow").titled("Inbox"), 0.0, 0.0).around(children)
    }

    fn app(windows: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        let listed = windows.iter().map(|window| window.clone() as Handle).collect();
        let app = FakeElement::new("AXApplication").around(windows);
        app.with("AXWindows", Attribute::Elements(listed))
    }

    fn names(table: &Table) -> Vec<String> {
        let name = |row: &Row| row.info.title.clone().or(row.info.value.clone()).unwrap_or_default();
        table.rows.iter().map(name).collect()
    }

    /// All of an editor's.
    fn read(app: &Arc<FakeElement>) -> Table {
        let desk = FakeDesk::new();
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.describe(EDITOR, app.clone());
        table(&desk, EDITOR, picture())
    }

    #[test]
    fn an_app_goes_by_a_bundle_that_the_brain_takes() {
        let desk = FakeDesk::new();
        desk.open_app(CHAT, "Chat", &"x".repeat(LONGEST_BUNDLE + 1));
        desk.open_app(CENTER, "Center", &"x".repeat(LONGEST_BUNDLE));
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        assert_eq!(
            bundle_of(&desk, EDITOR).as_deref(),
            Some("org.example.editor"),
            "in front"
        );
        assert!(bundle_of(&desk, CENTER).is_some(), "behind it");
        assert_eq!(bundle_of(&desk, CHAT), None);
        assert_eq!(bundle_of(&desk, 99), None, "nobody");
        let us = process::id() as i32;
        assert_eq!(
            bundle_of(&desk, us).as_deref(),
            Some(itself::BUNDLE),
            "without a bundle"
        );
    }

    #[test]
    fn everything_in_a_window_of_dardo_says_whose_it_is() {
        let us = process::id() as i32;
        let desk = FakeDesk::new();
        let shown = [button("Delete all", 0.0, 0.0), text("Today", 40.0)];
        for app_with in [us, EDITOR] {
            desk.describe(app_with, app(&[window(&shown)]).of(app_with));
            let apps = table(&desk, app_with, picture())
                .rows
                .into_iter()
                .map(|row| row.info.app);
            let whose = (app_with == us).then(|| itself::BUNDLE.to_string());
            assert_eq!(apps.collect::<Vec<_>>(), [whose.clone(), whose]);
        }
    }

    /// A search in this app alone.
    fn find_in(app: Arc<FakeElement>) -> Vec<AxElement> {
        let desk = FakeDesk::new();
        desk.describe(EDITOR, app);
        search(&desk, Scope::App(EDITOR), picture(), false).0
    }

    #[test]
    fn what_can_be_used_comes_first_in_reading_order() {
        let off = button("disabled", 0.0, 0.0).with("AXEnabled", Attribute::Flag(false));
        let field = at(FakeElement::new("AXTextField").titled("field"), 0.0, 40.0);
        let (right, left) = (button("right", 50.0, 97.0), button("left", 10.0, 100.0));
        let cell = |role, y| at(FakeElement::new(role).titled(role), 0.0, y);
        let cells = [cell("AXRow", 200.0), cell("AXCell", 210.0), cell("AXImage", 0.0)];
        let list = FakeElement::new("AXTable").around(&cells);
        let table = read(&app(&[window(&[text("text", 0.0), right, left, off, field, list])]));
        let expected = [
            "field", "left", "right", "AXRow", "AXCell", "disabled", "AXImage", "text",
        ];
        assert_eq!(names(&table), expected);
        let numbers: Vec<_> = table.rows.iter().map(|row| row.info.n.unwrap()).collect();
        assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8]);
        let disabled: Vec<_> = table.rows.iter().map(|row| row.info.enabled == Some(false)).collect();
        assert_eq!(disabled, [false, false, false, false, false, true, false, false]);
        assert!(!table.cut);
    }

    #[test]
    fn a_row_says_where_it_is_in_the_picture_and_what_it_is() {
        let field = at(FakeElement::new("AXTextField"), 40.0, 30.0).holding("milk");
        let field = with(field, "AXPlaceholderValue", "What to buy");
        let field = with(with(field, "AXIdentifier", "new"), "AXHelp", "Press Return to add it");
        let field = with(field, "AXDescription", "New item");
        let table = read(&app(&[window(slice::from_ref(&field))]));
        let [row] = &table.rows[..] else { panic!("one row") };
        let some = |text: &str| Some(text.to_string());
        let expected = AxElement {
            n: Some(1),
            role: "AXTextField".into(),
            label: some("New item"),
            placeholder: some("What to buy"),
            id: some("new"),
            value: some("milk"),
            help: some("Press Return to add it"),
            app: some("org.example.editor"),
            x: 40,
            y: 30,
            w: 30,
            h: 10,
            ..AxElement::default()
        };
        assert_eq!(row.info, expected);
        assert!(row.element.is(&*field));
        assert_eq!(row.element.facts().unwrap(), row.facts);
    }

    #[test]
    fn long_texts_are_cut() {
        let long = "é".repeat(500);
        let field = with(button("Send", 0.0, 0.0).holding(&long), "AXHelp", &long);
        let info = read(&app(&[window(&[field])])).rows.remove(0).info;
        assert_eq!(info.value.unwrap().chars().count(), 120);
        assert_eq!(info.help.unwrap().chars().count(), 120);
    }

    #[test]
    fn only_what_starts_in_the_picture_is_listed_and_cut_off_where_it_ends() {
        let placed = |title: &str, area| FakeElement::new("AXButton").titled(title).placed(area);
        let table = read(&app(&[window(&[
            placed("wide", Rect::new(1500.0, 900.0, 500.0, 500.0)),
            placed("left of it", Rect::new(90.0, 100.0, 60.0, 20.0)),
            placed("below", Rect::new(200.0, 951.0, 60.0, 20.0)),
            placed("thin", Rect::new(200.0, 100.0, 60.0, 1.0)),
            placed("tiny", Rect::new(200.0, 100.0, 1.2, 1.2)),
            placed("nowhere", Rect::new(f64::NAN, 100.0, 60.0, 20.0)),
            FakeElement::new("AXButton").titled("without a place"),
        ])]));
        let places: Vec<_> = table.rows.iter().map(|row| &row.info).collect();
        assert_eq!(names(&table), ["tiny", "wide"]);
        let [tiny, wide] = places[..] else { panic!("two rows") };
        assert_eq!([wide.x, wide.y, wide.w, wide.h], [700, 425, 19, 24]);
        assert_eq!([tiny.x, tiny.y, tiny.w, tiny.h], [50, 25, 1, 1]);
    }

    #[test]
    fn a_password_field_is_not_listed_nor_what_is_in_it() {
        let letters = text("hunter2", 10.0);
        let password = at(FakeElement::new("AXTextField").holding("hunter2"), 0.0, 0.0);
        let password = with(password, "AXSubrole", "AXSecureTextField").around(slice::from_ref(&letters));
        let table = read(&app(&[window(&[password.clone(), button("Sign in", 0.0, 40.0)])]));
        assert_eq!(names(&table), ["Sign in"]);
        assert_eq!(
            (password.reads(), letters.reads()),
            (2, 0),
            "what it is, and never its value"
        );
    }

    #[test]
    fn a_password_that_its_page_shows_is_not_listed_either() {
        let letters = text("hunter2", 10.0);
        let password = at(FakeElement::new("AXTextField").holding("hunter2"), 0.0, 0.0);
        let password = with(password, "AXPlaceholderValue", "New password").around(slice::from_ref(&letters));
        let hint = at(FakeElement::new("AXTextField").holding("my cat"), 0.0, 20.0).titled("Password hint");
        let table = read(&app(&[window(&[password.clone(), hint])]));
        assert_eq!(names(&table), ["Password hint"]);
        assert!(!password.was_asked("AXValue"));
        assert_eq!(letters.reads(), 0);
    }

    /// What is typed there is Dardo's own to check.
    #[test]
    fn of_a_card_and_of_a_code_only_the_name_is_told_and_whether_something_is_there() {
        use Hidden::{Empty, Filled};
        let field = |name: &str, holds: &str, y| {
            let field = FakeElement::new("AXTextField").titled(name).holding(holds);
            at(field, 0.0, y).around(&[text(holds, y)])
        };
        let list = |name: &str, holds: &str, y| {
            let list = FakeElement::new("AXPopUpButton").titled(name).holding(holds);
            at(list, 0.0, y).around(&[text(holds, y)])
        };
        let form = [
            list("Month", "03", 0.0),
            list("Year", "Year", 16.0),
            field("Card number", "4242 4242 4242 4242", 32.0),
            field("Security code", "", 48.0),
            field("Name on card", "Ana Ruiz", 64.0),
            field("Enter the 6-digit code", "482913", 80.0),
        ];
        let told = |windows: &[Arc<FakeElement>]| {
            let rows = read(&app(windows)).rows;
            let told = |row: Row| (row.info.title.unwrap_or_default(), row.info.value, row.info.hidden);
            rows.into_iter().map(told).collect::<Vec<_>>()
        };
        let of = |name: &str, value: Option<&str>, hidden| (name.to_owned(), value.map(str::to_owned), hidden);
        let expected = [
            of("Month", None, Some(Filled)),
            of("Year", None, Some(Empty)),
            of("Card number", None, Some(Filled)),
            of("Security code", None, Some(Empty)),
            of("Name on card", Some("Ana Ruiz"), None),
            of("Enter the 6-digit code", None, Some(Filled)),
        ];
        assert_eq!(told(&[window(&form)]), expected);
        // Without a card it is that of anything.
        let alone = told(&[window(&[list("Month", "03", 0.0)]), window(&form[2..3])]);
        assert_eq!(alone[0], of("Month", Some("03"), None));
    }

    #[test]
    fn a_search_field_is_told_by_its_subrole_and_never_by_its_label() {
        for (role, subrole, told) in [
            ("AXTextField", "AXSearchField", "AXSearchField"),
            ("AXTextField", "", "AXTextField"),
            ("AXTextArea", "AXSearchField", "AXTextArea"),
            ("AXButton", "AXSearchField", "AXButton"),
        ] {
            let field = with(at(FakeElement::new(role), 0.0, 0.0), "AXSubrole", subrole);
            let app = app(&[window(&[with(field, "AXDescription", "Search")])]);
            assert_eq!(read(&app).rows[0].info.role, told);
        }
    }

    #[test]
    fn a_control_without_a_name_goes_by_what_is_around_it() {
        let nameless = |x| at(FakeElement::new("AXButton"), x, 0.0);
        let group =
            |title: &str, children: &[Arc<FakeElement>]| FakeElement::new("AXGroup").titled(title).around(children);
        let inner = group("Message actions", &[group("", &[nameless(20.0)])]);
        let helped = with(nameless(30.0), "AXHelp", "Delete");
        let bar = group("Toolbar", &[nameless(10.0), inner, helped, button("Send", 40.0, 0.0)]);
        let photos = group("Photos", &[at(FakeElement::new("AXImage"), 50.0, 0.0)]);
        let table = read(&app(&[window(&[nameless(0.0), bar, photos])]));
        let told: Vec<_> = table
            .rows
            .iter()
            .map(|row| (row.info.x, row.info.ancestor.as_deref(), row.info.help.as_deref()))
            .collect();
        let expected = [
            (10, Some("Toolbar"), None),
            (20, Some("Message actions"), None),
            (30, None, Some("Delete")),
            (40, None, None),
        ];
        assert_eq!(told, expected, "never by the title of the window");
    }

    #[test]
    fn a_control_tells_the_first_of_its_texts_by_itself() {
        let says = |inside: Arc<FakeElement>| {
            let found = find_in(app(&[window(&[inside])]));
            let controls = found.into_iter().filter(|info| info.role != "AXStaticText");
            controls
                .map(|info| info.first_text.unwrap_or_default())
                .collect::<Vec<_>>()
        };
        let row = button("Deliveries, 12 Elm Street", 10.0, 40.0);
        assert_eq!(says(row.clone()), [""], "one text is not cut");
        let (icon, name) = (text("\u{e900}", 40.0), text("Deliveries", 40.0));
        let name = FakeElement::new("AXGroup").around(&[name]);
        let row = row.around(&[icon, name, text("12 Elm Street", 45.0)]);
        assert_eq!(says(row), ["Deliveries"]);
        assert_eq!(says(button("Deliveries\n12 Elm Street", 10.0, 40.0)), ["Deliveries"]);
        // What is written on a button in a row is no name of that row, also when
        // nobody knows where the button is.
        let later = || FakeElement::new("AXButton").titled("Later");
        for (inner, told) in [
            (at(later(), 10.0, 40.0), vec!["Report 12", "Later"]),
            (later(), vec!["Report 12"]),
        ] {
            let inner = inner.around(&[text("Later", 40.0)]);
            let cell = at(FakeElement::new("AXCell").titled("Report 12, later"), 0.0, 40.0);
            assert_eq!(says(cell.around(&[inner, text("Report 12", 45.0)])), told);
        }
    }

    #[test]
    fn a_search_in_front_leaves_out_the_windows_behind() {
        let [panel, main, behind] = ["Bold", "Save", "Send"].map(|name| window(&[button(name, 0.0, 0.0)]));
        let app = app(&[panel.clone(), main.clone(), behind]);
        let desk = FakeDesk::new();
        desk.describe(EDITOR, app.clone());
        let names = |only_front| {
            let (found, _) = search(&desk, Scope::App(EDITOR), picture(), only_front);
            found.into_iter().filter_map(|info| info.title).collect::<Vec<_>>()
        };
        assert_eq!(
            names(true),
            ["Bold", "Save", "Send"],
            "it does not say which is the main one"
        );
        let app = app.with("AXMainWindow", Attribute::Element(main.clone()));
        for has_the_keys in [main, panel] {
            let _ = app.clone().with("AXFocusedWindow", Attribute::Element(has_the_keys));
            assert_eq!(names(true), ["Bold", "Save"]);
            assert_eq!(names(false), ["Bold", "Save", "Send"]);
        }
    }

    #[test]
    fn what_is_in_a_text_field_is_part_of_it() {
        let field = at(FakeElement::new("AXTextArea").titled("note"), 0.0, 0.0);
        let table = read(&app(&[window(&[field.around(&[text("milk", 0.0)])])]));
        assert_eq!(names(&table), ["note"]);
    }

    #[test]
    fn an_open_popover_is_listed_before_the_window_behind_it() {
        let passcode = with(
            at(FakeElement::new("AXTextField"), 0.0, 170.0),
            "AXSubrole",
            "AXSecureTextField",
        );
        let popover = opened(
            "AXPopover",
            &[
                text("More actions", 140.0),
                button("Archive", 10.0, 150.0),
                button("Keep", 10.0, 165.0),
                passcode,
            ],
        );
        let toolbar = FakeElement::new("AXGroup").around(&[button("Archive", 10.0, 50.0), button("Send", 20.0, 50.0)]);
        let table = read(&app(&[window(&[toolbar, popover])]));
        assert_eq!(names(&table), ["Archive", "Keep", "More actions", "Archive", "Send"]);
        let layers: Vec<_> = table.rows.iter().map(|row| row.info.layer.as_deref()).collect();
        assert_eq!(layers, [Some("popover"), Some("popover"), Some("popover"), None, None]);
    }

    #[test]
    fn what_opened_is_found_wherever_it_hangs() {
        let item = |title: &str| at(FakeElement::new("AXMenuItem").titled(title), 0.0, 90.0);
        let menu = |title: &str| opened("AXMenu", &[item(title)]);
        let on_the_app = menu("Paste");
        let selected = |on, title: &str| {
            let bar_item = FakeElement::new("AXMenuBarItem").with("AXSelected", Attribute::Flag(on));
            bar_item.around(&[menu(title)])
        };
        let bar = FakeElement::new("AXMenuBar").around(&[selected(false, "Not open"), selected(true, "Save as")]);
        let sheet = opened("AXSheet", &[button("Erase", 0.0, 90.0)]);
        // Deep in a page, as those of web apps are.
        let entry = item("Rename");
        let deep = opened("AXMenu", &[FakeElement::new("AXGroup").around(slice::from_ref(&entry))]);
        let deep = FakeElement::new("AXGroup").around(&[FakeElement::new("AXGroup").around(&[deep])]);
        let nowhere = Rect::new(100.0, 50.0, 0.0, 0.0);
        let closed = FakeElement::new("AXMenu").placed(nowhere).around(&[item("Closed")]);
        let window = window(&[button("Send", 0.0, 0.0), sheet, deep]);
        let app = app(slice::from_ref(&window)).around(&[window, on_the_app, closed]);
        let app = app
            .with("AXMenuBar", Attribute::Element(bar))
            .with("AXFocusedUIElement", Attribute::Element(entry));
        let table = read(&app);
        let mut open = names(&table);
        assert_eq!(open.pop().as_deref(), Some("Send"));
        open.sort();
        assert_eq!(open, ["Erase", "Paste", "Rename", "Save as"], "each once");
    }

    #[test]
    fn everything_in_a_dialog_says_what_the_dialog_asks() {
        let dialog = |children: &[Arc<FakeElement>]| {
            with(window(children), "AXSubrole", "AXDialog").titled("Delete “Report 12”?")
        };
        let popover = opened("AXPopover", &[button("Sure", 0.0, 60.0)]);
        let window = window(&[button("Send", 0.0, 0.0)]);
        let warning = text("This cannot\nbe undone.", 10.0);
        let buttons = FakeElement::new("AXGroup").titled("Buttons");
        let buttons = buttons.around(&[button("OK", 0.0, 50.0)]);
        let table = read(&app(&[dialog(&[warning, buttons, popover]), window]));
        assert_eq!(names(&table).len(), 4, "each once");
        let question = |title: &str| {
            let row = table.rows.iter().find(|row| row.info.title.as_deref() == Some(title));
            row.unwrap().info.dialog.clone()
        };
        let asked = "Delete “Report 12”? This cannot be undone.".to_string();
        assert_eq!(question("OK"), Some(asked.clone()));
        assert_eq!(question("Sure"), Some(asked), "also what opened over it");
        assert_eq!(question("Send"), None);
    }

    /// A page can call its field as the browser calls the one with the address, where the brain reads who gets the
    /// money. Its dialog is found from what has the keys, and not by a way through the page.
    #[test]
    fn a_field_says_that_it_is_in_a_page_also_in_a_dialog_of_that_page() {
        let field = |y| at(FakeElement::new("AXTextField").titled("Address and search bar"), 0.0, y);
        let told = |app: &Arc<FakeElement>| {
            let rows = read(app).rows.into_iter();
            rows.map(|row| (row.info.y, row.info.in_page)).collect::<Vec<_>>()
        };
        // And the same in a part of the browser itself, which is no page.
        for (around, in_page) in [("AXWebArea", Some(true)), ("AXGroup", None)] {
            let in_the_dialog = field(80.0);
            let dialog = opened("AXGroup", &[in_the_dialog.clone(), button("Pay", 0.0, 96.0)]);
            let dialog = with(dialog, "AXSubrole", "AXApplicationDialog");
            let form = FakeElement::new("AXGroup").around(&[field(40.0), text("Total", 56.0), dialog]);
            let page = FakeElement::new(around).around(&[form]);
            let app = app(&[window(&[field(0.0), page])]);
            let expected = [(80, in_page), (96, None), (0, None), (40, in_page), (56, None)];
            assert_eq!(told(&app), expected, "{around}");
            let app = app.with("AXFocusedUIElement", Attribute::Element(in_the_dialog));
            assert_eq!(told(&app), expected, "{around}, with the keys in its dialog");
        }
    }

    #[test]
    fn a_full_table_keeps_what_opened_and_says_that_there_is_more() {
        let rows: Vec<_> = (0..200)
            .map(|n| button(&format!("row {n}"), 0.0, f64::from(n)))
            .collect();
        let disabled = button("Paste", 0.0, 400.0).with("AXEnabled", Attribute::Flag(false));
        let menu = opened("AXMenu", &[button("Rename", 0.0, 430.0), disabled]);
        let mut children = vec![FakeElement::new("AXGroup").around(&rows)];
        children.push(menu);
        let app = app(&[window(&children)]);
        let table = read(&app);
        assert_eq!((table.rows.len(), table.cut), (ROWS, true));
        assert_eq!(names(&table)[..3], ["Rename", "Paste", "row 0"]);

        let found = find_in(app);
        assert_eq!(found.len(), 202);
        assert!(found.iter().all(|info| info.n.is_none()));
        assert_eq!(found[0].title.as_deref(), Some("Rename"));
    }

    #[test]
    fn what_has_the_keys_is_found_first_however_deep_it_is() {
        let rows: Vec<_> = (0..400).map(|n| button(&format!("row {n}"), 0.0, 0.0)).collect();
        let field = button("Rename", 0.0, 0.0);
        let group = |inner| FakeElement::new("AXGroup").around(&[inner]);
        let menu = group(opened("AXMenu", &[group(group(field.clone()))]));
        let window = window(&[FakeElement::new("AXGroup").around(&rows), group(menu)]);
        let app = app(&[window]).with("AXFocusedUIElement", Attribute::Element(field));
        assert_eq!(find_in(app)[0].title.as_deref(), Some("Rename"));
    }

    #[test]
    fn a_walk_ends_when_its_budget_does() {
        let app: Handle = app(&[window(&[button("one", 0.0, 0.0), button("two", 0.0, 0.0)])]);
        let of = |elements| {
            let (rows, cut) = walk(&app, app.windows(), picture(), 9, Budget::new(elements, &|| false));
            (rows.len(), cut)
        };
        assert_eq!([of(2), of(3)], [(1, true), (2, false)]);
    }

    #[test]
    fn a_huge_app_is_looked_at_from_the_front_and_not_to_its_end() {
        let window = |name: &str| {
            let rows: Vec<_> = (0..400).map(|n| button(&format!("{name} {n}"), 0.0, 0.0)).collect();
            window(&[FakeElement::new("AXGroup").around(&rows)])
        };
        let app = app(&[window("front"), window("behind")]);
        let found = find_in(app.clone());
        assert_eq!(found.len(), FOUND);
        assert!(
            found
                .iter()
                .all(|info| info.title.as_deref().unwrap().starts_with("front"))
        );
        assert!(read(&app).cut);
    }

    #[test]
    fn of_a_long_list_only_the_rows_that_show_are_looked_at() {
        let rows: Vec<_> = (0..400)
            .map(|n| FakeElement::new("AXRow").around(&[text(&format!("note {n}"), f64::from(n))]))
            .collect();
        let shown = rows[100..103].iter().map(|row| row.clone() as Handle).collect();
        let header = FakeElement::new("AXGroup").around(&[button("Sort by name", 0.0, 90.0)]);
        let list = |rows| {
            let list = FakeElement::new("AXTable").around(rows);
            list.with("AXHeader", Attribute::Element(header.clone()))
        };
        let table = read(&app(&[window(&[
            list(&rows).with("AXVisibleRows", Attribute::Elements(shown))
        ])]));
        assert_eq!(names(&table), ["Sort by name", "note 100", "note 101", "note 102"]);
        assert_eq!(rows.iter().filter(|row| row.reads() > 0).count(), 3);
        let table = read(&app(&[window(&[list(&rows[..2])])]));
        assert_eq!(
            names(&table),
            ["note 0", "note 1"],
            "a list that does not say what shows"
        );
    }

    /// The editor is in front, with a button in a window that fills the screen.
    fn desk() -> FakeDesk {
        let desk = FakeDesk::new();
        desk.have_displays(&[DISPLAY]);
        desk.open_app(CENTER, "Control Center", "com.apple.controlcenter");
        desk.open_app(CHAT, "Chat", "org.example.chat");
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.open_window(1, CHAT, DISPLAY.area);
        desk.open_window(2, EDITOR, DISPLAY.area);
        desk.describe(CHAT, app(&[window(&[button("Send", 5.0, 100.0)])]).of(CHAT));
        desk.describe(EDITOR, app(&[window(&[button("Save", 5.0, 100.0)])]).of(EDITOR));
        desk
    }

    /// Its middle is at (400, 250), and a part of it goes beyond the screen.
    const PANEL: Rect = Rect::new(200.0, 100.0, 400.0, 300.0);

    fn on_screen(desk: &FakeDesk) -> Vec<AxElement> {
        search(desk, Scope::Screen { front: Some(EDITOR) }, picture(), false).0
    }

    /// Their names and layers.
    fn told(found: &[AxElement]) -> Vec<(&str, &str)> {
        let told = found.iter().map(|info| {
            let name = info.title.as_deref().or(info.value.as_deref());
            (name.unwrap_or_default(), info.layer.as_deref().unwrap_or_default())
        });
        told.collect()
    }

    #[test]
    fn what_is_open_over_the_app_comes_first_and_the_icons_last() {
        let desk = desk();
        let icon = at(FakeElement::new("AXMenuBarItem").titled("Clock"), 680.0, 0.0);
        let bar = FakeElement::new("AXMenuBar").of(CENTER).around(&[icon]);
        desk.show_menu_bar(3, Rect::new(100.0, 50.0, 1440.0, 24.0));
        desk.show(Window {
            id: 5,
            pid: CENTER,
            owner: "Control Center".into(),
            layer: 25,
            area: Rect::new(1460.0, 50.0, 60.0, 24.0),
            alpha: 1.0,
        });
        let center = FakeElement::new("AXApplication")
            .of(CENTER)
            .with("AXExtrasMenuBar", Attribute::Element(bar));
        desk.describe(CENTER, center.clone());
        assert_eq!(told(&on_screen(&desk)), [("Save", ""), ("Clock", "")]);

        let wifi = at(FakeElement::new("AXCheckBox").titled("Wi-Fi"), 60.0, 40.0);
        let panel = FakeElement::new("AXWindow")
            .placed(PANEL)
            .around(&[text("On", 45.0), wifi]);
        let panel = with(panel, "AXSubrole", "AXSystemDialog");
        desk.describe(CENTER, center.with("AXWindows", Attribute::Elements(vec![panel])));
        desk.float_window(4, CENTER, PANEL);
        let found = on_screen(&desk);
        let expected = [("On", "popover"), ("Wi-Fi", "popover"), ("Save", ""), ("Clock", "")];
        assert_eq!(told(&found), expected);
        assert!(found.iter().all(|info| info.dialog.is_none()), "it asks nothing");
        let (in_front, _) = search(&desk, Scope::Screen { front: Some(EDITOR) }, picture(), true);
        assert_eq!(told(&in_front), expected[..3], "nobody is asked for an icon");
        let (of_app, _) = search(&desk, Scope::App(EDITOR), picture(), false);
        assert_eq!(told(&of_app), [("Save", "")], "the only app that matters");
    }

    #[test]
    fn a_search_says_when_there_is_more_and_one_in_front_goes_on_after_300() {
        let many = || {
            let rows: Vec<_> = (0..=FOUND).map(|n| button(&format!("row {n}"), 0.0, 0.0)).collect();
            FakeElement::new("AXGroup").around(&rows)
        };
        let desk = desk();
        let found = || {
            [false, true].map(|only_front| {
                let scope = Scope::Screen { front: Some(EDITOR) };
                let (found, is_cut) = search(&desk, scope, picture(), only_front);
                (found.len(), is_cut)
            })
        };
        assert_eq!(found(), [(1, false), (1, false)]);
        let panel = FakeElement::new("AXWindow").placed(PANEL).around(&[many()]);
        desk.describe(CENTER, app(&[panel]).of(CENTER));
        desk.float_window(4, CENTER, PANEL);
        assert_eq!(found(), [(FOUND + 1, true), (FOUND + 2, false)], "what is open over it");
        desk.close_window(4);
        desk.describe(EDITOR, app(&[window(&[many()])]).of(EDITOR));
        assert_eq!(found(), [(FOUND, true), (FOUND + 1, false)]);
    }

    #[test]
    fn the_menu_of_an_icon_is_found_where_it_shows() {
        let item = |title: &str, y: f64| {
            FakeElement::new("AXMenuItem")
                .titled(title)
                .placed(Rect::new(200.0, y, 400.0, 100.0))
        };
        let submenu = |area| {
            FakeElement::new("AXMenu")
                .placed(area)
                .around(&[button("New", 0.0, 0.0)])
        };
        let closed = submenu(Rect::new(0.0, 900.0, 0.0, 0.0));
        let menu = FakeElement::new("AXMenu").placed(PANEL);
        let menu = menu.around(&[
            item("Chats", 100.0).around(slice::from_ref(&closed)),
            item("Mute", 200.0),
            item("Quit Chat", 300.0),
        ]);
        // No list of the app has it.
        let icon = FakeElement::new("AXMenuBarItem").around(&[menu]);
        let desk = desk();
        let chat = FakeElement::new("AXApplication").of(CHAT).around(&[icon]);
        desk.describe(CHAT, chat);
        desk.float_window(3, CHAT, PANEL);
        let expected = [("Chats", "menu"), ("Mute", "menu"), ("Quit Chat", "menu"), ("Save", "")];
        assert_eq!(told(&on_screen(&desk)), expected);
        assert_eq!(closed.reads(), 1, "what it could open is not looked at");
    }

    #[test]
    fn only_the_windows_on_top_are_asked_about() {
        let desk = desk();
        // Of one app: a widget far behind, and an empty window over everything.
        let widget = with(at(FakeElement::new("AXWindow"), 0.0, 0.0), "AXTitle", "Weather");
        let widget = widget.around(&[text("24 degrees", 5.0)]);
        desk.describe(CENTER, app(&[widget]).of(CENTER));
        desk.show(Window {
            id: 3,
            pid: CENTER,
            owner: "Notification Center".into(),
            layer: 21,
            area: DISPLAY.area,
            alpha: 1.0,
        });
        // The app in front lists what it has open itself.
        desk.float_window(5, EDITOR, DISPLAY.area);
        assert_eq!(told(&on_screen(&desk)), [("Save", "")]);
    }

    #[test]
    fn a_window_of_dardo_is_read_as_any_other_and_what_it_shows_over_the_screen_is_not() {
        let us = process::id() as i32;
        let desk = desk();
        let ours = app(&[window(&[button("My words", 0.0, 0.0)]).placed(PANEL)]).of(us);
        desk.describe(us, ours.clone());
        let at_layer = |layer| {
            desk.close_window(4);
            desk.show(Window {
                id: 4,
                pid: us,
                owner: "Dardo".into(),
                layer,
                area: PANEL,
                alpha: 1.0,
            });
        };
        at_layer(OVERLAY);
        assert_eq!(told(&on_screen(&desk)), [("Save", "")]);
        assert_eq!(ours.reads(), 0, "it says nothing of what lies over the screen");
        // The box of its icon.
        at_layer(3);
        assert_eq!(told(&on_screen(&desk)), [("My words", "popover"), ("Save", "")]);
        at_layer(0);
        let in_front = Scope::Screen { front: Some(us) };
        assert_eq!(told(&search(&desk, in_front, picture(), false).0), [("My words", "")]);
    }

    #[test]
    fn a_question_of_another_app_says_what_it_asks_and_no_password() {
        let desk = desk();
        let password = at(FakeElement::new("AXTextField").holding("hunter2"), 60.0, 60.0);
        let password = with(password, "AXSubrole", "AXSecureTextField");
        let ok = button("OK", 60.0, 80.0);
        let asks = FakeElement::new("AXWindow").placed(PANEL);
        let asks = with(asks, "AXSubrole", "AXSystemDialog").around(&[
            text("Chat wants to make changes.", 45.0),
            password.clone(),
            ok,
        ]);
        desk.describe(CHAT, app(&[asks]).of(CHAT));
        desk.float_window(3, CHAT, PANEL);
        let found = on_screen(&desk);
        let expected = [
            ("Chat wants to make changes.", "dialog"),
            ("OK", "dialog"),
            ("Save", ""),
        ];
        assert_eq!(told(&found), expected);
        assert_eq!(found[1].dialog.as_deref(), Some("Chat wants to make changes."));
        assert!(!format!("{found:?}").contains("hunter2"));
    }

    #[test]
    fn the_focus_goes_by_a_name_and_the_dialog_around_it() {
        let told = |focused: &Arc<FakeElement>| {
            let app = FakeElement::new("AXApplication").titled("Mail");
            let app: Handle = app.with("AXFocusedUIElement", Attribute::Element(focused.clone()));
            let AxFocus {
                role, title, context, ..
            } = focus(&app, None).unwrap();
            (role, title, context)
        };
        let nameless = FakeElement::new("AXButton").holding("never told");
        let group = FakeElement::new("AXGroup").titled("Message actions");
        let window = window(&[group.around(slice::from_ref(&nameless))]);
        let _app = FakeElement::new("AXApplication").titled("Mail").around(&[window]);
        assert_eq!(told(&nameless), ("AXButton".into(), "Message actions".into(), None));

        let ok = FakeElement::new("AXButton").titled("OK");
        let sheet = FakeElement::new("AXSheet").around(&[text("Erase it?", 0.0), ok.clone()]);
        let _window = with(super::tests::window(&[sheet]), "AXSubrole", "AXDialog");
        assert_eq!(told(&ok), ("AXButton".into(), "OK".into(), Some("Erase it?".into())));

        let alone = FakeElement::new("AXTextArea");
        let window = super::tests::window(slice::from_ref(&alone));
        let _app = FakeElement::new("AXApplication").titled("Mail").around(&[window]);
        let nameless = ("AXTextArea".into(), String::new(), None);
        assert_eq!(told(&alone), nameless, "not by its window nor its app");

        let password = with(
            FakeElement::new("AXTextField").holding("hunter2"),
            "AXSubrole",
            "AXSecureTextField",
        );
        assert_eq!(told(&password).0, "AXSecureTextField");
        let card = FakeElement::new("AXTextField").titled("Card number").holding("4242");
        let app: Handle = FakeElement::new("AXApplication").with("AXFocusedUIElement", Attribute::Element(card));
        let card = focus(&app, None).unwrap();
        assert_eq!((&*card.role, card.hidden), ("AXTextField", Some(Hidden::Filled)));
        assert!(!format!("{card:?}").contains("4242"));
        let nothing: Handle = FakeElement::new("AXApplication");
        assert_eq!(focus(&nothing, None), None);
    }

    #[test]
    fn the_focus_says_whether_a_text_typed_now_goes_anywhere() {
        let told = |focused: &Arc<FakeElement>| {
            let app = FakeElement::new("AXApplication");
            let app: Handle = app.with("AXFocusedUIElement", Attribute::Element(focused.clone()));
            focus(&app, None).unwrap().takes_text
        };
        let page = || with(FakeElement::new("AXWebArea"), "ChromeAXNodeId", "1");
        let page = || page().around(&[text("News", 0.0)]);
        assert_eq!(told(&FakeElement::new("AXTextField")), Some(true));
        assert_eq!(told(&page()), Some(false));
        let ad = page();
        let _around = page().around(&[FakeElement::new("AXGroup").around(slice::from_ref(&ad))]);
        assert_eq!(told(&ad), None, "it lies in another page");
    }

    #[test]
    fn of_an_app_for_passwords_only_its_name_is_told() {
        const KEEPER: i32 = 30;
        let entry = at(
            FakeElement::new("AXTextField")
                .titled("mail.example.com")
                .holding("Ada"),
            0.0,
            0.0,
        );
        let desk = desk();
        desk.open_app(KEEPER, "Keeper", "com.bitwarden.desktop");
        let window = window(&[entry.clone(), text("hunter2", 40.0)]).placed(PANEL);
        let keeper = app(&[window]).of(KEEPER);
        desk.describe(
            KEEPER,
            keeper.with("AXFocusedUIElement", Attribute::Element(entry.clone())),
        );
        assert!(table(&desk, KEEPER, picture()).rows.is_empty());
        for scope in [Scope::App(KEEPER), Scope::Screen { front: Some(KEEPER) }] {
            assert!(search(&desk, scope, picture(), false).0.is_empty());
            assert!(search(&desk, scope, picture(), true).0.is_empty());
        }
        // A panel of it over another app.
        desk.float_window(3, KEEPER, PANEL);
        assert_eq!(told(&on_screen(&desk)), [("Save", "")]);
        assert_eq!(entry.reads(), 0);
        let focus = focus(&desk.elements(KEEPER), Some("com.bitwarden.desktop")).unwrap();
        let expected = ("AXTextField", "", Some(Hidden::Filled));
        assert_eq!((&*focus.role, &*focus.title, focus.hidden), expected);
        let here = under(&desk, Scope::App(KEEPER), PANEL.center(), picture()).unwrap();
        assert_eq!(
            (here.title.as_deref(), here.hidden),
            (Some("Keeper"), Some(Hidden::Filled))
        );
        assert_eq!(here.app.as_deref(), Some("com.bitwarden.desktop"));
    }

    #[test]
    fn nothing_is_listed_on_a_page_for_passwords() {
        let listed = |address: &str| {
            let page = at(FakeElement::new("AXWebArea"), 0.0, 40.0).around(&[text("mail.example.com", 60.0)]);
            let page = with(page, "AXURL", address);
            names(&read(&app(&[window(&[button("Reload", 0.0, 0.0), page])])))
        };
        assert_eq!(listed("chrome://password-manager/passwords"), ["Reload"]);
        assert_eq!(listed("https://example.com/"), ["Reload", "mail.example.com"]);
    }

    #[test]
    fn a_dialog_says_its_title_and_its_first_words() {
        let says = |sheet: Arc<FakeElement>| words_of(&(sheet as Handle));
        let sheet = |title: &str, inside: &[Arc<FakeElement>]| FakeElement::new("AXSheet").titled(title).around(inside);
        let question = || text("Save the changes?", 0.0);
        assert_eq!(says(sheet("", &[question()])).unwrap(), "Save the changes?");
        assert_eq!(says(sheet("Pages", &[question()])).unwrap(), "Pages Save the changes?");
        let password = FakeElement::new("AXSecureTextField").holding("hunter2");
        assert_eq!(
            says(sheet(" ", &[password, button("OK", 0.0, 0.0)])),
            None,
            "it has no words"
        );
        let gone = sheet("Pages", &[]).silent_on("AXRole", Unanswered::Failed);
        assert_eq!(says(gone), None);
    }

    #[test]
    fn password_fields_are_known_to_whoever_draws() {
        let password = with(FakeElement::new("AXTextField"), "AXSubrole", "AXSecureTextField");
        let app: Handle = app(&[window(&[button("Sign in", 0.0, 0.0), at(password, 10.0, 10.0)])]);
        assert_eq!(secure_fields(&app), [Rect::new(120.0, 70.0, 60.0, 20.0)]);
    }
}
