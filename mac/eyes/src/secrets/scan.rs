//! Every field in the windows of an app that hides something, also those without the keys: passwords, what is of a card,
//! and codes that were sent. As many as can be found: an app that hides one hides it from here.

use std::collections::HashSet;

use dardo_lines::secrets::Secret;
use dardo_system::{Facts, Handle, Rect, Unanswered};

use super::ask::{WEB_AREA, area, ask, elements, kind};
use super::shown::{Field, Shown};
use super::tabs::Within;
use crate::budget::Budget;
use crate::closed::is_a_closed_page;

pub(super) const ELEMENTS: usize = 1500;

/// Those next to each other.
struct Siblings {
    /// Which window of the app they are in.
    window: usize,
    within: Within,
    elements: Vec<Handle>,
}

/// "Month", which says too little by itself.
struct Vague {
    window: usize,
    within: Within,
    element: Handle,
    /// Of a list only its kind and where it is: nobody has asked yet what it is called.
    facts: Facts,
}

/// Where they are that show dots. Those that can be read go to `shown`, and whoever takes a picture asks there where
/// they are at that moment. What is there from before counts. And whether one can be read that no picture knew of.
pub(super) fn scan(app: &Handle, mut budget: Budget, shown: &Shown) -> (Vec<Rect>, bool) {
    shown.forget_the_gone(app.pid());
    let mut names = shown.names(app.pid());
    let (mut areas, mut found, mut looked_into) = (vec![], vec![], vec![]);
    let (mut vague, mut with_a_card): (Vec<Vague>, _) = (vec![], HashSet::new());
    let windows = app.windows();
    // One that hangs tells of no window, and they are there all the same.
    let hangs = || matches!(app.ask(&["AXWindows"]).first(), Some(Err(Unanswered::NoReply)));
    let mut is_whole = !(windows.is_empty() && hangs());
    // The last one is next, and that is the one in front.
    let windows = windows.into_iter().enumerate().rev();
    let mut left: Vec<Siblings> = windows
        .map(|(window, element)| Siblings {
            window,
            within: Within::window(&element),
            elements: vec![element],
        })
        .collect();
    'all: while let Some(Siblings {
        window,
        within,
        elements: siblings,
    }) = left.pop()
    {
        let (mut pages, mut others) = (vec![], vec![]);
        for element in siblings {
            if !budget.take() {
                is_whole = false;
                break 'all;
            }
            let all = ["AXRole", "AXSubrole", "AXPosition", "AXSize", "AXChildren"];
            let [role, subrole, position, size, children] = ask(&element, all);
            let kind = Facts {
                area: area(position, size).ok().flatten(),
                ..kind(role.or(Ok(None)), subrole.or(Ok(None))).unwrap_or_default()
            };
            let is_page = kind.role == WEB_AREA;
            // The pages in a page are of the same place, or of no matter.
            if is_page && !within.is_in_a_page() {
                if is_a_closed_page(&element) {
                    found.push(Field::whole(within.on(&element), kind));
                    continue;
                }
                looked_into.push(element.clone());
            }
            let within = if is_page { within.on(&element) } else { within.clone() };
            // What does not answer is there all the same.
            is_whole &= !matches!(children, Err(Unanswered::NoReply));
            // What it is called is asked of the few that can hide something, and of a list only beside a card.
            let (place, has_dots) = (kind.area, kind.has_dots());
            let is_named = has_dots || kind.can_hide();
            let facts = is_named.then(|| names.of(&element, &kind)).flatten().unwrap_or(kind);
            let facts = shown.as_it_was(&element, facts);
            if let Some(hides) = facts.hides() {
                areas.extend(place.filter(|_| has_dots));
                if hides == Secret::Card {
                    with_a_card.insert(window);
                }
                found.push(Field::new(within, element, facts, !has_dots));
                continue;
            }
            if facts.is_list() || facts.may_be_of_a_card() {
                vague.push(Vague {
                    window,
                    within: within.clone(),
                    element: element.clone(),
                    facts,
                });
            }
            let elements = elements(children).ok().flatten().unwrap_or_default();
            let inside = Siblings {
                window,
                within,
                elements,
            };
            if is_page {
                pages.push(inside)
            } else {
                others.push(inside)
            }
        }
        // The last ones are next: passwords are asked for in pages, and what
        // is around them can use up the budget.
        left.extend(others);
        left.extend(pages);
    }
    vague.retain(|it| with_a_card.contains(&it.window));
    for Vague {
        within, element, facts, ..
    } in vague
    {
        let facts = match facts.is_list() {
            true => names.of(&element, &facts),
            false => Some(facts),
        };
        let facts = facts.filter(Facts::may_be_of_a_card);
        found.extend(facts.map(|facts| Field::new(within, element, facts.hiding(Secret::Card), true)));
    }
    let is_new = shown.saw(app.pid(), names, found, is_whole);
    if is_whole {
        shown.was_in(&looked_into);
    }
    (areas, is_new)
}

