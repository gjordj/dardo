//! A browser that a test plays: it goes from tab to tab, and somebody looks through the one in front or does not.

use std::sync::Arc;
use std::{iter, slice};

use dardo_system::testing::FakeElement;

use super::super::scan::{ELEMENTS, scan};
use super::super::shown::Shown;
use super::*;
use crate::budget::Budget;
use crate::budget::testing::never;

const WINDOW: Rect = Rect::new(0.0, 0.0, 800.0, 600.0);
/// Over the pages, at the top of the window.
const BAR: Rect = Rect::new(0.0, 0.0, 800.0, 100.0);
const VIEW: Rect = Rect::new(0.0, 100.0, 800.0, 500.0);
const NUMBER: Rect = Rect::new(50.0, 200.0, 300.0, 20.0);
const BESIDE: Rect = Rect::new(500.0, 200.0, 100.0, 20.0);
/// The same field, where no window is.
const ABOVE: Rect = Rect::new(50.0, -900.0, 300.0, 20.0);

/// With one window, and what was found in it.
struct Browser {
    app: Arc<FakeElement>,
    window: Arc<FakeElement>,
    shown: Shown,
}

impl Browser {
    fn new() -> Browser {
        let window = FakeElement::new("AXWindow").placed(WINDOW);
        let app = FakeElement::new("AXApplication").around(slice::from_ref(&window));
        let windows = Attribute::Elements(vec![window.clone()]);
        Browser {
            app: app.with("AXWindows", windows),
            window,
            shown: Shown::new(),
        }
    }

    /// This tab is in front from now on, and the others are in no window.
    fn shows(&self, tab: &Arc<FakeElement>) {
        let bar = FakeElement::new("AXToolbar").placed(BAR);
        // The last one lies over the others.
        let _ = self.window.clone().around(&[tab.clone(), bar]);
    }

    /// Somebody looks through so many elements at most.
    fn is_looked_through(&self, elements: usize) {
        let app: Handle = self.app.clone();
        scan(&app, Budget::new(elements, &never), &self.shown);
    }

    /// The same after that tab came to the front.
    fn goes_to(&self, tab: &Arc<FakeElement>) {
        self.shows(tab);
        self.is_looked_through(ELEMENTS);
    }

    /// What is black in a picture of this moment.
    fn hides(&self) -> Result<Vec<Rect>, Unanswered> {
        let app: Handle = self.app.clone();
        self.shown.open(&app)
    }
}

fn page(inside: &[Arc<FakeElement>]) -> Arc<FakeElement> {
    FakeElement::new(WEB_AREA).placed(VIEW).around(inside)
}

fn field(name: &str, place: Rect) -> Arc<FakeElement> {
    FakeElement::new("AXTextField").titled(name).placed(place)
}

/// Nothing in it hides anything, also where a field is in another tab.
fn news() -> Arc<FakeElement> {
    page(&[FakeElement::new("AXStaticText").placed(NUMBER)])
}

fn text(text: &str) -> Attribute {
    Attribute::Text(text.into())
}

#[test]
fn what_a_tab_hides_is_black_from_the_first_picture_on_when_it_comes_back() {
    let password = FakeElement::new("AXTextField").placed(BESIDE);
    let password = password.with("AXSubrole", text("AXSecureTextField"));
    let kept = page(&[]).with("AXURL", text("chrome://password-manager/passwords"));
    let tabs = [
        (page(&[field("Card number", NUMBER)]), NUMBER),
        (page(slice::from_ref(&password)), BESIDE),
        // Dardo does not look into it.
        (FakeElement::new("AXScrollArea").placed(VIEW).around(&[kept]), VIEW),
    ];
    let browser = Browser::new();
    tabs.iter().for_each(|(tab, _)| browser.goes_to(tab));
    // From now on its page shows it, and it has no name.
    let _ = password.with("AXSubrole", text(""));
    browser.goes_to(&tabs[1].0);
    for (tab, hides) in &tabs {
        browser.goes_to(&news());
        assert_eq!(browser.hides(), Ok(vec![]), "{hides:?}");
        browser.shows(tab);
        assert_eq!(browser.hides(), Ok(vec![*hides]), "nobody has looked through it since");
    }
}

#[test]
fn nothing_is_told_of_a_page_for_passwords_that_comes_back() {
    let site = FakeElement::new("AXButton").placed(NUMBER);
    let kept = page(slice::from_ref(&site)).with("AXURL", text("chrome://password-manager/passwords"));
    let (browser, news) = (Browser::new(), news());
    browser.goes_to(&kept);
    browser.goes_to(&news);
    browser.shows(&kept);
    let (site, elsewhere): (Handle, Handle) = (site, news);
    assert!(
        browser.shown.is_on_a_closed_page(&site),
        "nobody has looked through it since"
    );
    assert!(!browser.shown.is_on_a_closed_page(&elsewhere));
}

