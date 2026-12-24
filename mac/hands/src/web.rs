//! The page that a window of a browser shows, the field that has its address, and
//! whether another page is on its way.

use std::collections::VecDeque;
use std::time::Instant;

use dardo_system::{Attribute, Handle};

use crate::address::is_written_so;
use crate::tabs::{AppWindow, named_windows_of, tabs_in};

/// What the page of a window can be in.
const AROUND_A_PAGE: [&str; 4] = ["AXGroup", "AXSplitGroup", "AXTabGroup", "AXScrollArea"];

/// What the field can be in: it is beside the page.
const AROUND_THE_FIELD: [&str; 3] = ["AXGroup", "AXSplitGroup", "AXToolbar"];

/// Some open a list as well.
const BUTTONS: [&str; 3] = ["AXButton", "AXPopUpButton", "AXMenuButton"];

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

/// What a window of a browser says as long as no other page is on its way there:
/// elements, an attribute of each, and what that holds.
pub struct AtRest(Vec<(Handle, &'static str, String)>);

impl AtRest {
    /// Nothing at all when its page still loads, or nobody said so until then.
    pub fn of(window: &Handle, until: Instant) -> AtRest {
        // Safari says it of the page that it leaves.
        let page = first(window, &AROUND_A_PAGE, until, |_, role| role == "AXWebArea");
        let loaded = page.and_then(|page| Some((page.text("AXLoaded")?, page)));
        let Some((loaded, page)) = loaded.filter(|(loaded, _)| loaded == "1") else {
            return AtRest(Vec::new());
        };
        // Chrome says there that it has loaded until the other one is there. Its
        // button that loads a page again stops the one on its way, and has other
        // words meanwhile. What stands behind the address may change them any time.
        let has_a_field =
            |bar: &Handle| first(bar, &AROUND_THE_FIELD, until, |_, role| role == "AXTextField").is_some();
        let bar = first(window, &AROUND_THE_FIELD, until, |element, role| {
            role == "AXToolbar" && has_a_field(element)
        });
        let buttons = bar.iter().flat_map(|bar| bar.children()).map_while(|element| {
            let mut read = element.read(&["AXRole", "AXHelp"]).into_iter();
            let mut text = || read.next().flatten().and_then(Attribute::text).unwrap_or_default();
            let (role, says) = (text(), text());
            BUTTONS.contains(&&*role).then_some((element, "AXHelp", says))
        });
        AtRest([(page, "AXLoaded", loaded)].into_iter().chain(buttons).collect())
    }

    /// Whether it says something else by now.
    pub fn is_over(&self) -> bool {
        let says_else = |(element, name, said): &(Handle, &str, String)| {
            let says = element.text(name);
            says.is_some_and(|says| says != *said)
        };
        self.0.iter().any(says_else)
    }
}

/// The page that something is on. In a frame of it there is another one.
pub fn page_around(element: &Handle) -> Option<Handle> {
    let around = element.clone().outwards();
    let pages = around.filter(|(_, facts)| facts.role == "AXWebArea");
    pages.last().map(|(page, _)| page)
}

/// Whether no window has this page any more. Chrome keeps the one that was left
/// for the way back, and it goes on saying what was written in it.
pub fn was_left(page: &Handle) -> bool {
    matches!(page.ask(&["AXParent"]).remove(0), Ok(None))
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

    use dardo_system::Unanswered;
    use dardo_system::testing::FakeElement;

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

    /// Each says it in its way. The words are the same as before once it is over.
    #[test]
    fn a_browser_says_that_another_page_is_on_its_way() {
        let button = |says: &str| FakeElement::new("AXButton").with("AXHelp", text(says));
        let says = |button: &Arc<FakeElement>, words: &str| drop(button.clone().with("AXHelp", text(words)));
        let has_loaded = |page: &Arc<FakeElement>, it: bool| drop(page.clone().with("AXLoaded", Attribute::Flag(it)));
        let page = FakeElement::new("AXWebArea");
        has_loaded(&page, true);
        let (reload, star, blocker) = (button("Reload"), button("Bookmark"), button("Blocks 2"));
        let address = around(
            "AXGroup",
            &[FakeElement::new("AXTextField").holding(PAGE), star.clone()],
        );
        let bar = [button("Back"), reload.clone(), address, blocker.clone()];
        let bookmarks = around("AXToolbar", &[button("Trains")]);
        let bars = around("AXGroup", &[bookmarks, around("AXToolbar", &bar)]);
        let window: Handle = around("AXWindow", &[around("AXGroup", std::slice::from_ref(&page)), bars]);
        let at_rest = AtRest::of(&window, soon());
        assert!(!at_rest.is_over());
        // As in Chrome.
        says(&reload, "Stop");
        assert!(at_rest.is_over());
        says(&reload, "Reload");
        // As in Safari.
        has_loaded(&page, false);
        assert!(at_rest.is_over());
        let loading = AtRest::of(&window, soon());
        has_loaded(&page, true);
        assert!(!at_rest.is_over());
        assert!(!loading.is_over(), "it was not at rest");
        // Behind the address.
        says(&star, "Edit");
        says(&blocker, "Blocks 3");
        assert!(!at_rest.is_over());
        reload.forget();
        assert!(!at_rest.is_over(), "nobody says so");
        let too_late = AtRest::of(&window, Instant::now());
        has_loaded(&page, false);
        assert!(!too_late.is_over());
    }

    #[test]
    fn a_page_that_no_window_has_was_left() {
        let field = FakeElement::new("AXTextField");
        let frame = around("AXWebArea", &[around("AXGroup", std::slice::from_ref(&field))]);
        let page = around("AXWebArea", &[frame]);
        let window: Handle = around("AXWindow", &[around("AXGroup", std::slice::from_ref(&page))]);
        assert!(page_around(&window).is_none());
        let found = page_around(&(field as Handle)).unwrap();
        assert!(found.is(&*page), "the frame is in it");
        assert!(!was_left(&found));
        page.leave();
        assert!(was_left(&found));
        let _ = page.silent_on("AXParent", Unanswered::NoReply);
        assert!(!was_left(&found), "nobody says so");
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
