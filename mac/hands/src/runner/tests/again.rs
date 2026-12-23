//! What is open already comes to the front, and nothing opens once more.

use std::sync::{Mutex, MutexGuard, Weak};

use super::*;

/// Runs behind Notes.
const BROWSER: i32 = 900;

const MAIL: &str = "https://mail.google.com";
const INBOX: &str = "https://mail.google.com/mail/u/0/#inbox";
const PLAN: &str = "https://www.figma.com/design/AbCdEf0123456789GhIjKl/Plan?node-id=0-1";
const ANOTHER_PLAN: &str = "https://www.figma.com/design/ZyXwVu9876543210TsRqPo/Plan";
const NEWS: &str = "https://news.example.com/today";

/// A window of a browser as Chrome has them. The tab that was pressed last is
/// on, and the window says the address of its page.
struct Web {
    window: Arc<FakeElement>,
    bar: Arc<FakeElement>,
    inside: Mutex<Inside>,
}

#[derive(Default)]
struct Inside {
    tabs: Vec<WebTab>,
    on: usize,
    /// Behind the name of the browser in that of the window.
    says: &'static str,
    /// How many looks it takes until the window has the address of another tab.
    late: usize,
    coming: usize,
    /// The same of a new tab, and the address of the one that is on its way.
    slow: usize,
    opening: Option<(usize, String)>,
    once_pressed: Option<Box<dyn Fn() + Send>>,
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
        let web = Arc::new(Web {
            window,
            bar,
            inside: Mutex::default(),
        });
        web.settles_when_asked(&web.window);
        web.settles_when_asked(&web.bar);
        tabs.iter().for_each(|(name, address)| web.opens(name, address));
        web.inside().on = 0;
        web
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap()
    }

    fn settles_when_asked(self: &Arc<Self>, element: &Arc<FakeElement>) {
        let web: Weak<Web> = Arc::downgrade(self);
        let settles = move || web.upgrade().iter().for_each(|web| web.settle());
        let _ = element.clone().meanwhile(settles);
    }

    fn settle(self: &Arc<Self>) {
        let inside = &mut *self.inside();
        match inside.opening.take() {
            Some((0, address)) => self.adds(inside, &address, &address),
            Some((looks, address)) => inside.opening = Some((looks - 1, address)),
            None => {}
        }
        for (i, tab) in inside.tabs.iter_mut().enumerate() {
            let pressed = tab.button.done().len();
            if std::mem::replace(&mut tab.pressed, pressed) != pressed {
                (inside.on, inside.coming) = (i, inside.late);
                inside.once_pressed.iter().for_each(|happens| happens());
            }
        }
        for (i, tab) in inside.tabs.iter().enumerate() {
            let _ = tab.button.clone().with("AXValue", Attribute::Flag(i == inside.on));
        }
        let Some(shown) = inside.tabs.get(inside.on) else {
            return;
        };
        if inside.coming > 0 {
            inside.coming -= 1;
            return;
        }
        let title = format!("{} - Browser{}", shown.name, inside.says);
        let address = Attribute::Text(shown.address.clone());
        let _ = self.window.clone().titled(&title).with("AXDocument", address);
    }

    /// In a tab of its own, which is on then.
    fn opens(self: &Arc<Self>, name: &str, address: &str) {
        self.settle();
        self.adds(&mut self.inside(), name, address);
    }

    fn adds(self: &Arc<Self>, inside: &mut Inside, name: &str, address: &str) {
        let button = FakeElement::new("AXRadioButton").titled(name).doing(&["AXPress"]);
        let button = button.with("AXSubrole", Attribute::Text("AXTabButton".into()));
        self.settles_when_asked(&button);
        inside.on = inside.tabs.len();
        inside.tabs.push(WebTab {
            name: name.into(),
            button,
            address: address.into(),
            pressed: 0,
        });
        self.lists(&inside.tabs);
    }

    fn lists(&self, tabs: &[WebTab]) {
        let buttons: Vec<_> = tabs.iter().map(|tab| tab.button.clone()).collect();
        let _ = self.bar.clone().around(&buttons);
    }

    /// The user closes that tab. The first one is on then.
    fn closes(self: &Arc<Self>, tab: usize) {
        self.settle();
        let inside = &mut *self.inside();
        inside.tabs.remove(tab);
        inside.on = 0;
        self.lists(&inside.tabs);
    }

    /// The user goes to that tab, or to another page in it.
    fn goes_to(self: &Arc<Self>, tab: usize, address: &str) {
        self.settle();
        let inside = &mut *self.inside();
        inside.on = tab;
        inside.tabs[tab].address = address.into();
    }

    /// The address of the tab that is on.
    fn shows(self: &Arc<Self>) -> String {
        self.settle();
        let inside = self.inside();
        inside.tabs[inside.on].address.clone()
    }

    /// How often each tab was pressed.
    fn pressed(self: &Arc<Self>) -> Vec<usize> {
        self.settle();
        let inside = self.inside();
        inside.tabs.iter().map(|tab| tab.button.done().len()).collect()
    }
}

