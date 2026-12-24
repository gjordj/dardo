//! Pages that only the agent reads: all in one tab, and it closes at the end.

use std::slice;

use super::again::{BROWSER, INBOX, NEWS, PLAN, Web, browsing, drive};
use super::cancels::{button as answer, once_told};
use super::tab::{bar, has, window};
use super::*;

const MORE_NEWS: &str = "https://news.example.com/yesterday";
const TEA: &str = "https://tea.example.org/green";
const RIVERS: &str = "https://rivers.example.net/longest";

/// The keys that go down and up again to close a tab.
const EVENTS: usize = 4;

impl World {
    /// The agent reads that page, and it is known in which tab.
    fn reads(&mut self, link: &str) -> Done {
        let done = self.run(Order::Read(link.into()), &drive()).unwrap();
        while !self.runner.came_up.is_known() {
            thread::sleep(Duration::from_millis(1));
        }
        done
    }

    /// Nobody needs the pages any more, and the browser hears the keys.
    fn has_read(&mut self, web: &Arc<Web>) -> Result<Done, &'static str> {
        let web = web.clone();
        self.sent.after(EVENTS, move || web.takes_cmd_w());
        code(self.run(Order::HasRead, &drive()))
    }
}

/// A drawing is on beside a mail, and the agent reads the news.
fn reading() -> (World, Arc<Web>) {
    let (mut world, web) = browsing();
    web.goes_to(1, PLAN);
    assert!(!world.reads(NEWS).was_open);
    assert_eq!((world.links(), &*web.shows()), (vec![NEWS.to_owned()], NEWS));
    (world, web)
}

#[test]
fn all_pages_that_only_the_agent_reads_go_into_one_tab() {
    let (mut world, web) = reading();
    for link in [TEA, RIVERS, NEWS] {
        world.hears_return(&web);
        let done = world.reads(link);
        assert_eq!((done.was_open, done.opened), (false, None), "it loads");
        assert_eq!((&*web.shows(), web.pressed()), (link, vec![0, 0, 0]));
        assert_eq!(world.keys(), [("return", To::System)]);
    }
    assert!(world.links().is_empty());
}

#[test]
fn once_it_has_read_the_tab_closes_and_theirs_is_on_again() {
    let (mut world, web) = reading();
    world.has_read(&web).unwrap();
    let there = To::Process(BROWSER);
    assert_eq!(world.keys(), [("cmd", there), ("w", there)]);
    assert_eq!((&*web.shows(), web.pressed()), (PLAN, vec![0, 1]));
    assert_eq!(world.front(), Some(BROWSER));
    // Once is enough.
    world.has_read(&web).unwrap();
    assert_eq!((world.keys(), web.pressed()), (vec![], vec![0, 1]));
}

#[test]
fn the_app_that_was_in_front_is_so_again() {
    let (mut world, web) = reading();
    world.desk.bring_forward(NOTES);
    let (desk, mut apps) = (world.desk.clone(), [BROWSER, NOTES].into_iter());
    world.mac.then(move || desk.bring_forward(apps.next().unwrap()));
    world.has_read(&web).unwrap();
    assert_eq!((world.front(), &*web.shows()), (Some(NOTES), PLAN));
    assert_eq!(web.pressed(), [0, 1]);
}

#[test]
fn from_behind_another_tab_it_takes_the_next_page_and_closes_too() {
    let (mut world, web) = browsing();
    world.reads(NEWS);
    world.links();
    // They had the mail in front, and went on to the drawing.
    web.goes_to(1, PLAN);
    world.hears_return(&web);
    world.reads(TEA);
    assert_eq!((world.links(), &*web.shows()), (vec![], TEA));
    assert_eq!(web.pressed(), [0, 0, 1]);
    world.has_read(&web).unwrap();
    assert_eq!((&*web.shows(), web.pressed()), (PLAN, vec![0, 1]));
    let (mut world, web) = browsing();
    world.reads(NEWS);
    web.goes_to(1, PLAN);
    world.has_read(&web).unwrap();
    assert_eq!((&*web.shows(), web.pressed()), (PLAN, vec![0, 1]));
}

