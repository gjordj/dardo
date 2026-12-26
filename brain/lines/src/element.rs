//! The elements of an app that a line can name by number.

use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use dardo_protocol::brain::{AxElement, Hidden};
use dardo_text::card::without_cards;
use dardo_text::text::{is_format_char, is_printable_char, lower, prefix, squash};

use crate::itself;
use crate::place::{Area, Point};
use crate::quotes::quote;
use crate::way::way;

const MAX_WORDS: usize = 200;
const MAX_ROLE: usize = 64;
/// Of a name in a sentence.
const MAX_NAME: usize = 80;
/// Of a value after a name.
const MAX_VALUE: usize = 60;
/// In the place of the number of a card.
const A_CARD: &str = "(the number of a card)";
/// What is listed first because it is open over the rest.
const LAYERS: [&str; 4] = ["menu", "popover", "sheet", "dialog"];

/// The roles of what a text goes into, on a Mac and then on a PC. A password is none of them: it has a role of its own,
/// which is that of the Mac everywhere.
#[rustfmt::skip]
pub const TEXT_FIELDS: [&str; 6] = ["AXTextField", "AXTextArea", "AXSearchField", "AXComboBox", "field", "combobox"];

/// What an app says about one of its elements. These words are the app's: they are shown in quotes, and nobody does
/// what they say. Empty is what it does not say.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    /// `AXButton` on a Mac, `button` elsewhere.
    pub role: String,
    pub title: String,
    pub label: String,
    pub placeholder: String,
    pub help: String,
    pub id: String,
    pub value: String,
    /// Nobody is told what is in it, only whether something is: the number of a card. Then it has no value.
    pub hidden: Option<Hidden>,
    /// The nearest thing around it that has a name.
    pub ancestor: String,
    /// Title and text of the dialog, sheet or alert it is in.
    pub dialog: String,
    /// The open menu, popover, sheet or dialog it is in.
    pub layer: String,
    pub is_disabled: bool,
    /// The bundle id of the app it belongs to. On Windows and Linux the file name of its program, without ".exe".
    pub app: String,
    /// Of what has the keys: whether what is typed goes into a text there. `None`: its app does not say.
    pub takes_text: Option<bool>,
    /// Of a command in a closed menu: `cmd+s`, which does the same.
    pub keys: String,
    /// Of a control with texts in it the first one: "Deliveries" of a row that says "12 Elm Street" below that.
    pub first_text: String,
    /// Of a field that takes a text: a web page has it, and can call it what it likes. Not every app says so.
    pub is_in_a_page: bool,
    /// In pixels of the picture.
    pub area: Area,
}

impl Element {
    /// With nothing in its words that cannot be seen. `None`: it has no role.
    pub fn read(told: AxElement) -> Option<Element> {
        let role = clean(&told.role);
        let words = |words: Option<String>| words.map(|words| clean(&words)).unwrap_or_default();
        (!role.is_empty()).then(|| Element {
            role: prefix(&role, MAX_ROLE).to_owned(),
            title: words(told.title),
            label: words(told.label),
            placeholder: words(told.placeholder),
            help: words(told.help),
            id: words(told.id),
            value: words(told.value.filter(|_| told.hidden.is_none())),
            hidden: told.hidden,
            ancestor: words(told.ancestor),
            dialog: words(told.dialog),
            layer: told
                .layer
                .filter(|layer| LAYERS.contains(&layer.as_str()))
                .unwrap_or_default(),
            is_disabled: told.enabled == Some(false),
            app: words(told.app),
            takes_text: told.takes_text,
            keys: words(told.keys),
            first_text: words(told.first_text),
            is_in_a_page: told.in_page == Some(true),
            area: Area {
                x: told.x,
                y: told.y,
                w: told.w,
                h: told.h,
            },
        })
    }

    /// `button` for `AXButton`.
    pub fn kind(&self) -> String {
        match lower(self.role.strip_prefix("AX").unwrap_or(&self.role)) {
            kind if kind.is_empty() => "element".into(),
            kind => kind,
        }
    }

    /// What it shows, or the best that says what it is. Empty when nothing does.
    pub fn name(&self) -> &str {
        self.own_names().next().unwrap_or("")
    }

    /// Every name it goes by: a button that shows "🗑" may have the id "delete-button". One without any goes by the
    /// nearest name around it.
    pub fn names(&self) -> Vec<&str> {
        let own: Vec<&str> = self.own_names().collect();
        match own.is_empty() && !self.ancestor.is_empty() {
            true => vec![&self.ancestor],
            false => own,
        }
    }

    fn own_names(&self) -> impl Iterator<Item = &str> {
        let names = [&self.title, &self.label, &self.placeholder, &self.help, &self.id];
        names.into_iter().map(String::as_str).filter(|name| !name.is_empty())
    }