impl World {
    /// A browser runs behind Notes, with these windows, the front one first. A
    /// link opens in that one, under the name of its address.
    fn browses(&self, windows: &[&Arc<Web>]) {
        self.desk.open_app(BROWSER, "Browser", "org.example.browser");
        self.desk.open_window(5, BROWSER, WINDOW);
        self.desk.bring_forward(NOTES);
        let elements: Vec<_> = windows.iter().map(|web| web.window.clone()).collect();
        super::tab::has(self, BROWSER, &elements);
        self.mac.browses_with("/Applications/Browser.app");
        self.mac.opens_in(BROWSER, "Browser");
        let desk = self.desk.clone();
        self.mac.then(move || desk.bring_forward(BROWSER));
        let front = windows[0].clone();
        self.mac.loads(move |link| {
            let address = if link == MAIL { INBOX } else { link };
            front.settle();
            let slow = front.inside().slow;
            front.inside().opening = Some((slow, address.into()));
        });
    }

    /// A link opens in a new tab, and it is known which one that is.
    fn opens_anew(&mut self, link: &str) {
        assert!(!self.open(link, &drive()).unwrap().was_open);
        while !self.runner.came_up.is_known() {
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// The links that opened since the last time somebody asked.
    fn links(&self) -> Vec<String> {
        let opened = self.mac.opened().into_iter();
        let link = |(what, _)| match what {
            Opening::Link { url, .. } => Some(url),
            Opening::Place(_) => None,
        };
        opened.filter_map(link).collect()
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

#[test]
fn the_page_of_a_link_that_a_window_shows_comes_to_the_front() {
    let mut world = world();
    let web = Web::with(&[("Inbox (3)", INBOX)]);
    let plan = Web::with(&[("Plan – Figma", PLAN), ("News", NEWS)]);
    world.browses(&[&web, &plan]);
    let done = world.open("https://figma.com/design/AbCdEf0123456789GhIjKl?node-id=7-7", &drive());
    let done = done.unwrap();
    assert_eq!((done.was_open, done.opened), (true, None));
    assert_eq!(world.front(), Some(BROWSER));
    assert_eq!(plan.window.done(), ["AXMain = true", "AXRaise"]);
    assert_eq!((web.window.done().len(), world.links()), (0, vec![]));
    assert_eq!([web.pressed(), plan.pressed()], [vec![0], vec![0, 0]]);
    assert!(world.sent.sent().is_empty(), "no mouse and no keys");
}

#[test]
fn a_link_that_nothing_shows_opens_as_before() {
    let (mut world, web) = browsing();
    let groceries = super::tab::window("Groceries", &[]);
    super::tab::has(&world, NOTES, std::slice::from_ref(&groceries));
    let done = world.open(NEWS, &drive()).unwrap();
    assert_eq!((done.was_open, done.opened), (false, None));
    assert_eq!((world.links(), &*web.shows()), (vec![NEWS.to_owned()], NEWS));
    assert_eq!(web.pressed(), [0, 0, 0]);
    assert_eq!(groceries.reads(), 0, "it is no browser");
}

/// The site led to an address that the link does not have, and the name of the
/// tab says nothing of it.
#[test]
fn the_tab_that_came_up_for_a_link_is_the_one_for_it_the_next_time() {
    let (mut world, web) = browsing();
    web.closes(0);
    world.opens_anew(MAIL);
    // It is still on, and then behind another one.
    for (tab, pressed) in [(1, [0, 0]), (0, [0, 1])] {
        web.goes_to(tab, [PLAN, INBOX][tab]);
        world.desk.bring_forward(NOTES);
        assert!(world.open(MAIL, &drive()).unwrap().was_open, "{tab}");
        assert_eq!((world.front(), &*web.shows()), (Some(BROWSER), INBOX));
        assert_eq!(web.pressed(), pressed);
    }
    assert_eq!(world.links(), [MAIL]);
}

#[test]
fn who_opens_a_link_twice_at_once_gets_one_tab() {
    let (mut world, web) = browsing();
    web.inside().slow = 40;
    let twice = [(); 2].map(|()| world.open(MAIL, &drive()).unwrap().was_open);
    assert_eq!((twice, world.links()), ([false, true], vec![MAIL.to_owned()]));
    assert_eq!(web.pressed(), [0, 0, 0]);
}

/// It may have been too busy to tell, and that tab was there before.
#[test]
fn of_a_browser_that_told_of_no_window_no_tab_is_the_new_one() {
    let mut world = world();
    let web = Web::with(&[("Inbox (3)", INBOX)]);
    world.browses(&[&web]);
    let desk = world.desk.clone();
    let told = desk.elements(BROWSER);
    desk.describe(BROWSER, FakeElement::new("AXApplication").of(BROWSER));
    world.mac.loads(move |_| desk.describe(BROWSER, told.clone()));
    world.opens_anew(NEWS);
    assert!(world.runner.came_up.tab_of(NEWS).is_none());
}

#[test]
fn a_tab_that_has_another_page_by_now_is_left_again() {
    let (mut world, web) = browsing();
    world.opens_anew(MAIL);
    web.goes_to(2, NEWS);
    web.goes_to(1, PLAN);
    world.opens_anew(MAIL);
    assert_eq!(world.links(), [MAIL, MAIL]);
    assert_eq!(web.pressed(), [0, 1, 1, 0], "to it and back");
    // The new one is the one for it now.
    web.goes_to(1, PLAN);
    assert!(world.open(MAIL, &drive()).unwrap().was_open);
    assert_eq!(web.pressed(), [0, 1, 1, 1]);
}

#[test]
fn a_tab_that_was_closed_meanwhile_is_opened_again() {
    let (mut world, web) = browsing();
    world.opens_anew(MAIL);
    web.closes(2);
    world.opens_anew(MAIL);
    assert_eq!((world.links().len(), web.pressed()), (2, vec![0, 0, 0]));
}

#[test]
fn the_only_tab_whose_name_fits_a_link_is_tried() {
    for late in [0, 3] {
        let (mut world, web) = browsing();
        web.inside().late = late;
        assert!(world.open(PLAN, &drive()).unwrap().was_open);
        assert_eq!((world.links().len(), web.pressed()), (0, vec![0, 1]));
        assert_eq!((world.front(), &*web.shows()), (Some(BROWSER), PLAN));
    }
}

#[test]
fn a_tab_with_another_page_under_such_a_name_is_left_again() {
    for late in [0, 3, usize::MAX] {
        let (mut world, web) = browsing();
        web.inside().late = late;
        assert!(!world.open(ANOTHER_PLAN, &drive()).unwrap().was_open);
        assert_eq!(
            (world.links(), web.pressed()),
            (vec![ANOTHER_PLAN.to_owned()], vec![1, 1, 0])
        );
    }
}

#[test]
fn of_two_tabs_whose_name_fits_none_is_tried() {
    let mut world = world();
    let web = Web::with(&[("Inbox (3)", INBOX), ("Plan – Figma", PLAN)]);
    let other = Web::with(&[("News", NEWS), ("Plan (old) – Figma", ANOTHER_PLAN)]);
    world.browses(&[&web, &other]);
    assert!(!world.open(PLAN, &drive()).unwrap().was_open);
    assert_eq!([web.pressed(), other.pressed()], [vec![0, 0, 0], vec![0, 0]]);
    assert_eq!(world.links(), [PLAN]);
}

/// Nobody could go back from one that is wrong.
#[test]
fn where_no_tab_is_known_to_be_on_none_is_tried() {
    let (mut world, web) = browsing();
    web.inside().on = usize::MAX;
    assert!(!world.open(PLAN, &drive()).unwrap().was_open);
    assert_eq!((world.links(), web.pressed()), (vec![PLAN.to_owned()], vec![0, 0, 0]));
}

#[test]
fn a_link_leaves_a_private_window_alone() {
    for says in [" (Incognito)", "（シークレット）", " [InPrivate]"] {
        let mut world = world();
        let web = Web::with(&[("Inbox (3)", INBOX)]);
        let private = Web::with(&[("Plan – Figma", PLAN), ("Today – Example", NEWS)]);
        private.inside().says = says;
        world.browses(&[&web, &private]);
        for link in [PLAN, NEWS] {
            assert!(!world.open(link, &drive()).unwrap().was_open, "{says}");
        }
        assert_eq!((world.links().len(), private.pressed()), (2, vec![0, 0]));
    }
    // One of the user may be called so.
    let mut world = world();
    let web = Web::with(&[("Plan – Figma", PLAN)]);
    web.inside().says = " - Laura (Work)";
    world.browses(&[&web]);
    assert!(world.open(PLAN, &drive()).unwrap().was_open);
}

#[test]
fn a_window_that_does_not_come_to_the_front_is_no_success_and_the_link_opens() {
    let mut world = world();
    let web = Web::with(&[("Inbox (3)", INBOX)]);
    let plan = Web::with(&[("Plan – Figma", PLAN)]);
    plan.window.forget();
    let _ = plan.window.clone().around(std::slice::from_ref(&plan.bar));
    world.browses(&[&web, &plan]);
    assert!(!world.open(PLAN, &drive()).unwrap().was_open);
    assert_eq!(world.links(), [PLAN]);
}

#[test]
fn who_stops_it_finds_the_tab_from_before() {
    let (mut world, web) = browsing();
    let brake = world.brake.clone();
    web.inside().late = usize::MAX;
    web.inside().once_pressed = Some(Box::new(move || brake.pull()));
    let refused = world.run(Order::Open(PLAN.into()), &drive()).unwrap_err();
    assert_eq!(refused.error, "interrupted");
    assert!(refused.at.is_some(), "something was pressed");
    assert_eq!((&*web.shows(), web.pressed()), (INBOX, vec![1, 1]));
    assert!(world.links().is_empty());
}

#[test]
fn only_who_drives_looks_for_the_page_of_a_link() {
    for mode in [Mode::Background, Mode::DryRun] {
        let (mut world, web) = browsing();
        let done = world.open(INBOX, &everywhere(mode)).unwrap();
        assert_eq!((done.was_open, web.window.reads()), (false, 0), "{mode:?}");
        assert_eq!(world.links().len(), usize::from(mode == Mode::Background));
    }
    // A mail to somebody has no page.
    let (mut world, web) = browsing();
    world.open("mailto:laura@example.com", &drive()).unwrap();
    assert_eq!(web.window.reads(), 0);
}

#[test]
fn with_one_app_only_its_pages_count() {
    const OTHER: i32 = 901;
    let (mut world, web) = browsing();
    world.desk.open_app(OTHER, "Other", "org.example.other");
    world.mac.browses_with("/Applications/Other.app");
    let other = Web::with(&[("News", NEWS)]);
    super::tab::has(&world, OTHER, std::slice::from_ref(&other.window));
    let only_the_browser = only("Browser");
    assert!(world.open(INBOX, &only_the_browser).unwrap().was_open);
    assert!(!world.open(NEWS, &only_the_browser).unwrap().was_open);
    assert_eq!((&*web.shows(), other.window.reads()), (NEWS, 0));
    assert_eq!(world.open(INBOX, &only_notes(Mode::Drive)), Err("off_target_app"));
    assert_eq!(world.links(), [NEWS]);
}