#[test]
fn a_tab_behind_leaves_nothing_black_over_one_that_nobody_looks_through_to_its_end() {
    let (browser, shop) = (Browser::new(), page(&[field("Card number", NUMBER)]));
    browser.goes_to(&shop);
    browser.shows(&news());
    browser.is_looked_through(2);
    assert_eq!(browser.hides(), Ok(vec![]));
    assert!(
        browser.shown.has_open(0),
        "but it may be there while its app does not answer"
    );
    browser.shows(&shop);
    assert_eq!(browser.hides(), Ok(vec![NUMBER]));
}

// Which of its fields speaks for a page

#[test]
fn a_page_is_known_by_the_first_of_its_fields_that_is_to_see() {
    // The one that was found last is asked first, and that is the number.
    let comes_back = |number: Rect| {
        let shop = page(&[field("Security code", BESIDE), field("Card number", number)]);
        let browser = Browser::new();
        browser.goes_to(&shop);
        browser.goes_to(&news());
        browser.shows(&shop);
        (browser, shop)
    };
    let (browser, shop) = comes_back(ABOVE);
    // For its app nothing is there.
    let _ = shop.around(&[field("Security code", BESIDE)]);
    assert_eq!(browser.hides(), Ok(vec![BESIDE, ABOVE]), "it was scrolled away");
    let under_the_bar = Rect { y: 40.0, ..NUMBER };
    let (browser, _) = comes_back(under_the_bar);
    assert_eq!(browser.hides(), Ok(vec![BESIDE, under_the_bar]), "a bar is no page");
}

/// When something is wrong in a form, its page can put it there anew, below a line that says so.
#[test]
fn fields_that_a_page_has_replaced_do_not_speak_for_it() {
    type Way = fn(Arc<FakeElement>) -> Arc<FakeElement>;
    let ways: [(&str, Way); 2] = [
        ("gone", |field| field.silent_on("AXPosition", Unanswered::Failed)),
        ("out of sight", |field| field.placed(ABOVE)),
    ];
    let form = |top: f64| [0.0, 30.0, 60.0].map(|below| Rect::new(50.0, top + below, 300.0, 20.0));
    let fields = |form: [Rect; 3]| form.map(|place| field("Card number", place));
    for (how, way) in ways {
        let (browser, old, new) = (Browser::new(), fields(form(200.0)), form(224.0));
        let shop = page(&old);
        browser.goes_to(&shop);
        let _ = old.map(way);
        let shop = shop.around(&fields(new));
        browser.goes_to(&shop);
        browser.shows(&news());
        browser.is_looked_through(2);
        assert_eq!(browser.hides(), Ok(vec![]), "{how}, and the other tab is too long");
        browser.is_looked_through(ELEMENTS);
        browser.shows(&shop);
        let hides = browser.hides().unwrap();
        assert!(new.iter().all(|place| hides.contains(place)), "{how}: {hides:?}");
    }
}

/// The boxes for a code go as soon as it is right, and another tab can come to the front before anybody looks again.
#[test]
fn fields_that_have_just_gone_do_not_count() {
    let number = field("Card number", NUMBER);
    let boxes = [400.0, 440.0, 480.0, 520.0].map(|x| field("Security code", Rect::new(x, 300.0, 30.0, 20.0)));
    let shop = page(&[slice::from_ref(&number), &boxes[..]].concat());
    let browser = Browser::new();
    browser.goes_to(&shop);
    let _ = boxes.map(|gone| gone.silent_on("AXPosition", Unanswered::Failed));
    let shop = shop.around(slice::from_ref(&number));
    browser.goes_to(&news());
    browser.shows(&shop);
    assert_eq!(browser.hides(), Ok(vec![NUMBER]));
}

/// A page can have many of them, and each picture waits for this.
#[test]
fn a_tab_behind_is_asked_for_one_of_its_places_and_for_three_at_most() {
    let fields = [200.0, 230.0, 260.0, 290.0].map(|y| field("Card number", Rect { y, ..NUMBER }));
    let browser = Browser::new();
    browser.goes_to(&page(&fields));
    browser.goes_to(&news());
    let asked = || {
        let before = fields.each_ref().map(|field| field.reads());
        assert_eq!(browser.hides(), Ok(vec![]));
        let since = fields.iter().zip(before).map(|(field, before)| field.reads() - before);
        since.collect::<Vec<_>>()
    };
    assert_eq!(asked(), [0, 0, 0, 1]);
    // Of no place anybody says what is there.
    let _ = browser.app.clone().answering_for_all();
    assert_eq!(asked(), [0, 1, 1, 1]);
}

