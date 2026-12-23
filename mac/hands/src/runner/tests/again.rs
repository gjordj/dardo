//! What is open already comes to the front, and nothing opens once more.

use std::sync::{Mutex, Weak};

use super::*;

/// Runs behind Notes.
const BROWSER: i32 = 900;

const INBOX: &str = "https://mail.example.com/#inbox";
const PLAN: &str = "https://www.figma.com/design/AbCdEf0123456789GhIjKl/Plan?node-id=0-1";

/// A window of a browser as Chrome has them. The tab that was pressed last is
/// on, and the window says the address of its page.
struct Web {
    window: Arc<FakeElement>,
    bar: Arc<FakeElement>,
    inside: Mutex<Inside>,
}

struct Inside {
    tabs: Vec<WebTab>,
    on: usize,
}

struct WebTab {
    name: String,
    button: Arc<FakeElement>,
    address: String,
    /// How often, when somebody last looked.
    pressed: usize,
}

impl Web {
    /// With these tabs, each a name and an address. The first one is on.
    fn with(tabs: &[(&str, &str)]) -> Arc<Web> {
        let bar = FakeElement::new("AXTabGroup");
        let window = FakeElement::new("AXWindow").around(std::slice::from_ref(&bar));
        let window = window.taking(&["AXMain", "AXMinimized"]).doing(&["AXRaise"]);
        let inside = Mutex::new(Inside { tabs: vec![], on: 0 });
        let web = Arc::new(Web { window, bar, inside });
        web.settles_when_asked(&web.window);
        web.settles_when_asked(&web.bar);
        tabs.iter().for_each(|(name, address)| web.opens(name, address));
        web.inside.lock().unwrap().on = 0;
        web
    }

    fn settles_when_asked(self: &Arc<Self>, element: &Arc<FakeElement>) {
        let web: Weak<Web> = Arc::downgrade(self);
        let settles = move || web.upgrade().iter().for_each(|web| web.settle());
        let _ = element.clone().meanwhile(settles);
    }

    fn settle(&self) {
        let Inside { tabs, on } = &mut *self.inside.lock().unwrap();
        for (i, tab) in tabs.iter_mut().enumerate() {
            let pressed = tab.button.done().len();
            if std::mem::replace(&mut tab.pressed, pressed) != pressed {
                *on = i;
            }
        }
        for (i, tab) in tabs.iter().enumerate() {
            let _ = tab.button.clone().with("AXValue", Attribute::Flag(i == *on));
        }
        let Some(shown) = tabs.get(*on) else { return };
        let address = Attribute::Text(shown.address.clone());
        let window = self.window.clone().titled(&format!("{} - Browser", shown.name));
        let _ = window.with("AXDocument", address);
    }

    /// In a tab of its own, which is on then.
    fn opens(self: &Arc<Self>, name: &str, address: &str) {
        let button = FakeElement::new("AXRadioButton").titled(name).doing(&["AXPress"]);
        let button = button.with("AXSubrole", Attribute::Text("AXTabButton".into()));
        self.settles_when_asked(&button);
        let Inside { tabs, on } = &mut *self.inside.lock().unwrap();
        *on = tabs.len();
        tabs.push(WebTab {
            name: name.into(),
            button,
            address: address.into(),
            pressed: 0,
        });
        let buttons: Vec<_> = tabs.iter().map(|tab| tab.button.clone()).collect();
        let _ = self.bar.clone().around(&buttons);
    }

    /// The address of the tab that is on.
    fn shows(&self) -> String {
        self.settle();
        let inside = self.inside.lock().unwrap();
        inside.tabs[inside.on].address.clone()
    }

    /// How often each tab was pressed.
    fn pressed(&self) -> Vec<usize> {
        let inside = self.inside.lock().unwrap();
        inside.tabs.iter().map(|tab| tab.button.done().len()).collect()
    }
}

impl World {
    /// A browser runs behind Notes, with these windows, the front one first.
    fn browses(&self, windows: &[&Arc<Web>]) {
        self.desk.open_app(BROWSER, "Browser", "org.example.browser");
        self.desk.open_window(5, BROWSER, WINDOW);
        self.desk.bring_forward(NOTES);
        let windows: Vec<_> = windows.iter().map(|web| web.window.clone()).collect();
        super::tab::has(self, BROWSER, &windows);
        self.mac.browses_with("/Applications/Browser.app");
        self.mac.opens_in(BROWSER, "Browser");
        let desk = self.desk.clone();
        self.mac.then(move || desk.bring_forward(BROWSER));
    }
}

