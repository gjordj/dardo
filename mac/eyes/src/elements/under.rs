//! What a click at a place would press. Nobody lists the elements of a whole
//! screen, and the brain asks the user before it presses "Delete".

use dardo_protocol::brain::{AxElement, Hidden};
use dardo_system::{Desk, Facts, Handle, Mapping, Point};

use super::context::{NAME, cut, dialog_around, is_panel, name, own_name};
use super::walk::{Around, describe, is_only_named};
use super::{bundle_of, icons, is_ours};
use crate::closed::closed;
use crate::secrets::{Scope, as_it_was, is_on_a_closed_page};

/// How far up from the one that takes the click the group that names it is.
const NAMES: usize = 12;
/// The buttons that every window has.
const FRAME: [&str; 4] = [
    "AXCloseButton",
    "AXMinimizeButton",
    "AXZoomButton",
    "AXFullScreenButton",
];

/// The control or the field that takes the click, and its app, without what is
/// written in it. `None`: there is none, or nothing says what it is.
pub fn under(desk: &dyn Desk, scope: Scope, place: Point, picture: Mapping) -> Option<AxElement> {
    let app = app_there(desk, scope, place)?;
    if let Some(closed) = closed(desk, app) {
        return Some(closed);
    }
    let there = desk.elements(app).under(place);
    if there.as_ref().is_some_and(is_on_a_closed_page) {
        return Some(AxElement {
            app: bundle_of(desk, app),
            hidden: Some(Hidden::Filled),
            ..with_role("AXWebArea")
        });
    }
    let clicked = there.clone().and_then(|there| there.clicked());
    let clicked = clicked.map(|(element, facts)| {
        let facts = as_it_was(&element, facts);
        (element, facts)
    });
    if let Some((_, facts)) = &clicked
        && facts.role == icons::ROLE
        && !is_ours(app)
    {
        return icons::describe(facts, || icons::name_of(&desk.apps(), app), picture);
    }
    let tell = |element: &Handle, facts: &Facts, written: Option<String>| {
        let around = Around {
            ancestor: name_around(element),
            dialog: dialog_around(element, is_panel(desk, app)),
            ..Around::default()
        };
        describe(facts, || written, &around, picture)
    };
    let found = match is_ours(app) {
        true => in_ours(there, clicked, tell),
        false => clicked.and_then(|(element, facts)| {
            let written = is_only_named(&facts).then(|| element.value()).flatten();
            tell(&element, &facts, written)
        })?,
    };
    Some(AxElement {
        app: bundle_of(desk, app),
        ..found
    })
}

/// The same one by itself, to see later whether it still exists.
pub fn clicked(desk: &dyn Desk, scope: Scope, place: Point) -> Option<Handle> {
    let there = desk.elements(app_there(desk, scope, place)?).under(place)?;
    there.clicked().map(|(element, _)| element)
}

/// Of a window of Dardo there is an answer wherever it is: the brain asks before
/// a line does something there, unless that only shows something. Of a switch
/// it says whether it is on.
fn in_ours(
    there: Option<Handle>,
    clicked: Option<(Handle, Facts)>,
    tell: impl Fn(&Handle, &Facts, Option<String>) -> Option<AxElement>,
) -> AxElement {
    let around = || there.clone().into_iter().flat_map(|there| there.outwards());
    let row = || {
        around()
            .take(NAMES)
            .find(|(_, facts)| matches!(facts.role.as_str(), "AXCell" | "AXRow"))
    };
    let Some((element, facts)) = clicked.or_else(row).or_else(|| around().next()) else {
        return with_role("AXUnknown");
    };
    // Nothing gets lost with it.
    if FRAME.contains(&facts.subrole.as_str()) {
        return with_role("AXWindow");
    }
    let written = (facts.role == "AXCheckBox").then(|| element.value()).flatten();
    tell(&element, &facts, written).unwrap_or_else(|| AxElement {
        title: Some(name(&facts).to_string()).filter(|name| !name.is_empty()),
        ..with_role(&facts.role)
    })
}