#[test]
fn two_tabs_with_the_same_form_are_told_apart() {
    let tabs = [(); 2].map(|()| page(&[field("Card number", NUMBER)]));
    let browser = Browser::new();
    tabs.iter().for_each(|tab| browser.goes_to(tab));
    for tab in &tabs {
        browser.goes_to(&news());
        browser.shows(tab);
        assert_eq!(browser.hides(), Ok(vec![NUMBER]));
    }
}

// When nobody says which page is there

#[test]
fn what_is_in_no_page_is_known_by_the_looks_alone() {
    let form = FakeElement::new("AXGroup").around(&[field("Card number", NUMBER)]);
    let browser = Browser::new();
    browser.goes_to(&form);
    browser.shows(&FakeElement::new("AXGroup"));
    browser.is_looked_through(2);
    assert_eq!(browser.hides(), Ok(vec![NUMBER]), "it may be there");
    browser.is_looked_through(ELEMENTS);
    browser.shows(&form);
    assert_eq!(browser.hides(), Ok(vec![]), "until the next look");
}

#[test]
fn when_its_app_does_not_say_what_is_there_the_last_look_counts() {
    let browser = Browser::new();
    browser.goes_to(&page(&[field("Card number", NUMBER)]));
    let _ = browser.app.clone().answering_for_all();
    browser.shows(&news());
    browser.is_looked_through(2);
    assert_eq!(browser.hides(), Ok(vec![NUMBER]), "it may be there");
    browser.is_looked_through(ELEMENTS);
    assert_eq!(browser.hides(), Ok(vec![]));
}

/// The form is in the window behind, and to see beside the front one, which lies over the field that is asked first.
#[test]
fn another_window_over_a_field_does_not_say_that_its_page_is_in_a_tab_behind() {
    let browser = Browser::new();
    browser.goes_to(&page(&[field("Security code", BESIDE), field("Card number", NUMBER)]));
    let left = |area: Rect| Rect { w: 400.0, ..area };
    let front = FakeElement::new("AXWindow").placed(left(WINDOW));
    let front = front.around(&[news().placed(left(VIEW))]);
    let app = browser.app.clone().around(&[browser.window.clone(), front.clone()]);
    let _ = app.with("AXWindows", Attribute::Elements(vec![front, browser.window.clone()]));
    browser.is_looked_through(2);
    assert_eq!(browser.hides(), Ok(vec![BESIDE, NUMBER]));
}

// When its app is busy

/// Whichever of the questions it is that it does not answer.
#[test]
fn an_app_that_is_busy_says_nothing_of_any_field() {
    let number = field("Card number", NUMBER);
    let headline = FakeElement::new("AXStaticText").placed(NUMBER);
    let browser = Browser::new();
    browser.goes_to(&page(slice::from_ref(&number)));
    browser.goes_to(&page(slice::from_ref(&headline)));
    assert_eq!(browser.hides(), Ok(vec![]));
    let _ = headline.clone().silent_on("AXParent", Unanswered::NoReply);
    assert_eq!(browser.hides(), Err(Unanswered::NoReply), "what is around it");
    assert!(
        !browser.shown.has_open(0),
        "a form in a tab behind holds no picture for that"
    );
    let _ = headline.silent_on("AXParent", Unanswered::Failed);
    assert_eq!(browser.hides(), Ok(vec![]), "it has just gone");
    let _ = browser.app.clone().silent_on("AXRole", Unanswered::NoReply);
    assert_eq!(browser.hides(), Err(Unanswered::NoReply), "what is at that place");
    let _ = number.silent_on("AXPosition", Unanswered::NoReply);
    assert_eq!(browser.hides(), Err(Unanswered::NoReply), "where the field is");
}

/// On a Mac it says nothing for 400 ms then, and no picture waits as long once more to hear that it is busy.
#[test]
fn a_long_silence_is_that_of_a_busy_app_and_a_short_one_says_that_nothing_is_there() {
    let browser = Browser::new();
    let (app, window): (Handle, Handle) = (browser.app.clone(), browser.window.clone());
    let (shop, above): (Handle, Handle) = (page(&[]), field("Card number", ABOVE));
    let within = Within::window(&window).on(&shop);
    let is_in_front = |busy| Tabs { busy, ..Tabs::of(&app) }.is_in_front(&within, iter::once(&above));
    assert_eq!(is_in_front(Duration::from_secs(3600)), Ok(None));
    assert_eq!(is_in_front(Duration::ZERO), Err(Unanswered::NoReply));
}