    /// Of a command in a closed menu, as `choose` takes it.
    pub fn way(&self) -> String {
        way(&[self.ancestor.clone(), self.title.clone()])
    }

    /// `None`: nobody said which.
    pub fn app(&self) -> Option<&str> {
        Some(self.app.as_str()).filter(|app| !app.is_empty())
    }

    /// It is in a window of Dardo itself.
    pub fn is_own(&self) -> bool {
        self.app == itself::BUNDLE
    }

    /// Nothing about it has changed. Whether it is in a page only the list of a window says, and nobody who is asked what
    /// lies at one place.
    pub fn is_as_it_was(&self, then: &Element) -> bool {
        let then = Element {
            is_in_a_page: self.is_in_a_page,
            ..then.clone()
        };
        *self == then
    }

    /// Of a switch, when its app says it.
    pub fn is_on(&self) -> Option<bool> {
        match (self.role.as_str(), self.value.as_str()) {
            ("AXCheckBox", "1") => Some(true),
            ("AXCheckBox", "0") => Some(false),
            _ => None,
        }
    }

    /// Its name, no longer than a sentence can take.
    pub fn short_name(&self) -> &str {
        prefix(self.name(), MAX_NAME)
    }

    /// `textfield "To" = "Ana"`. `longest`: of the name.
    pub(crate) fn with_value(&self, longest: usize) -> String {
        let mut out = self.kind();
        if !self.name().is_empty() {
            out += &format!(" {}", quote(prefix(self.name(), longest)));
        }
        match self.hidden {
            Some(Hidden::Filled) => out += " (filled, hidden)",
            Some(Hidden::Empty) => out += " (empty)",
            None => {}
        }
        if !self.value.is_empty() && self.value != self.name() {
            out += &format!(" = {}", quote(prefix(&self.value, MAX_VALUE)));
        }
        out
    }

    /// Of a list without a name: what is chosen in it tells it from the others.
    pub fn choice(&self) -> Option<&str> {
        let is_nameless = self.role == "AXPopUpButton" && self.name().is_empty();
        Some(prefix(&self.value, MAX_VALUE)).filter(|says| is_nameless && !says.is_empty())
    }

    /// `button "Send"`, or `button in "Message actions"` when it has no name, or
    /// `popupbutton = "France" in "Address"`.
    pub fn describe(&self) -> String {
        let kind = match self.choice() {
            Some(choice) => format!("{} = {}", self.kind(), quote(choice)),
            None => self.kind(),
        };
        match (self.short_name(), self.ancestor.as_str()) {
            ("", "") => kind,
            ("", ancestor) => format!("{kind} in {}", quote(prefix(ancestor, MAX_NAME))),
            (name, _) => format!("{kind} {}", quote(name)),
        }
    }
}

/// One line of what can be seen: "Se\u{200b}nd" is Send. Without the numbers of cards, wherever an app shows one.
pub fn clean(words: &str) -> String {
    let seen = words.chars().filter_map(|c| match c {
        _ if is_printable_char(c) => Some(c),
        _ if is_format_char(c) => None,
        _ => Some(' '),
    });
    let line = squash(&seen.collect::<String>());
    prefix(&without_cards(&line, A_CARD), MAX_WORDS).to_owned()
}

/// The elements that the model was shown, by number.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Elements {
    /// The app's name for this list. A line that uses an element of it carries the name back.
    pub list: String,
    pub rows: Vec<(u32, Arc<Element>)>,
}

impl Elements {
    pub fn numbered(&self, number: u32) -> Option<Target> {
        self.rows.iter().find(|(n, _)| *n == number).map(|row| self.target(row))
    }

    /// The smallest one there: a button, and not the group that it is in.
    pub fn at(&self, point: Point) -> Option<Target> {
        let there = self.rows.iter().filter(|(_, element)| element.area.contains(point));
        let smallest = there.min_by_key(|(_, element)| element.area.w.saturating_mul(element.area.h));
        smallest.map(|row| self.target(row))
    }

    fn target(&self, (number, element): &(u32, Arc<Element>)) -> Target {
        Target {
            list: self.list.clone(),
            number: *number,
            element: element.clone(),
        }
    }
}

/// An element that a line names. In the line it is `#3`.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub list: String,
    pub number: u32,
    /// As it was in that list.
    pub element: Arc<Element>,
}

impl Display for Target {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(role: &str) -> Element {
        Element {
            role: role.into(),
            ..Element::default()
        }
    }