#[cfg(test)]
mod tests {
    use std::slice;
    use std::sync::Arc;

    use dardo_system::Attribute;
    use dardo_system::testing::FakeElement;

    use super::*;
    use crate::budget::testing::never;

    fn password(x: f64) -> Arc<FakeElement> {
        FakeElement::new("AXTextField")
            .with("AXSubrole", Attribute::Text("AXSecureTextField".into()))
            .placed(place(x))
    }

    fn place(x: f64) -> Rect {
        Rect::new(x, 10.0, 100.0, 20.0)
    }

    fn group(children: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        FakeElement::new("AXGroup").around(children)
    }

    fn app(windows: &[Arc<FakeElement>]) -> Handle {
        let windows = windows.iter().map(|window| window.clone() as Handle).collect();
        FakeElement::new("AXApplication").with("AXWindows", Attribute::Elements(windows))
    }

    fn scan_all(app: &Handle) -> Vec<Rect> {
        look_at(app, &Shown::new())
    }

    /// Those with dots, and then those that can be read.
    fn look_at(app: &Handle, shown: &Shown) -> Vec<Rect> {
        let (with_dots, _) = scan(app, Budget::new(ELEMENTS, &never), shown);
        with_dots.into_iter().chain(shown.open(app).unwrap()).collect()
    }

    #[test]
    fn password_fields_are_found_in_every_window() {
        let window = |children: &[Arc<FakeElement>]| FakeElement::new("AXWindow").around(children);
        let by_role = FakeElement::new("AXSecureTextField").placed(place(3.0));
        let plain = FakeElement::new("AXTextField").placed(place(9.0));
        let app = app(&[
            window(&[group(&[password(1.0), plain])]),
            window(&[password(2.0), by_role]),
        ]);
        let mut fields = scan_all(&app);
        fields.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(fields, [place(1.0), place(2.0), place(3.0)]);
        let bare: Handle = FakeElement::new("AXApplication");
        assert!(scan_all(&bare).is_empty());
    }

    #[test]
    fn a_silence_hides_no_other_field() {
        let role_unknown = password(1.0).silent_on("AXRole", Unanswered::NoReply);
        let nowhere = password(2.0).silent_on("AXPosition", Unanswered::NoReply);
        let hangs = group(&[]).silent_on("AXChildren", Unanswered::NoReply);
        let app = app(&[group(&[role_unknown, nowhere, hangs, password(4.0)])]);
        assert_eq!(scan_all(&app), [place(1.0), place(4.0)]);
    }

    #[test]
    fn nothing_in_a_password_field_is_read() {
        let letters = FakeElement::new("AXStaticText");
        scan_all(&app(&[password(1.0).around(slice::from_ref(&letters))]));
        assert_eq!(letters.reads(), 0);
    }

    #[test]
    fn pages_are_looked_at_before_what_is_around_them() {
        let page = FakeElement::new(WEB_AREA).around(&[group(&[password(1.0)])]);
        let bar = || group(&(0..50).map(|_| group(&[])).collect::<Vec<_>>());
        let app = app(&[group(&[bar(), page, bar()])]);
        // The window, the three in it, the group in the page and the field.
        let look = |elements| scan(&app, Budget::new(elements, &never), &Shown::new()).0;
        assert_eq!(look(6), [place(1.0)]);
        assert!(look(5).is_empty());
    }

    fn plain(x: f64) -> Arc<FakeElement> {
        FakeElement::new("AXTextField").placed(place(x))
    }

    fn web(children: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        FakeElement::new(WEB_AREA).around(children)
    }

    #[test]
    fn a_plain_field_that_is_called_a_password_is_one() {
        let text = |text: &str| Attribute::Text(text.into());
        let app = app(&[web(&[
            plain(1.0).with("AXPlaceholderValue", text("Your password")),
            plain(2.0).with("AXDOMIdentifier", text("new-password")),
            plain(3.0).titled("Email"),
            FakeElement::new("AXTextArea").titled("Password").placed(place(4.0)),
            plain(5.0).titled("Password").with("AXSubrole", text("AXSearchField")),
        ])]);
        let mut fields = scan_all(&app);
        fields.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(fields, [place(1.0), place(2.0)]);
    }

    #[test]
    fn a_password_that_its_page_shows_is_one_until_that_page_is_gone() {
        let shown = Shown::new();
        let look = |page: &Arc<FakeElement>| {
            let app = app(&[FakeElement::new("AXWindow").around(slice::from_ref(page))]);
            look_at(&app, &shown)
        };
        let field = password(1.0);
        let page = web(slice::from_ref(&field));
        assert_eq!(look(&page), [place(1.0)]);
        let _ = field.with("AXSubrole", Attribute::Text(String::new()));
        assert_eq!(look(&page), [place(1.0)], "the same one, without its dots");
        let _ = page.clone().around(&[plain(1.0), plain(9.0)]);
        assert_eq!(look(&page), [place(1.0)], "another one in its place");
        let _gone = page.silent_on("AXRole", Unanswered::Failed);
        assert!(look(&web(&[plain(1.0)])).is_empty(), "the next page");
    }

