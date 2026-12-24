//! A window to pick a file in, of an app behind the others.

use std::slice;

use super::cancels::{button, once_told};
use super::tab::window;
use super::*;

const PANEL: Rect = Rect::new(120.0, 120.0, 300.0, 200.0);
/// In the window of Notes, beside the panel.
const BESIDE: Point = Point::new(110.0, 110.0);

/// It has this on it, and answers for all of it when somebody asks what is there.
fn panel(role: &str, id: &str, inside: &[Arc<FakeElement>]) -> Arc<FakeElement> {
    let panel = FakeElement::new(role).with("AXIdentifier", Attribute::Text(id.into()));
    panel.placed(PANEL).around(inside).answering_for_all()
}

fn cancel() -> Arc<FakeElement> {
    button("Cancel").placed(Rect::new(140.0, 140.0, 100.0, 20.0))
}

/// It is in front of a window of Notes, and a sheet hangs on that. `front`: what
/// has the keys. The answer is the app.
fn shows(world: &World, panel: &Arc<FakeElement>, front: &Arc<FakeElement>) -> Arc<FakeElement> {
    let below = window("Notes", &[]).placed(Rect::new(100.0, 100.0, 400.0, 300.0));
    let app = FakeElement::new("AXApplication").of(NOTES);
    let role = (panel.clone() as Handle).text("AXRole");
    let app = match role.as_deref() {
        Some("AXSheet") => app.around(&[below.around(slice::from_ref(panel))]),
        _ => app.around(&[below, panel.clone()]),
    };
    let app = app.with("AXFocusedWindow", Attribute::Element(front.clone()));
    world.desk.describe(NOTES, app.clone());
    app
}

fn has_keys(world: &World, panel: &Arc<FakeElement>) {
    shows(world, panel, panel);
}

/// Once somebody pressed that.
fn has_keys_then(world: &World, no: &Arc<FakeElement>, window: Arc<FakeElement>) {
    let desk = world.desk.clone();
    let app = FakeElement::new("AXApplication").of(NOTES);
    let app = app.with("AXFocusedWindow", Attribute::Element(window));
    once_told(no, move || desk.describe(NOTES, app));
}

fn escape() -> Action {
    Action::Press(vec!["escape"])
}

#[test]
fn a_click_presses_the_button_in_it() {
    let mut world = world();
    let no = cancel();
    has_keys(&world, &panel("AXSheet", "open-panel", slice::from_ref(&no)));
    world.act(click(INSIDE), &only_notes(Mode::Background)).unwrap();
    assert_eq!(no.done(), ["AXPress"]);
    assert!(world.sent.sent().is_empty());
}

#[test]
fn an_escape_presses_the_button_that_says_no_until_it_has_gone() {
    for (role, id) in [("AXSheet", "open-panel"), ("AXWindow", "save-panel")] {
        let mut world = world();
        let no = cancel();
        let panel = panel(role, id, &[button("Open"), no.clone()]);
        has_keys(&world, &panel);
        has_keys_then(&world, &no, window("Notes", &[]));
        world.act(escape(), &only_notes(Mode::Background)).unwrap();
        assert_eq!(no.done(), ["AXPress"], "{role}");
        assert!(world.sent.sent().is_empty());
    }
    let mut world = world();
    has_keys(&world, &panel("AXSheet", "open-panel", &[cancel()]));
    assert_eq!(
        world.act(escape(), &only_notes(Mode::Background)),
        Err("not_closed"),
        "it is there still"
    );
}