/// The browser has one window, with a mail on and a drawing behind it.
fn browsing() -> (World, Arc<Web>) {
    let world = world();
    let web = Web::with(&[("Inbox (3)", INBOX), ("Plan – Figma", PLAN)]);
    world.browses(&[&web]);
    (world, web)
}

fn drive() -> Scope {
    everywhere(Mode::Drive)
}

#[test]
fn a_name_that_nothing_else_has_is_that_of_a_tab() {
    let (mut world, web) = browsing();
    let done = world.open("Figma", &drive()).unwrap();
    assert!(done.was_open);
    assert_eq!(done.opened.as_deref(), Some("Browser"));
    assert_eq!((world.front(), &*web.shows()), (Some(BROWSER), PLAN));
    assert!(world.sent.sent().is_empty(), "no mouse and no keys");
}

#[test]
fn an_app_of_that_name_wins_over_a_tab() {
    let (mut world, web) = browsing();
    world.show_chat();
    world.mac.knows("figma", Place::App("/Applications/Chat.app".into()));
    let desk = world.desk.clone();
    world.mac.then(move || desk.bring_forward(CHAT));
    world.mac.opens_in(CHAT, "Chat");
    let done = world.open("Figma", &drive()).unwrap();
    assert_eq!((done.opened.as_deref(), done.was_open), (Some("Chat"), false));
    // One that is called nearly so is for the model to choose.
    let (mut world, again) = browsing();
    world
        .mac
        .knows("figma beta", Place::App("/Applications/Chat.app".into()));
    let refused = world.run(Order::Open("Figma".into()), &drive()).unwrap_err();
    assert_eq!(refused.error, "open_not_found: but this computer has \"figma beta\"");
    assert_eq!([web.pressed(), again.pressed()], [[0, 0], [0, 0]]);
}

/// The model did not ask for a tab, and hears no names of those that are there.
#[test]
fn a_name_that_no_tab_has_either_is_not_found_as_before() {
    let (mut world, web) = browsing();
    for mode in [Mode::Drive, Mode::DryRun] {
        let refused = world.run(Order::Open("river bank".into()), &everywhere(mode));
        assert_eq!(refused.unwrap_err(), Refusal::new(NotDone::OpenNotFound));
    }
    assert_eq!((web.pressed(), world.front()), (vec![0, 0], Some(NOTES)));
    assert!(world.mac.opened().is_empty());
}

#[test]
fn in_the_background_a_name_is_of_no_tab() {
    let (mut world, web) = browsing();
    assert_eq!(
        world.open("Figma", &everywhere(Mode::Background)),
        Err("open_not_found")
    );
    assert_eq!((web.window.reads(), web.pressed()), (0, vec![0, 0]));
}

#[test]
fn a_dry_run_finds_the_tab_and_goes_nowhere() {
    let (mut world, web) = browsing();
    let done = world.open("Figma", &everywhere(Mode::DryRun)).unwrap();
    assert_eq!((done.opened, done.was_open), (None, false));
    assert_eq!((web.pressed(), world.front()), (vec![0, 0], Some(NOTES)));
}

#[test]
fn with_one_app_only_its_tabs_have_names() {
    let (mut world, web) = browsing();
    assert_eq!(world.open("Figma", &only_notes(Mode::Drive)), Err("open_not_found"));
    assert_eq!(web.window.reads(), 0);
    world.desk.quit(NOTES);
    assert_eq!(world.open("Figma", &only_notes(Mode::Drive)), Err("open_not_found"));
    let only_the_browser = only("Browser");
    assert!(world.open("Figma", &only_the_browser).unwrap().was_open);
    assert_eq!(web.shows(), PLAN);
}

fn only(app: &str) -> Scope {
    let mut scope = only_notes(Mode::Drive);
    scope.app.as_mut().unwrap().name = app.into();
    scope
}

#[test]
fn a_tab_that_does_not_come_when_it_was_to_open_is_no_success() {
    let mut world = world();
    let deaf = FakeElement::new("AXRadioButton").titled("Figma").doing(&["AXPress"]);
    let deaf = deaf.with("AXValue", Attribute::Flag(false));
    let bar = FakeElement::new("AXTabGroup").around(&[deaf]);
    super::tab::has(&world, NOTES, &[super::tab::window("Groceries", &[bar])]);
    let refused = world.run(Order::Open("Figma".into()), &drive()).unwrap_err();
    assert!(refused.error.starts_with("tab_failed: "), "{}", refused.error);
    let brake = world.brake.clone();
    let stopped = super::tab::window("Groceries", &[]).meanwhile(move || brake.pull());
    super::tab::has(&world, NOTES, &[stopped]);
    assert_eq!(world.open("Figma", &drive()), Err("interrupted"));
}
