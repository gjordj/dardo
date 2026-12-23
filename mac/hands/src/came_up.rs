//! Which tab came up for which link that this program opened. It is in memory
//! only: no log and no record has it.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use freefall_system::{Desk, Handle};

use crate::address::is_same_page;
use crate::tabs::{AppWindow, Tab, shown_by, tabs_in};

/// How long a browser may take to show the tab of a link.
const COMES_WITHIN: Duration = Duration::from_secs(5);

const LOOK: Duration = Duration::from_millis(50);

/// How many tabs are remembered.
const MOST: usize = 50;

#[derive(Default)]
pub struct CameUp {
    tabs: Arc<Mutex<Vec<CameFor>>>,
    /// Whoever looks for a tab has a weak one, and ends when this one goes.
    looking: Arc<()>,
}

struct CameFor {
    link: String,
    tab: Handle,
}

impl CameUp {
    /// Finds the tab that comes up for this link in a browser that had these
    /// windows `before`. Nobody waits for it.
    pub fn look(&mut self, desk: Arc<dyn Desk>, browser: i32, link: &str, before: Vec<AppWindow>) {
        self.looking = Arc::default();
        let looking = Arc::downgrade(&self.looking);
        let (tabs, link) = (self.tabs.clone(), link.to_owned());
        thread::spawn(move || {
            let (browser, until) = (desk.glance(browser), Instant::now() + COMES_WITHIN);
            while looking.strong_count() > 0 && Instant::now() < until {
                if let Some(tab) = new_tab(&browser, &before, until) {
                    return remember(&mut all(&tabs), CameFor { link, tab });
                }
                thread::sleep(LOOK);
            }
        });
    }

    /// Whether nobody looks for a tab any more.
    pub fn is_known(&self) -> bool {
        Arc::weak_count(&self.looking) == 0
    }

    /// The last tab that came up for this link.
    pub fn tab_of(&self, link: &str) -> Option<Handle> {
        let tabs = all(&self.tabs);
        let came = tabs.iter().rev().find(|came| is_same_page(link, &came.link))?;
        Some(came.tab.clone())
    }
}

fn all(tabs: &Mutex<Vec<CameFor>>) -> MutexGuard<'_, Vec<CameFor>> {
    tabs.lock().unwrap_or_else(PoisonError::into_inner)
}

fn remember(tabs: &mut Vec<CameFor>, came: CameFor) {
    tabs.push(came);
    let too_many = tabs.len().saturating_sub(MOST);
    tabs.drain(..too_many);
}

/// The one tab of the front window that was not there before, once it is on.
fn new_tab(browser: &Handle, before: &[AppWindow], until: Instant) -> Option<Handle> {
    let front = shown_by(browser)?;
    let was_there = before.iter().find(|known| known.window.is(&*front));
    if was_there.is_some_and(|window| window.tab_on().is_none()) {
        // It did not name its tabs, and nobody can tell a new one from those.
        return None;
    }
    let is_known = |tab: &Tab| {
        let mut known = before.iter().flat_map(|window| &window.tabs);
        known.any(|known| known.button.is(&*tab.button))
    };
    let mut new = tabs_in(&front, until).into_iter().filter(|tab| !is_known(tab));
    match (new.next(), new.next()) {
        (Some(tab), None) if tab.is_on == Some(true) => Some(tab.button),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use freefall_system::Attribute;
    use freefall_system::testing::FakeElement;

    use super::*;
    use crate::tabs::windows_of;

    /// Has these tabs now, and the first one is on.
    fn has(window: &Arc<FakeElement>, tabs: &[&Arc<FakeElement>]) {
        for (i, tab) in tabs.iter().enumerate() {
            let _ = Arc::clone(tab).with("AXValue", Attribute::Flag(i == 0));
        }
        let tabs: Vec<_> = tabs.iter().map(|tab| Arc::clone(tab)).collect();
        let bar = FakeElement::new("AXTabGroup").around(&tabs);
        let _ = window.clone().around(&[bar]);
    }

    fn window(tabs: &[&Arc<FakeElement>]) -> Arc<FakeElement> {
        let window = FakeElement::new("AXWindow");
        has(&window, tabs);
        window
    }

    fn tab(name: &str) -> Arc<FakeElement> {
        FakeElement::new("AXRadioButton").titled(name)
    }

    fn browser(front: &Arc<FakeElement>) -> Handle {
        let app = FakeElement::new("AXApplication").with("AXMainWindow", Attribute::Element(front.clone()));
        app.with("AXWindows", Attribute::Elements(vec![front.clone()]))
    }

    fn soon() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    #[test]
    fn the_tab_of_a_link_is_the_only_new_one_and_it_is_on() {
        let [mail, news, plan, old] = ["Inbox", "News", "Plan", "Old"].map(tab);
        let front = window(&[&mail, &news]);
        let before = windows_of(&browser(&front), soon());
        let new = |tabs: &[&Arc<FakeElement>]| {
            has(&front, tabs);
            new_tab(&browser(&front), &before, soon())
        };
        assert!(new(&[&mail, &news]).is_none());
        assert!(new(&[&plan, &mail, &news]).is_some_and(|new| new.is(&*plan)));
        assert!(new(&[&mail, &news, &plan]).is_none(), "it is on its way");
        assert!(new(&[&plan, &old, &mail, &news]).is_none());
        // Another window, and one that opens as it was the last time.
        let new_in = |another| new_tab(&browser(&another), &before, soon());
        assert!(new_in(window(&[&plan])).is_some_and(|new| new.is(&*plan)));
        assert!(new_in(window(&[&plan, &old])).is_none());
    }

    #[test]
    fn a_window_that_did_not_name_its_tabs_has_no_new_one() {
        let front = window(&[]);
        let before = windows_of(&browser(&front), soon());
        has(&front, &[&tab("Inbox")]);
        assert!(new_tab(&browser(&front), &before, soon()).is_none());
    }

    #[test]
    fn so_many_are_remembered_and_the_last_one_for_a_link_counts() {
        let known = CameUp::default();
        let link = |i: usize| format!("https://example.com/{i}");
        let tabs: Vec<_> = (0..=MOST).map(|i| tab(&link(i))).collect();
        for (i, tab) in tabs.iter().enumerate() {
            let (link, tab) = (link(i), tab.clone());
            remember(&mut all(&known.tabs), CameFor { link, tab });
        }
        assert!(known.tab_of(&link(0)).is_none());
        assert!(known.tab_of(&link(1)).is_some_and(|tab| tab.is(&*tabs[1])));
        let (link, tab) = (link(1), tab("again"));
        let came = CameFor {
            link: link.clone(),
            tab: tab.clone(),
        };
        remember(&mut all(&known.tabs), came);
        assert!(known.tab_of(&link).is_some_and(|found| found.is(&*tab)));
    }
}
