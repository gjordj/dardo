//! A link that follows another one of its site goes into the tab of that one.

use super::again::{ANOTHER_PLAN, BROWSER, INBOX, NEWS, PLAN, Web, browsing, drive, only};
use super::*;
use crate::address::is_written_so;

const BILLS: &str = "https://mail.google.com/mail/u/0/#search/bill";
const TRIPS: &str = "https://mail.google.com/mail/u/0/#search/trip";

/// The news and a drawing are open. The search for bills came up just now.
fn searching() -> (World, Arc<Web>) {
    let (mut world, web) = browsing();
    web.goes_to(0, NEWS);
    world.opens_anew(BILLS);
    assert_eq!((world.links(), &*web.shows()), (vec![BILLS.to_owned()], BILLS));
    world.hears_return(&web);
    (world, web)
}

impl World {
    pub(super) fn hears_return(&self, web: &Arc<Web>) {
        let web = web.clone();
        self.sent.after(1, move || web.takes_return());
    }

    /// It opens in a tab of its own, and what was there is as it was.
    fn opens_beside(&mut self, link: &str, web: &Arc<Web>, why: &str) {
        let (all, shown) = (web.pressed().len(), web.shows());
        let done = self.open(link, &drive()).unwrap();
        assert_eq!((done.was_open, self.links()), (false, vec![link.to_owned()]), "{why}");
        assert_eq!((web.pressed().len(), &*web.shows()), (all + 1, link), "{why}");
        web.goes_to(all - 1, &shown);
        let field: Handle = web.field.clone();
        let written = field.value().unwrap();
        assert!(is_written_so(&shown, &written), "{why}: {written}");
    }
}

#[test]
fn the_next_link_of_a_site_goes_into_the_tab_of_the_last_one() {
    let (mut world, web) = searching();
    for link in [TRIPS, INBOX] {
        let done = world.open(link, &drive()).unwrap();
        assert_eq!((done.was_open, done.opened), (false, None), "it loads");
        assert_eq!((&*web.shows(), web.pressed()), (link, vec![0, 0, 0]));
        assert_eq!(world.keys(), [("return", To::System)]);
        world.hears_return(&web);
    }
    assert!(world.links().is_empty());
    // The tab has another page now.
    assert!(world.runner.came_up.tab_of(BILLS).is_none());
    assert!(world.runner.came_up.tab_of(INBOX).is_some());
}

#[test]
fn a_field_that_can_be_told_to_go_gets_no_key() {
    let (mut world, web) = searching();
    let _ = web.field.clone().doing(&["AXConfirm"]);
    world.open(TRIPS, &drive()).unwrap();
    assert_eq!((&*web.shows(), world.keys()), (TRIPS, vec![]));
    let steps = web.field.done();
    assert_eq!(
        steps,
        [
            "AXFocused = true".into(),
            format!("AXValue = {TRIPS:?}"),
            "AXConfirm".into()
        ]
    );
    assert!(world.links().is_empty());
}

#[test]
fn with_one_app_only_the_key_is_for_that_one() {
    let (mut world, web) = searching();
    world.open(TRIPS, &only("Browser")).unwrap();
    assert_eq!(
        (&*web.shows(), world.keys()),
        (TRIPS, vec![("return", To::Process(BROWSER))])
    );
}

#[test]
fn a_page_that_takes_long_is_not_opened_once_more() {
    let (mut world, web) = searching();
    web.inside().late = usize::MAX;
    world.open(TRIPS, &drive()).unwrap();
    assert!(world.links().is_empty());
}

#[test]
fn a_tab_that_is_not_the_last_one_or_was_used_is_left_alone() {
    let (mut world, web) = searching();
    world.desk.touch();
    world.opens_beside(TRIPS, &web, "the user touched the Mac");
    let (mut world, web) = searching();
    world.act(Action::Type("Dear Laura".into()), &drive()).unwrap();
    world.sent.sent();
    world.hears_return(&web);
    world.opens_beside(TRIPS, &web, "something was written");
    let (mut world, web) = searching();
    web.goes_to(0, INBOX);
    world.open(TRIPS, &drive()).unwrap();
    assert_eq!(world.links(), [TRIPS], "another tab is on");
    let (mut world, web) = searching();
    world.opens_beside("https://calendar.google.com/", &web, "it is another site");
    let (mut world, web) = searching();
    web.goes_to(2, PLAN);
    world.opens_beside(ANOTHER_PLAN, &web, "each drawing has its tab");
    assert_eq!(world.keys(), []);
}

/// The agent reads on in the tab, and it stays the one for the site.
#[test]
fn a_click_and_a_scroll_leave_the_tab_to_the_next_link() {
    let (mut world, web) = searching();
    world.act(Action::Move(INSIDE), &drive()).unwrap();
    world.act(click(INSIDE), &drive()).unwrap();
    world.sent.sent();
    world.hears_return(&web);
    world.open(TRIPS, &drive()).unwrap();
    assert_eq!((&*web.shows(), world.links()), (TRIPS, vec![]));
}

#[test]
fn an_address_that_goes_on_by_itself_is_not_sent_off() {
    for looks in 0..4 {
        let (mut world, web) = searching();
        web.inside().completes = Some((looks, "/FMfcgzQXKWdLZQpVtWbR"));
        world.opens_beside(TRIPS, &web, "it leads elsewhere");
        assert_eq!(world.keys(), []);
    }
}

#[test]
fn a_field_that_does_not_do_its_part_leaves_the_link_to_a_new_tab() {
    let (mut world, web) = searching();
    web.inside().is_deaf = true;
    world.opens_beside(TRIPS, &web, "it does not get the keys");
    assert!(!web.field.done().contains(&format!("AXValue = {TRIPS:?}")));
    assert_eq!(world.keys(), []);
    let (mut world, web) = searching();
    let _ = web.field.clone().deaf_to(&["AXValue"]);
    world.opens_beside(TRIPS, &web, "it does not take the link");
    assert_eq!(world.keys(), []);
    let (mut world, web) = searching();
    web.inside().is_stuck = true;
    world.opens_beside(TRIPS, &web, "it does not go");
}

#[test]
fn who_writes_in_the_field_keeps_it() {
    let (mut world, web) = searching();
    assert!(web.field.set("AXValue", Attribute::Text("river ba".into())));
    world.open(TRIPS, &drive()).unwrap();
    assert_eq!((world.links(), world.keys()), (vec![TRIPS.to_owned()], vec![]));
    assert_eq!(web.field.done(), ["AXValue = \"river ba\""]);
}

#[test]
fn who_stops_it_finds_the_address_from_before() {
    for actions in [&["AXConfirm"][..], &[]] {
        let (mut world, web) = searching();
        let field = web.field.clone().doing(actions);
        let brake = world.brake.clone();
        web.inside().once_written = Some(Box::new(move || brake.pull()));
        let refused = world.run(Order::Open(TRIPS.into()), &drive()).unwrap_err();
        assert_eq!((&*refused.error, world.keys()), ("interrupted", vec![]));
        assert_eq!((world.links(), &*web.shows()), (vec![], BILLS));
        let steps = [
            "AXFocused = true".into(),
            format!("AXValue = {TRIPS:?}"),
            format!("AXValue = {BILLS:?}"),
        ];
        assert_eq!(field.done(), steps);
    }
}