#[test]
fn a_tab_that_may_be_theirs_by_now_stays() {
    let stays = |why: &str, happens: fn(&mut World, &Arc<Web>)| {
        let (mut world, web) = reading();
        happens(&mut world, &web);
        world.keys();
        let (all, shown) = (web.pressed(), web.shows());
        world.has_read(&web).unwrap();
        assert_eq!(world.keys(), [], "{why}");
        assert_eq!((web.pressed(), web.shows()), (all, shown), "{why}");
    };
    stays("they touched the Mac", |world, _| world.desk.touch());
    stays("they asked for the page", |world, _| {
        assert!(world.open(NEWS, &drive()).unwrap().was_open);
    });
    stays("they asked for one like it", |world, web| {
        world.hears_return(web);
        world.open(MORE_NEWS, &drive()).unwrap();
        assert_eq!((world.links(), &*web.shows()), (vec![], MORE_NEWS));
    });
    stays("they asked for the tab", |world, _| {
        world.run(Order::Tab(Tab::Named(NEWS.into())), &drive()).unwrap();
    });
    stays("its window would go with it", |_, web| {
        web.closes(0);
        web.closes(0);
    });
    stays("they closed it", |_, web| web.closes(2));
}

/// They may want both.
#[test]
fn a_page_for_them_makes_no_room_for_one_to_read() {
    let (mut world, web) = browsing();
    world.opens_anew(NEWS);
    world.reads(MORE_NEWS);
    assert_eq!(world.links(), [NEWS, MORE_NEWS]);
    world.has_read(&web).unwrap();
    assert_eq!((&*web.shows(), web.pressed()), (NEWS, vec![0, 0, 1]));
    // This one they have open already, and it stays.
    web.goes_to(0, INBOX);
    assert!(world.reads(INBOX).was_open);
    world.keys();
    world.has_read(&web).unwrap();
    assert_eq!((world.links(), world.keys()), (vec![], vec![]));
}

#[test]
fn who_stops_it_finds_their_tab_and_it_closes_the_next_time() {
    let (mut world, web) = reading();
    web.goes_to(0, INBOX);
    let brake = world.brake.clone();
    web.inside().once_pressed = Some(Box::new(move || brake.pull()));
    assert_eq!(world.has_read(&web), Err("interrupted"));
    assert_eq!((world.keys(), &*web.shows()), (vec![], INBOX));
    assert_eq!(web.pressed(), [1, 0, 1], "to it and back");
    web.inside().once_pressed = None;
    world.has_read(&web).unwrap();
    assert_eq!((&*web.shows(), web.pressed().len()), (INBOX, 2));
}

#[test]
fn only_who_drives_has_a_tab_to_read_in() {
    let (mut world, web) = reading();
    for mode in [Mode::Background, Mode::DryRun] {
        world.run(Order::HasRead, &everywhere(mode)).unwrap();
    }
    assert_eq!((world.keys(), web.pressed()), (vec![], vec![0, 0, 0]));
    let (mut world, web) = browsing();
    for link in [NEWS, TEA] {
        let done = world.run(Order::Read(link.into()), &everywhere(Mode::Background));
        assert!(!done.unwrap().was_open);
        web.shows();
    }
    assert_eq!(world.links(), [NEWS, TEA]);
}

/// Notes has these tabs, the first one on, and the agent reads in the one at that
/// place.
fn reads_in(world: &mut World, tabs: &[Arc<FakeElement>], ours: usize) {
    let tabs: Vec<_> = tabs.iter().map(|tab| tab.clone().of(NOTES)).collect();
    world.runner.came_up.is_in(tabs[ours].clone(), NEWS, 0, Some(0));
    world.runner.before_reading = Some(tabs[1 - ours].clone());
}

/// It looks as if that one had come to the front.
#[test]
fn another_tab_of_the_same_name_is_not_taken_for_it() {
    let mut world = world();
    let tab = |is_on| {
        let deaf = FakeElement::new("AXRadioButton").titled("News").doing(&["AXPress"]);
        deaf.with("AXValue", Attribute::Flag(is_on))
    };
    let tabs = [tab(true), tab(false)];
    let bar = FakeElement::new("AXTabGroup").around(&tabs);
    has(&world, NOTES, &[window("News", &[bar])]);
    reads_in(&mut world, &tabs, 1);
    world.run(Order::HasRead, &drive()).unwrap();
    assert_eq!((tabs[1].done(), world.keys()), (vec!["AXPress".to_owned()], vec![]));
}

#[test]
fn a_page_that_asks_before_it_goes_stays() {
    let mut world = world();
    let (bar, tabs) = bar(&["News", "Inbox"], 0);
    let shown = window("News", slice::from_ref(&bar));
    has(&world, NOTES, slice::from_ref(&shown));
    reads_in(&mut world, &tabs, 0);
    let no = answer("Cancel");
    let question = FakeElement::new("AXSheet").around(slice::from_ref(&no));
    let asked = question.clone();
    once_told(&no, move || asked.forget());
    world.sent.after(EVENTS, move || {
        drop(shown.clone().around(&[question.clone(), bar.clone()]))
    });
    world.run(Order::HasRead, &drive()).unwrap();
    assert_eq!(no.done(), ["AXPress"]);
    assert_eq!(tabs[1].done(), ["AXPress"], "theirs is on again");
}
