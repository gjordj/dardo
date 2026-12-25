//! What is sent from a page leaves its field with that page, and the next one can
//! take its time.

use std::slice::from_ref;

use super::*;
use crate::runner::draft::{LOADS_WITHIN, can_leave};

const RELOAD: &str = "Reload this page";
const STOP: &str = "Stop loading this page";
/// Longer than a text has to leave its field when no page is on its way.
const SLOWLY: Duration = Duration::from_millis(900);

/// A page in a window of Notes, with the caret in what is written there.
#[derive(Clone)]
struct Form {
    page: Arc<FakeElement>,
    /// Loads it again, or stops what is on its way.
    reload: Arc<FakeElement>,
    field: Arc<FakeElement>,
}

/// How a browser says that something is on its way, or no more.
type Says = fn(&Form, bool);

const EACH: [Says; 2] = [Form::says_as_chrome, Form::says_as_safari];

impl Form {
    fn in_front_of(world: &World) -> Form {
        let around = |role: &str, inside: &[_]| FakeElement::new(role).of(NOTES).around(inside);
        let field = long_field().holding("The train is late");
        let page = around("AXWebArea", from_ref(&field));
        let reload = around("AXButton", &[]);
        let address = around("AXGroup", &[FakeElement::new("AXTextField").holding("example.com")]);
        let bar = around("AXToolbar", &[reload.clone(), address]);
        let window = around("AXWindow", &[bar, around("AXGroup", from_ref(&page))]);
        let app = around("AXApplication", from_ref(&window));
        let app = app.with("AXFocusedUIElement", Attribute::Element(field.clone()));
        world
            .desk
            .describe(NOTES, app.with("AXFocusedWindow", Attribute::Element(window)));
        let form = Form { page, reload, field };
        EACH.iter().for_each(|says| says(&form, false));
        form
    }

    /// Of the page nothing, until the next one is there.
    fn says_as_chrome(&self, loads: bool) {
        let words = Attribute::Text(if loads { STOP } else { RELOAD }.into());
        let _ = self.reload.clone().with("AXHelp", words);
    }

    fn says_as_safari(&self, loads: bool) {
        let _ = self.page.clone().with("AXLoaded", Attribute::Flag(!loads));
    }
}

fn browser() -> World {
    let world = world();
    world.mac.browses_with("/Applications/Notes.app");
    world
}

/// What comes of a Return in it, and whether that was told before a page has had
/// all its time.
fn returns(world: &mut World, then: impl FnMut() + Send + 'static) -> (Result<(), &'static str>, bool) {
    let began = Instant::now();
    let sent = sends(world, RETURN(), &everywhere(Mode::Drive), (1, then));
    (sent, began.elapsed() < LOADS_WITHIN)
}

#[test]
fn a_page_that_is_on_its_way_may_take_longer() {
    for says in EACH {
        for comes in [true, false] {
            let mut world = browser();
            let form = Form::in_front_of(&world);
            let sent = returns(&mut world, move || {
                says(&form, true);
                let form = form.clone();
                thread::spawn(move || {
                    thread::sleep(SLOWLY);
                    match comes {
                        true => form.field.forget(),
                        false => says(&form, false),
                    }
                });
            });
            let done = if comes { Ok(()) } else { Err("still_there") };
            assert_eq!(sent, (done, true), "it comes: {comes}");
        }
    }
}

/// Return began a new line there, whatever else goes on.
#[test]
fn a_text_that_stays_is_told_at_once_when_no_page_came_of_it() {
    for (before, after) in [(false, false), (true, true), (true, false)] {
        let mut world = browser();
        let form = Form::in_front_of(&world);
        let say = move |loads| EACH.iter().for_each(|says| says(&form, loads));
        say(before);
        let sent = returns(&mut world, move || say(after));
        let was = format!("loads before: {before}, and after: {after}");
        assert_eq!(sent, (Err("still_there"), true), "{was}");
    }
}

/// Chrome keeps the page for the way back, with what is written in it.
#[test]
fn a_text_is_gone_with_its_page() {
    for (mut world, done) in [(browser(), Ok(())), (world(), Err("still_there"))] {
        let form = Form::in_front_of(&world);
        let sent = returns(&mut world, move || form.page.leave());
        assert_eq!(sent, (done, true));
    }
}

#[test]
fn no_page_may_take_for_ever() {
    let last = LOADS_WITHIN.as_millis() as u64;
    for (after, loads, can) in [
        (699, false, true),
        (700, false, false),
        (700, true, true),
        (last - 1, true, true),
        (last, true, false),
    ] {
        let after = Duration::from_millis(after);
        assert_eq!(can_leave(after, || loads), can, "{after:?}, loads: {loads}");
    }
}