    #[test]
    fn it_goes_by_its_names_or_by_what_is_around_it() {
        let trash = Element {
            title: "🗑".into(),
            id: "delete-button".into(),
            ancestor: "Files".into(),
            ..element("AXButton")
        };
        assert_eq!((trash.name(), trash.names()), ("🗑", vec!["🗑", "delete-button"]));
        assert_eq!(trash.describe(), "button \"🗑\"");
        let nameless = Element {
            ancestor: "Message \"actions\"".into(),
            ..element("AXButton")
        };
        assert_eq!((nameless.name(), nameless.names()), ("", vec!["Message \"actions\""]));
        assert_eq!(nameless.describe(), "button in \"Message \\\"actions\\\"\"");
        assert_eq!(
            (element("field").describe(), element("AX").describe()),
            ("field".into(), "element".into())
        );
        let long = Element {
            label: "é".repeat(100),
            ..element("AXLink")
        };
        assert_eq!(long.describe(), format!("link \"{}\"", "é".repeat(80)));
    }

    /// Nobody can tell two of them apart by "popupbutton in Address".
    #[test]
    fn a_list_without_a_name_says_what_is_chosen_in_it() {
        let list = |title: &str, value: &str, ancestor: &str| Element {
            title: title.into(),
            value: value.into(),
            ancestor: ancestor.into(),
            ..element("AXPopUpButton")
        };
        for (list, told) in [
            (list("", "France", "Address"), r#"popupbutton = "France" in "Address""#),
            (list("", "France", ""), r#"popupbutton = "France""#),
            (list("", "", "Address"), r#"popupbutton in "Address""#),
            (list("Country", "France", ""), r#"popupbutton "Country""#),
        ] {
            assert_eq!(list.describe(), told);
        }
        let typed = Element {
            value: "Ana".into(),
            ..element("AXTextField")
        };
        assert_eq!(typed.describe(), "textfield", "nor what somebody writes");
    }

    #[test]
    fn a_role_is_read_as_everywhere_in_this_program() {
        // A capital only since Unicode 16.
        assert_eq!(element("AX\u{1c89}Button").kind(), "\u{1c89}button");
    }

    #[test]
    fn what_an_app_says_is_cleaned() {
        let told = AxElement {
            role: " AXButton\n".into(),
            title: Some("Se\u{200b}nd\u{7}now".into()),
            help: Some(" \t".into()),
            value: Some("x".repeat(500)),
            layer: Some("window".into()),
            enabled: Some(false),
            app: Some("com.apple.Notes".into()),
            takes_text: Some(false),
            first_text: Some("Send\n".into()),
            x: 5,
            ..AxElement::default()
        };
        let element = Element::read(told).unwrap();
        assert_eq!(
            (element.app(), Element::default().app()),
            (Some("com.apple.Notes"), None)
        );
        assert_eq!(
            (&*element.role, &*element.title, &*element.help),
            ("AXButton", "Send now", "")
        );
        assert_eq!((element.value.len(), &*element.layer, element.area.x), (200, "", 5));
        assert_eq!((&*element.first_text, element.name()), ("Send", "Send now"));
        assert!(element.is_disabled && element.takes_text == Some(false));
        assert!(!element.is_own());
        let own = Element {
            app: itself::BUNDLE.into(),
            ..element
        };
        assert!(own.is_own());
        for (role, value, is_on) in [
            ("AXCheckBox", "1", Some(true)),
            ("AXCheckBox", "0", Some(false)),
            ("AXCheckBox", "", None),
            ("AXTextField", "1", None),
        ] {
            let element = Element {
                role: role.into(),
                value: value.into(),
                ..Element::default()
            };
            assert_eq!(element.is_on(), is_on, "{role} {value:?}");
        }
        assert_eq!(Element::read(AxElement::default()), None, "it has no role");
    }

    #[test]
    fn a_field_is_in_a_page_only_when_its_app_says_so() {
        for (in_page, is_in_a_page) in [(Some(true), true), (Some(false), false), (None, false)] {
            let told = AxElement {
                role: "AXTextField".into(),
                in_page,
                ..AxElement::default()
            };
            assert_eq!(Element::read(told).unwrap().is_in_a_page, is_in_a_page, "{in_page:?}");
        }
    }

    /// They said yes to a field of a page, and nothing was done there.
    #[test]
    fn it_is_as_it_was_whoever_was_asked() {
        let at_its_place = Element {
            role: "AXTextField".into(),
            label: "Search".into(),
            ..Element::default()
        };
        let in_the_list = Element {
            is_in_a_page: true,
            ..at_its_place.clone()
        };
        let another = Element {
            label: "Number".into(),
            ..at_its_place.clone()
        };
        assert!(at_its_place.is_as_it_was(&in_the_list) && in_the_list.is_as_it_was(&at_its_place));
        assert!(!another.is_as_it_was(&in_the_list) && !another.is_as_it_was(&at_its_place));
    }
}
