//! Every password field in the windows of an app, also those without the
//! keys. As many as can be found: an app that hides one hides it from here.

use dardo_system::{Facts, Handle, Rect};

use super::ask::{WEB_AREA, area, ask, elements, kind};
use super::shown::Shown;
use crate::budget::Budget;

pub(super) const ELEMENTS: usize = 1500;

/// `shown`: those from before. The ones that are found now go there.
pub(super) fn scan(app: &Handle, mut budget: Budget, shown: &Shown) -> Vec<Rect> {
    shown.forget_the_gone(app.pid());
    let mut fields = Vec::new();
    let mut left: Vec<(Option<Handle>, Vec<Handle>)> = vec![(None, app.windows())];
    while let Some((page, siblings)) = left.pop() {
        let (mut pages, mut others) = (Vec::new(), Vec::new());
        for element in siblings {
            if !budget.take() {
                return fields;
            }
            let names = ["AXRole", "AXSubrole", "AXPosition", "AXSize", "AXChildren"];
            let [role, subrole, position, size, children] = ask(&element, names);
            let kind = kind(role.or(Ok(None)), subrole.or(Ok(None))).unwrap_or_default();
            // The nearest one around it, or else its window.
            let page = match &page {
                Some(page) if kind.role != WEB_AREA => page.clone(),
                _ => element.clone(),
            };
            // What it is called is asked of the few that can be one.
            let facts = (kind.is_secret() || kind.can_hide()).then(|| element.facts()).flatten();
            let facts = facts.map(|facts| shown.as_it_was(&element, facts));
            if kind.is_secret() || facts.as_ref().is_some_and(Facts::is_secret) {
                fields.extend(area(position, size).ok().flatten());
                if let Some(facts) = facts {
                    shown.note(&page, &element, facts);
                }
                continue;
            }
            let children = elements(children).ok().flatten().unwrap_or_default();
            match kind.role == WEB_AREA {
                true => pages.push((Some(page), children)),
                false => others.push((Some(page), children)),
            }
        }
        // The last ones are next: passwords are asked for in pages, and what
        // is around them can use up the budget.
        left.extend(others);
        left.extend(pages);
    }
    fields
}

#[cfg(test)]
mod tests {
    use std::slice;
    use std::sync::Arc;

    use dardo_system::testing::FakeElement;
    use dardo_system::{Attribute, Unanswered};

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
        scan(app, Budget::new(ELEMENTS, &never), &Shown::new())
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
        let look = |elements| scan(&app, Budget::new(elements, &never), &Shown::new());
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
            scan(&app, Budget::new(ELEMENTS, &never), &shown)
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

    #[test]
    fn only_of_what_can_be_a_password_is_it_asked_what_it_is_called() {
        let (button, area) = (FakeElement::new("AXButton"), FakeElement::new("AXTextArea"));
        let field = plain(1.0);
        scan_all(&app(&[web(&[button.clone(), area.clone(), field.clone()])]));
        assert_eq!((button.reads(), area.reads(), field.reads()), (1, 1, 2));
        assert!(!button.was_asked("AXTitle") && field.was_asked("AXTitle"));
    }
}
