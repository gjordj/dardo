//! The page that a window of a browser shows, and the field that has its
//! address.

use std::collections::VecDeque;
use std::time::Instant;

use freefall_system::{Attribute, Handle};

use crate::address::is_written_so;
use crate::tabs::{AppWindow, named_windows_of, tabs_in};

/// What the page of a window can be in.
const AROUND_A_PAGE: [&str; 4] = ["AXGroup", "AXSplitGroup", "AXTabGroup", "AXScrollArea"];

/// What the field can be in: it is beside the page.
const AROUND_THE_FIELD: [&str; 3] = ["AXGroup", "AXSplitGroup", "AXToolbar"];

/// The most elements to look at. In Chrome and in Safari it is one of the first
/// fifty.
const MOST: usize = 150;

/// The windows of a browser with the page that each shows, the front one first,
/// as far as it tells until then.
pub fn browser_windows_of(app: &Handle, until: Instant) -> Vec<AppWindow> {
    let mut windows = named_windows_of(app, until);
    for window in &mut windows {
        window.page = address_in(&window.window, until);
    }
    for window in &mut windows {
        window.tabs = tabs_in(&window.window, until);
    }
    windows
}

/// The address of the page it shows. `None`: it shows none, or its app did not
/// say so until then.
pub fn address_in(window: &Handle, until: Instant) -> Option<String> {
    // Chrome says it of the window. Safari says it only of the page.
    let of_the_page = || {
        let page = first(window, &AROUND_A_PAGE, until, |_, role| role == "AXWebArea")?;
        page.text("AXURL")
    };
    window.text("AXDocument").or_else(of_the_page)
}

/// The field that shows this address, which is that of the page. While somebody
/// writes in it, it shows another.
pub fn field_with(address: &str, window: &Handle, until: Instant) -> Option<Handle> {
    first(window, &AROUND_THE_FIELD, until, |element, role| {
        let is_field = role == "AXTextField" && element.text("AXSubrole").as_deref() != Some("AXSecureTextField");
        is_field && element.value().is_some_and(|written| is_written_so(address, &written))
    })
}

/// The first one that is it, from the outside to the inside. No page is walked:
/// it can have thousands of elements.
fn first(window: &Handle, holders: &[&str], until: Instant, is_it: impl Fn(&Handle, &str) -> bool) -> Option<Handle> {
    let mut left = VecDeque::from([window.clone()]);
    let mut looked = 0;
    while let Some(holder) = left.pop_front() {
        for element in holder.children() {
            if looked == MOST || Instant::now() >= until {
                return None;
            }
            looked += 1;
            let role = element.get("AXRole").and_then(Attribute::text).unwrap_or_default();
            if is_it(&element, &role) {
                return Some(element);
            }
            if holders.contains(&&*role) {
                left.push_back(element);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use freefall_system::testing::FakeElement;

    use super::*;

    const PAGE: &str = "https://example.com/plan";

    fn text(text: &str) -> Attribute {
        Attribute::Text(text.into())
    }

    fn around(role: &str, children: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        FakeElement::new(role).around(children)
    }

    fn soon() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    fn address(window: Arc<FakeElement>) -> Option<String> {
        address_in(&(window as Handle), soon())
    }

    /// As Safari has it on macOS 27: the page is under a bar that has no tabs.
    fn safari(inside: &[Arc<FakeElement>]) -> (Arc<FakeElement>, Arc<FakeElement>) {
        let page = around("AXWebArea", inside).with("AXURL", text(PAGE));
        let field = FakeElement::new("AXTextField").holding(PAGE);
        let bar = around("AXToolbar", &[around("AXGroup", std::slice::from_ref(&field))]);
        let around_it = ["AXScrollArea", "AXGroup", "AXGroup", "AXTabGroup", "AXSplitGroup"];
        let pages = around_it.iter().fold(page, |inner, role| around(role, &[inner]));
        (around("AXWindow", &[bar, pages]), field)
    }

    #[test]
    fn a_window_says_which_page_it_shows_or_the_page_does() {
        let link = FakeElement::new("AXWebArea").with("AXURL", text("https://example.com/in-the-page"));
        assert_eq!(address(safari(std::slice::from_ref(&link)).0).as_deref(), Some(PAGE));
        assert_eq!(link.reads(), 0, "no page is walked");
        let (chrome, _) = safari(&[]);
        let chrome = chrome.with("AXDocument", text("https://example.com/of-the-window"));
        assert_eq!(address(chrome).as_deref(), Some("https://example.com/of-the-window"));
        assert_eq!(address(around("AXWindow", &[around("AXGroup", &[])])), None);
    }

    #[test]
    fn the_field_of_the_address_is_beside_the_page_and_holds_the_address() {
        let of_the_page = FakeElement::new("AXTextField").holding(PAGE);
        let (window, field) = safari(std::slice::from_ref(&of_the_page));
        let window: Handle = window;
        assert!(field_with(PAGE, &window, soon()).is_some_and(|found| found.is(&*field)));
        assert_eq!(of_the_page.reads(), 0);
        // As Chrome writes it.
        let field = field.holding("example.com/plan");
        assert!(field_with(PAGE, &window, soon()).is_some());
        // Somebody writes in it.
        let field = field.holding("river ba");
        assert!(field_with(PAGE, &window, soon()).is_none());
        let _ = field.holding(PAGE).with("AXSubrole", text("AXSecureTextField"));
        assert!(field_with(PAGE, &window, soon()).is_none(), "a password is not read");
    }

    #[test]
    fn it_gives_up_on_a_window_with_too_much_in_it_and_when_the_time_is_over() {
        let page = || FakeElement::new("AXWebArea").with("AXURL", text(PAGE));
        let many: Vec<_> = (0..MOST).map(|_| FakeElement::new("AXGroup")).collect();
        let all: Vec<_> = many.iter().cloned().chain([page()]).collect();
        assert_eq!(address(around("AXWindow", &all)), None);
        assert_eq!(address(around("AXWindow", &all[1..])).as_deref(), Some(PAGE));
        let window: Handle = around("AXWindow", &[page()]);
        assert_eq!(address_in(&window, Instant::now()), None);
    }
}