/// The field with the name says that it did, and nothing happens.
#[test]
fn a_return_presses_the_button_that_goes_on() {
    let saves = |enabled| {
        let named = Attribute::Text("OKButton".into());
        let save = button("Save").with("AXIdentifier", named);
        save.with("AXEnabled", Attribute::Flag(enabled))
    };
    let (mut world, save) = (world(), saves(true));
    let name = FakeElement::new("AXTextField").of(NOTES).doing(&["AXConfirm"]);
    let has_the_caret = |world: &World, panel: &Arc<FakeElement>| {
        let caret: Handle = name.clone();
        let _ = shows(world, panel, panel).with("AXFocusedUIElement", Attribute::Element(caret));
    };
    has_the_caret(
        &world,
        &panel("AXWindow", "save-panel", &[name.clone(), cancel(), save.clone()]),
    );
    has_keys_then(&world, &save, window("Notes", &[]));
    let enter = || Action::Press(vec!["return"]);
    world.act(enter(), &only_notes(Mode::Background)).unwrap();
    assert_eq!(save.done(), ["AXPress"]);

    let save = saves(false);
    has_the_caret(&world, &panel("AXWindow", "open-panel", &[name.clone(), save.clone()]));
    let came = world.act(enter(), &only_notes(Mode::Background));
    assert_eq!(came, Err("not_in_background"), "nothing is chosen yet");
    assert!(save.done().is_empty() && name.done().is_empty() && world.sent.sent().is_empty());
}

/// Whether to write over a file.
#[test]
fn what_it_asks_itself_hangs_on_it_and_hears_nothing_either() {
    let mut world = world();
    let no = cancel();
    let asks = FakeElement::new("AXSheet").around(&[button("Replace"), no.clone()]);
    // It is longer than the window that it hangs on.
    let asks = asks.placed(Rect::new(130.0, 130.0, 200.0, 250.0));
    let panel = panel("AXWindow", "save-panel", &[button("Cancel"), asks.clone()]);
    shows(&world, &panel, &asks);
    let behind = only_notes(Mode::Background);
    for order in [Action::Press(vec!["return"]), click(Point::new(200.0, 370.0))] {
        assert_eq!(world.act(order, &behind), Err("not_in_background"));
    }
    has_keys_then(&world, &no, panel);
    world.act(escape(), &behind).unwrap();
    assert_eq!(no.done(), ["AXPress"]);
    assert!(world.sent.sent().is_empty());
}

#[test]
fn what_would_not_get_there_is_not_sent() {
    let row = FakeElement::new("AXRow").of(NOTES).titled("a file");
    let row = row.placed(Rect::new(140.0, 140.0, 100.0, 20.0));
    // It takes the caret, and no text.
    let search = FakeElement::new("AXTextField").of(NOTES).taking(&["AXFocused"]);
    let search = search.placed(Rect::new(300.0, 140.0, 100.0, 20.0));
    let right = Action::Click {
        at: INSIDE,
        button: Button::Right,
        count: 1,
    };
    for order in [
        Order::Act(Action::Press(vec!["return"])),
        Order::Act(text("report")),
        Order::Act(click(INSIDE)),
        Order::Act(right),
        Order::Act(scroll(INSIDE, Reach::Pixels(0, 100))),
        using(use_of(&row, Deed::Press)),
        using(use_of(&search, Deed::Type("report".into()))),
        // It has no button that says no.
        Order::Act(escape()),
    ] {
        let mut world = world();
        has_keys(&world, &panel("AXSheet", "open-panel", &[search.clone(), row.clone()]));
        assert_eq!(
            code(world.run(order, &only_notes(Mode::Background))),
            Err("not_in_background")
        );
        assert!(world.sent.sent().is_empty());
    }
}

#[test]
fn all_else_is_sent_as_ever() {
    let behind = only_notes(Mode::Background);
    let mut world = world();
    has_keys(&world, &panel("AXWindow", "open-panel", &[cancel()]));
    world.act(click(BESIDE), &behind).unwrap();
    assert!(!world.sent.sent().is_empty(), "that is in another window");
    world
        .act(Action::ReleaseAll, &behind)
        .expect("what is held can always be let go");
    world.act(escape(), &everywhere(Mode::Drive)).unwrap();
    assert_eq!(
        world.keys(),
        [("escape", To::System)],
        "in front the Mac knows who has the keys"
    );
    has_keys(&world, &panel("AXSheet", "", &[cancel()]));
    world.act(escape(), &behind).unwrap();
    assert_eq!(
        world.keys(),
        [("escape", To::Process(NOTES))],
        "the app draws that one itself"
    );
}