    /// The next picture has it black, and nobody waits for that until the screen changes.
    #[test]
    fn one_that_can_be_read_is_new_when_the_last_look_did_not_find_it() {
        let shown = Shown::new();
        let look_at = |page: &Arc<FakeElement>, elements| {
            let app = app(slice::from_ref(page));
            scan(&app, Budget::new(elements, &never), &shown).1
        };
        let (shop, news) = (web(&[plain(1.0).titled("Card number")]), web(&[]));
        assert!(look_at(&shop, ELEMENTS));
        assert!(!look_at(&shop, ELEMENTS), "the pictures know it");
        assert!(!look_at(&news, ELEMENTS));
        assert!(look_at(&shop, ELEMENTS), "its tab is back");
        assert!(!look_at(&shop, 1));
        assert!(look_at(&shop, ELEMENTS), "nobody came to it the last time");

        // One with dots is black where this look found it, and no news when its page shows it.
        let field = password(2.0);
        let page = web(slice::from_ref(&field));
        assert!(!look_at(&page, ELEMENTS));
        let _ = field.with("AXSubrole", Attribute::Text(String::new()));
        assert!(!look_at(&page, ELEMENTS));
    }

    fn list(name: &str, x: f64) -> Arc<FakeElement> {
        FakeElement::new("AXPopUpButton").titled(name).placed(place(x))
    }

    #[test]
    fn what_is_of_a_card_is_found_also_where_each_field_is_a_page_of_its_own() {
        let frame = |field: Arc<FakeElement>| web(&[group(&[field])]);
        let window = |children: &[Arc<FakeElement>]| FakeElement::new("AXWindow").around(children);
        let (number, elsewhere) = (plain(1.0).titled("Card number"), list("Month", 20.0));
        let form = web(&[
            plain(9.0).titled("Name on card"),
            frame(number),
            list("Month", 2.0),
            list("Country", 9.0),
            frame(plain(3.0).titled("Card")),
            // That of the house.
            plain(9.0).titled("Number"),
            frame(plain(4.0).titled("Security code")),
            plain(9.0).titled("Email"),
        ]);
        let app = app(&[
            window(&[form]),
            window(&[web(&[elsewhere.clone(), plain(21.0).titled("Card")])]),
        ]);
        let mut fields = scan_all(&app);
        fields.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(fields, [1.0, 2.0, 3.0, 4.0].map(place));
        assert!(!elsewhere.was_asked("AXTitle"), "there is no card in its window");
    }

    #[test]
    fn a_page_for_passwords_is_black_as_a_whole_until_another_is_in_its_place() {
        const VIEW: Rect = Rect::new(0.0, 100.0, 800.0, 500.0);
        let at = |address: &str| Attribute::Text(address.into());
        let shown = Shown::new();
        let site = FakeElement::new("AXButton").placed(place(1.0));
        // As long as all that is on it.
        let page = web(slice::from_ref(&site)).placed(Rect::new(0.0, -900.0, 800.0, 4000.0));
        let page = page.with("AXURL", at("chrome://password-manager/passwords"));
        let view = FakeElement::new("AXScrollArea")
            .placed(VIEW)
            .around(slice::from_ref(&page));
        let app = app(&[FakeElement::new("AXWindow").around(&[view, plain(9.0)])]);
        assert_eq!(look_at(&app, &shown), [VIEW]);
        assert_eq!(site.reads(), 0);
        let (on_it, beside): (Handle, Handle) = (site, plain(9.0));
        assert!(shown.is_on_a_closed_page(&on_it) && !shown.is_on_a_closed_page(&beside));
        let _ = page.with("AXURL", at("chrome://settings/privacy"));
        scan(&app, Budget::new(4, &never), &shown);
        assert_eq!(shown.open(&app), Ok(vec![VIEW]), "nobody has looked through all of it");
        assert!(look_at(&app, &shown).is_empty());
        assert!(!shown.is_on_a_closed_page(&on_it));
    }

    #[test]
    fn only_of_what_can_be_a_password_is_it_asked_what_it_is_called() {
        let (button, area) = (FakeElement::new("AXButton"), FakeElement::new("AXTextArea"));
        let field = plain(1.0);
        scan_all(&app(&[web(&[button.clone(), area.clone(), field.clone()])]));
        assert_eq!((button.reads(), area.reads(), field.reads()), (1, 1, 2));
        assert!(!button.was_asked("AXTitle") && field.was_asked("AXTitle"));
    }
}