fn with_role(role: &str) -> AxElement {
    AxElement {
        role: role.into(),
        ..AxElement::default()
    }
}

/// The app that takes a click there. Where no window is, the one in front is
/// asked.
fn app_there(desk: &dyn Desk, scope: Scope, place: Point) -> Option<i32> {
    match scope {
        Scope::App(app) => Some(app),
        Scope::Screen { front } => desk.app_at(place).or(front),
    }
}

/// Of the nearest group with one. The title of a window says nothing of what
/// is in it.
fn name_around(element: &Handle) -> String {
    let groups = element.clone().outwards().skip(1).take(NAMES).map(|(_, facts)| facts);
    let mut inside = groups.take_while(|facts| !matches!(facts.role.as_str(), "AXWindow" | "AXApplication"));
    let named = inside.find(|facts| !own_name(facts).is_empty());
    named
        .map(|facts| cut(own_name(&facts), NAME).to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_lines::itself;
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{Attribute, Display, Rect};

    use super::*;

    const EDITOR: i32 = 10;
    const CHAT: i32 = 11;

    /// 1440 x 900 points in 720 x 450 pixels.
    const DISPLAY: Display = Display {
        id: 1,
        area: Rect::new(0.0, 0.0, 1440.0, 900.0),
        scale: 1.0,
    };
    const HERE: Point = Point::new(110.0, 110.0);

    /// At the same place all of them.
    fn some(role: &str, size: f64) -> Arc<FakeElement> {
        FakeElement::new(role).placed(Rect::new(100.0, 100.0, size, size))
    }

    /// A click here, in a window with this.
    fn click(inside: Arc<FakeElement>) -> Option<AxElement> {
        let window = some("AXWindow", 800.0).titled("Delete it").around(&[inside]);
        let desk = FakeDesk::new();
        desk.describe(EDITOR, some("AXApplication", 900.0).around(&[window]));
        click_on(&desk, Scope::App(EDITOR))
    }

    fn click_on(desk: &FakeDesk, scope: Scope) -> Option<AxElement> {
        under(desk, scope, HERE, DISPLAY.picture_of(DISPLAY.area, 720))
    }

    #[test]
    fn a_click_goes_to_the_app_of_the_window_on_top() {
        const DOCK: i32 = 12;
        let desk = FakeDesk::new();
        let area = |x| Rect::new(x, 0.0, 100.0, 100.0);
        desk.open_window(1, EDITOR, area(0.0));
        desk.open_window(2, CHAT, area(50.0));
        let front = |app| Scope::Screen { front: Some(app) };
        let app_there = |scope, x| app_there(&desk, scope, Point::new(x, 50.0));
        assert_eq!(app_there(front(EDITOR), 75.0), Some(CHAT));
        assert_eq!(app_there(front(EDITOR), 25.0), Some(EDITOR));
        assert_eq!(app_there(front(EDITOR), 500.0), Some(EDITOR), "no window is there");
        assert_eq!(app_there(Scope::Screen { front: None }, 500.0), None);
        desk.float_window(3, DOCK, area(0.0));
        assert_eq!(app_there(front(EDITOR), 75.0), Some(DOCK), "whatever floats there");
        assert_eq!(
            app_there(Scope::App(CHAT), 75.0),
            Some(CHAT),
            "the only app that matters"
        );
        desk.let_through(3);
        assert_eq!(app_there(front(EDITOR), 75.0), Some(CHAT));
        let own = std::process::id() as i32;
        desk.open_window(4, own, area(0.0));
        assert_eq!(app_there(front(own), 25.0), Some(own), "also in one of Dardo");
    }

    #[test]
    fn a_click_in_the_control_center_is_no_answer_to_what_else_it_shows() {
        let song = FakeElement::new("AXStaticText").holding("Delete my number");
        let bluetooth = some("AXCheckBox", 40.0).titled("Bluetooth");
        let panel = some("AXWindow", 300.0).around(&[song, bluetooth]);
        let panel = panel.with("AXSubrole", Attribute::Text("AXSystemDialog".into()));
        let click_in = |bundle: &str| {
            let desk = FakeDesk::new();
            desk.open_window(1, EDITOR, DISPLAY.area);
            desk.open_app(CHAT, "Control Center", bundle);
            desk.float_window(2, CHAT, Rect::new(100.0, 100.0, 300.0, 300.0));
            desk.describe(CHAT, some("AXApplication", 900.0).around(std::slice::from_ref(&panel)));
            click_on(&desk, Scope::Screen { front: Some(EDITOR) }).unwrap()
        };
        let found = click_in("com.apple.controlcenter");
        assert_eq!((found.title.as_deref(), found.dialog), (Some("Bluetooth"), None));
        let found = click_in("org.example.chat");
        assert_eq!(
            found.dialog.as_deref(),
            Some("Delete my number"),
            "it may be a question"
        );
    }

    /// What the brain hears of a click on this in the settings: the role, the
    /// name and the value.
    fn click_in_ours(inside: &[Arc<FakeElement>]) -> (String, Option<String>, Option<String>) {
        let us = std::process::id() as i32;
        let window = some("AXWindow", 800.0).titled("Settings").around(inside);
        let desk = FakeDesk::new();
        desk.describe(us, some("AXApplication", 900.0).around(&[window]));
        let found = click_on(&desk, Scope::Screen { front: Some(us) }).unwrap();
        assert_eq!(found.app.as_deref(), Some(itself::BUNDLE));
        let name = found.title.or(found.label).or(found.placeholder);
        (found.role, name, found.value)
    }

    #[test]
    fn a_click_in_a_window_of_dardo_always_says_what_it_is_on() {
        let labelled = |role: &str, label: &str| some(role, 40.0).with("AXDescription", Attribute::Text(label.into()));
        let told = |role: &str, name: &str, value: &str| {
            let some = |text: &str| Some(text.to_string()).filter(|text| !text.is_empty());
            (role.to_string(), some(name), some(value))
        };
        let switch = labelled("AXCheckBox", "Live").with("AXValue", Attribute::Number(1.0));
        let button = labelled("AXButton", "Delete all");
        let stepper = labelled("AXIncrementor", "Seconds to cancel").with("AXValue", Attribute::Number(3.0));
        let search = labelled("AXTextField", "Search").holding("a secret");
        let entry = some("AXRow", 60.0).around(&[some("AXCell", 50.0).around(&[some("AXStaticText", 20.0)])]);
        let close = some("AXButton", 14.0).with("AXSubrole", Attribute::Text("AXCloseButton".into()));
        for (inside, expected) in [
            (vec![switch], told("AXCheckBox", "Live", "1")),
            (vec![button], told("AXButton", "Delete all", "")),
            (vec![stepper], told("AXIncrementor", "Seconds to cancel", "")),
            (vec![search], told("AXTextField", "Search", "")),
            (vec![entry], told("AXCell", "", "")),
            (vec![close], told("AXWindow", "", "")),
            (vec![some(icons::ROLE, 20.0)], told(icons::ROLE, "", "")),
            (vec![], told("AXWindow", "Settings", "")),
        ] {
            assert_eq!(click_in_ours(&inside), expected);
        }
        let us = std::process::id() as i32;
        let silent = click_on(&FakeDesk::new(), Scope::App(us)).unwrap();
        assert_eq!(
            (&*silent.role, silent.app.as_deref()),
            ("AXUnknown", Some(itself::BUNDLE))
        );
    }

    #[test]
    fn an_icon_in_the_menu_bar_has_the_name_it_was_found_by() {
        let icon = some(icons::ROLE, 30.0).holding("3 unread");
        let bar = FakeElement::new("AXMenuBar")
            .of(CHAT)
            .around(std::slice::from_ref(&icon));
        let app = some("AXApplication", 900.0).of(CHAT).around(&[icon]);
        let desk = FakeDesk::new();
        desk.open_app(CHAT, "Chat", "org.example.chat");
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.show_menu_bar(1, Rect::new(0.0, 100.0, 1440.0, 30.0));
        desk.describe(CHAT, app.with("AXExtrasMenuBar", Attribute::Element(bar)));
        let found = click_on(&desk, Scope::Screen { front: Some(EDITOR) }).unwrap();
        assert_eq!((found.title.as_deref(), found.value), (Some("Chat"), None));
        assert_eq!(found.app, None, "Return does nothing in an icon");
    }

    #[test]
    fn a_click_on_an_icon_presses_its_button() {
        let button = some("AXButton", 40.0).titled("Delete account");
        let found = click(button.around(&[some("AXImage", 20.0)])).unwrap();
        assert_eq!(
            (&*found.role, found.title.as_deref()),
            ("AXButton", Some("Delete account"))
        );
        assert_eq!((found.x, found.y, found.w, found.h), (50, 50, 20, 20), "in the picture");
        assert_eq!((found.ancestor, found.dialog), (None, None));
    }

    #[test]
    fn a_button_that_is_greyed_out_says_so() {
        let button = || some("AXButton", 20.0).titled("Download");
        let off = button().with("AXEnabled", Attribute::Flag(false));
        let enabled = [button(), off].map(|button| click(button).unwrap().enabled);
        assert_eq!(enabled, [None, Some(false)]);
    }

    #[test]
    fn a_button_without_a_name_goes_by_the_group_it_is_in() {
        let inner = |button| some("AXGroup", 100.0).around(&[button]);
        let named = some("AXGroup", 200.0).titled("Delete the project");
        let found = click(named.around(&[inner(some("AXButton", 20.0))]));
        assert_eq!(found.unwrap().ancestor.as_deref(), Some("Delete the project"));
        assert_eq!(click(inner(some("AXButton", 20.0))), None, "the window says nothing");
    }

    #[test]
    fn the_dialog_around_it_says_what_an_ok_is_for() {
        let question = FakeElement::new("AXStaticText").with("AXValue", Attribute::Text("Delete it?".into()));
        let ok = some("AXButton", 20.0).titled("OK");
        let found = click(some("AXSheet", 300.0).around(&[question, ok]));
        assert_eq!(found.unwrap().dialog.as_deref(), Some("Delete it?"));
    }

    #[test]
    fn what_is_written_there_is_nobodys_business() {
        let field = |role| {
            some(role, 20.0)
                .titled("Note")
                .with("AXValue", Attribute::Text("Dear Ana".into()))
        };
        for role in ["AXTextArea", "AXSecureTextField"] {
            let found = click(field(role)).unwrap();
            assert_eq!((&*found.role, found.title.as_deref()), (role, Some("Note")));
            assert_eq!(found.value, None);
            let found = click(field(role).titled("")).unwrap();
            assert_eq!((&*found.role, found.title), (role, None), "it takes text all the same");
        }
        assert_eq!(
            click(field("AXStaticText")),
            None,
            "nobody knows what a click on it does"
        );
    }

    #[test]
    fn of_a_field_for_a_card_it_says_whether_something_is_there() {
        let field = |holds: &str| some("AXTextField", 20.0).titled("Card number").holding(holds);
        let told = |holds: &str| {
            let found = click(field(holds)).unwrap();
            assert_eq!((found.title.as_deref(), found.value), (Some("Card number"), None));
            found.hidden
        };
        assert_eq!(told("4242 4242 4242 4242"), Some(Hidden::Filled));
        assert_eq!(told(""), Some(Hidden::Empty));
    }
}
