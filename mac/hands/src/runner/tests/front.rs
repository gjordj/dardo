//! A helper of a mouse once took the front while the user was talking, and a
//! message to a terminal went nowhere.

use super::*;

/// It has no place in the Dock, and no window.
const HELPER: i32 = 900;

fn with_helper() -> World {
    let world = world();
    world.desk.open_app(HELPER, "Mouse", "org.example.mouse");
    world.desk.leave_the_dock(HELPER);
    world
}

fn notes() -> (Opening, bool) {
    (Opening::Place(Place::App("/Applications/Notes.app".into())), true)
}

/// Notes does when it is opened.
fn comes_back(world: &World) {
    let desk = world.desk.clone();
    world.mac.then(move || desk.bring_forward(NOTES));
}

#[test]
fn the_app_that_they_see_gets_the_front_back_before_anything_is_typed() {
    let mut world = with_helper();
    comes_back(&world);
    let drive = everywhere(Mode::Drive);
    assert!(world.act(text("hi"), &drive).is_ok());
    assert_eq!((world.front(), world.mac.opened()), (Some(NOTES), vec![notes()]));
    assert_eq!(world.sent.sent(), [(Input::Text("hi".into()), To::System)]);
    assert!(world.act(Action::Press(vec!["return"]), &drive).is_ok());
    assert_eq!(world.mac.opened(), [], "it is there already");
}

#[test]
fn nothing_is_typed_when_it_does_not_come_back() {
    let mut world = with_helper();
    for action in [text("hi"), Action::Press(vec!["return"]), Action::Hold("shift")] {
        assert_eq!(world.act(action, &everywhere(Mode::Drive)), Err("target_changed"));
        assert_eq!(world.sent.sent(), []);
    }
}

#[test]
fn what_reaches_its_place_anyway_waits_for_no_app() {
    let drive = everywhere(Mode::Drive);
    for action in [click(INSIDE), Action::Press(vec!["volumeup"]), Action::Move(OUTSIDE)] {
        let mut world = with_helper();
        world.act(action.clone(), &drive).unwrap();
        assert_eq!(
            (world.front(), world.mac.opened()),
            (Some(HELPER), vec![]),
            "{action:?}"
        );
    }
    // The keys go to the app itself.
    let mut world = with_helper();
    let behind = everywhere(Mode::Background);
    assert!(world.act(Action::Press(vec!["shift"]), &behind).is_ok());
    assert_eq!(
        (world.mac.opened(), world.keys()),
        (vec![], vec![("shift", To::Process(NOTES))])
    );
}

#[test]
fn a_helper_may_be_there_for_a_moment_or_about_to_show_a_window() {
    let gives_it_back = |desk: &FakeDesk| desk.bring_forward(NOTES);
    let shows_a_window = |desk: &FakeDesk| desk.open_window(3, HELPER, WINDOW);
    let cases: [(fn(&FakeDesk), i32); 2] = [(gives_it_back, NOTES), (shows_a_window, HELPER)];
    for (happens, front) in cases {
        let mut world = with_helper();
        let desk = world.desk.clone();
        let soon = thread::spawn(move || {
            thread::sleep(LOOK);
            happens(&desk);
        });
        assert!(world.act(text("hi"), &everywhere(Mode::Drive)).is_ok());
        assert_eq!((world.front(), world.mac.opened()), (Some(front), vec![]));
        soon.join().unwrap();
    }
}

#[test]
fn nothing_comes_forward_after_a_stop() {
    let mut world = with_helper();
    comes_back(&world);
    let ticket = world.brake.ticket();
    world.brake.pull();
    let typed = world
        .runner
        .run(&Order::Act(text("hi")), &everywhere(Mode::Drive), &ticket);
    assert_eq!(code(typed), Err("interrupted"));
    assert_eq!((world.front(), world.mac.opened()), (Some(HELPER), vec![]));
}
