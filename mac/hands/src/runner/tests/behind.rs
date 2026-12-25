//! A click into a window while another one has the keys: a mail is in front, and
//! beside it a sheet that nothing covers.

use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use super::tab::{has, window};
use super::*;

const MAILS: Rect = Rect::new(100.0, 100.0, 400.0, 300.0);
const IN_THE_MAIL: Point = Point::new(400.0, 150.0);
const SHEET: u32 = 3;
const SHEETS: Rect = Rect::new(600.0, 100.0, 400.0, 300.0);
const CELL: Point = Point::new(700.0, 200.0);
const BELOW: Point = Point::new(700.0, 300.0);
/// The window of whatever else comes up.
const ANOTHER: u32 = 8;
/// It has no place in the Dock.
const HELPER: i32 = 900;

const RAISED: [&str; 2] = ["AXMain = true", "AXRaise"];

/// Two windows of one app, side by side.
struct Pair {
    world: World,
    app: Arc<FakeElement>,
    mail: Arc<FakeElement>,
    sheet: Arc<FakeElement>,
}

/// Those of Notes, which is in front.
fn side_by_side() -> Pair {
    let world = world();
    world.desk.close_window(1);
    world.desk.open_window(SHEET, NOTES, SHEETS);
    world.desk.open_window(1, NOTES, MAILS);
    let mail = window("Mail", &[]).placed(MAILS);
    let sheet = window("Sheet", &[]).placed(SHEETS);
    let app = has(&world, NOTES, &[mail.clone(), sheet.clone()]);
    Pair {
        world,
        app,
        mail,
        sheet,
    }
}

/// The same, and Chat is in front, with a window that covers none of them.
fn behind_chat() -> Pair {
    let desk = side_by_side();
    desk.world.show_chat();
    let _ = desk.app.clone().taking(&["AXFrontmost"]);
    desk
}

impl Pair {
    /// What had been done to the sheet, and which app was in front, when the first
    /// event went out.
    fn first(&mut self, action: Action, scope: &Scope) -> (Vec<String>, Option<i32>) {
        let first: Arc<Mutex<(Vec<String>, Option<i32>)>> = Arc::default();
        let (seen, sheet, desk) = (first.clone(), self.sheet.clone(), self.world.desk.clone());
        self.world.sent.after(1, move || {
            *seen.lock().unwrap() = (sheet.done(), desk.active().map(|app| app.pid));
        });
        self.world.act(action, scope).unwrap();
        first.lock().unwrap().clone()
    }

    fn drive(&mut self, action: Action) -> Vec<String> {
        self.first(action, &everywhere(Mode::Drive)).0
    }

    /// How often a button went down since the last time, and where first.
    fn pressed(&self) -> (usize, Option<Point>) {
        let down = |(input, _)| match input {
            Input::Down { at, .. } => Some(at),
            _ => None,
        };
        let pressed: Vec<Point> = self.world.sent.sent().into_iter().filter_map(down).collect();
        (pressed.len(), pressed.first().copied())
    }
}

fn double(at: Point) -> Action {
    let (button, count) = (Button::Left, 2);
    Action::Click { at, button, count }
}

fn drag(from: Point, to: Point) -> Action {
    Action::Drag { from, to }
}

#[test]
fn a_window_that_is_clicked_comes_to_the_front_first() {
    for (action, times) in [(click(CELL), 1), (double(CELL), 2), (drag(CELL, BELOW), 1)] {
        for scope in [everywhere(Mode::Drive), only_notes(Mode::Drive)] {
            let mut desk = side_by_side();
            let (done, _) = desk.first(action.clone(), &scope);
            assert_eq!(done, RAISED, "{action:?}");
            assert_eq!(desk.sheet.done(), RAISED, "once");
            assert_eq!(
                desk.pressed(),
                (times, Some(CELL)),
                "and no click more than was asked for"
            );
            assert!(desk.mail.done().is_empty() && desk.world.mac.opened().is_empty());
        }
    }
}

#[test]
fn it_comes_also_for_a_button_that_stays_down() {
    let mut desk = side_by_side();
    assert!(desk.drive(Action::Move(CELL)).is_empty(), "nobody clicks yet");
    assert_eq!(desk.drive(Action::HoldMouse(Button::Left)), RAISED);
    assert_eq!(desk.pressed(), (1, Some(CELL)));
    desk.world.act(Action::ReleaseMouse, &everywhere(Mode::Drive)).unwrap();
    assert_eq!(desk.sheet.done(), RAISED, "it goes up where it went down");
}

#[test]
fn a_click_into_the_window_with_the_keys_asks_no_app() {
    let mut desk = side_by_side();
    // The address of a link, that a browser shows over its page.
    let strip = Rect::new(100.0, 380.0, 200.0, 20.0);
    desk.world.desk.open_window(ANOTHER, NOTES, strip);
    let before = [&desk.app, &desk.mail, &desk.sheet].map(|element| element.reads());
    for (action, scope) in [
        (click(IN_THE_MAIL), everywhere(Mode::Drive)),
        (double(IN_THE_MAIL), only_notes(Mode::Drive)),
    ] {
        let looks = desk.world.desk.looks();
        desk.world.act(action, &scope).unwrap();
        let looks = desk.world.desk.looks() - looks;
        assert_eq!(looks, 2, "one for an open menu, and one for all else: {scope:?}");
    }
    let after = [&desk.app, &desk.mail, &desk.sheet].map(|element| element.reads());
    assert_eq!((after, desk.pressed().0), (before, 3));
}

#[test]
fn the_app_of_a_window_comes_with_it() {
    let mut desk = behind_chat();
    later(&desk.world, |desk| desk.bring_forward(NOTES));
    let first = desk.first(click(CELL), &everywhere(Mode::Drive));
    assert_eq!(first, (RAISED.map(String::from).to_vec(), Some(NOTES)));
    assert_eq!(desk.app.done(), ["AXFrontmost = true"]);
    assert_eq!(desk.pressed(), (1, Some(CELL)));
    assert_eq!(desk.world.mac.opened(), [], "that would bring all its windows");
}

/// While the two apps change places, what Chat has under the sheet lies over it for a
/// moment. Notes hears that it is in front when that begins, or when it is over.
#[test]
fn a_click_waits_until_the_other_app_is_no_longer_over_it() {
    for hears_late in [false, true] {
        let mut desk = behind_chat();
        desk.world.desk.open_window(ANOTHER, CHAT, SHEETS);
        desk.world.desk.close_window(SHEET);
        desk.world.desk.open_window(SHEET, NOTES, SHEETS);
        let app = desk.app.clone().deaf_to(&["AXFrontmost"]);
        let app = app.with("AXFrontmost", Attribute::Flag(false));
        let (is_past, clicked) = (Arc::new(AtomicBool::new(false)), Arc::new(OnceLock::new()));
        let (passes, clicks) = (is_past.clone(), clicked.clone());
        later(&desk.world, move |desk| {
            let hears = || drop(app.clone().with("AXFrontmost", Attribute::Flag(true)));
            desk.bring_forward(NOTES);
            thread::sleep(2 * LOOK);
            desk.close_window(ANOTHER);
            desk.open_window(ANOTHER, CHAT, SHEETS);
            if !hears_late {
                hears();
            }
            thread::sleep(3 * LOOK);
            passes.store(true, Ordering::SeqCst);
            desk.close_window(ANOTHER);
            hears();
        });
        let clicks = move || clicks.set(is_past.load(Ordering::SeqCst)).unwrap();
        desk.world.sent.after(1, clicks);
        desk.world.act(click(CELL), &everywhere(Mode::Drive)).unwrap();
        assert_eq!(clicked.get(), Some(&true), "hears late: {hears_late}");
        assert_eq!(desk.pressed(), (1, Some(CELL)));
    }
}

/// An app that comes to the front can give the keys to the window that had them last.
#[test]
fn it_is_brought_once_more_when_its_app_came_with_another_window() {
    let mut desk = behind_chat();
    let (app, on) = (Arc::downgrade(&desk.app), desk.world.desk.clone());
    let (mail, sheet) = (desk.mail.clone(), desk.sheet.clone());
    let _ = desk.app.clone().meanwhile(move || {
        let is_front = on.active().is_some_and(|app| app.pid == NOTES);
        let has_it = if is_front && sheet.done() == RAISED {
            &mail
        } else {
            &sheet
        };
        let has_it: Handle = has_it.clone();
        let _ = app
            .upgrade()
            .unwrap()
            .with("AXFocusedWindow", Attribute::Element(has_it));
    });
    later(&desk.world, |desk| desk.bring_forward(NOTES));
    let done = desk.drive(click(CELL));
    assert_eq!(done, [RAISED, RAISED].concat());
    assert_eq!(desk.pressed(), (1, Some(CELL)));
}

#[test]
fn a_window_that_does_not_come_is_clicked_as_it_is() {
    // Its app says yes, and nothing happens.
    let mut desk = behind_chat();
    assert_eq!(desk.drive(click(CELL)), RAISED);
    assert_eq!(desk.pressed(), (1, Some(CELL)));
    // It takes no such thing, and nobody waits.
    let mut world = world();
    world.show_chat();
    let deaf = FakeElement::new("AXWindow").placed(MAILS);
    let app = has(&world, NOTES, std::slice::from_ref(&deaf));
    world.act(click(IN_THE_MAIL), &everywhere(Mode::Drive)).unwrap();
    assert_eq!((app.reads(), world.sent.sent().len()), (1, 3));
    assert_eq!(world.front(), Some(CHAT));
}

/// It stays the main one below that, and a click there means what it always did.
#[test]
fn what_belongs_to_a_window_may_lie_over_it() {
    let mut desk = side_by_side();
    let popover = Rect::new(300.0, 200.0, 150.0, 150.0);
    desk.world.desk.open_window(ANOTHER, NOTES, popover);
    assert!(desk.drive(click(IN_THE_MAIL)).is_empty());
    assert!(desk.mail.done().is_empty());
    assert_eq!(desk.pressed(), (1, Some(IN_THE_MAIL)));
}

#[test]
fn a_menu_a_panel_and_a_window_of_dardo_take_their_clicks_as_always() {
    let another = |pid, layer, area| Window {
        id: ANOTHER,
        pid,
        owner: String::new(),
        layer,
        area,
        alpha: 1.0,
    };
    let elsewhere = Rect::new(0.0, 500.0, 200.0, 200.0);
    for (shown, what) in [
        (
            another(NOTES, 101, elsewhere),
            "an open menu takes the click, wherever it goes",
        ),
        (another(CHAT, 3, SHEETS), "a panel"),
        (another(own(), 0, SHEETS), "Dardo's own"),
        (another(HELPER, 0, SHEETS), "what macOS shows, or a file panel"),
    ] {
        let mut desk = side_by_side();
        desk.world.desk.open_app(HELPER, "Panels", "org.example.panels");
        desk.world.desk.leave_the_dock(HELPER);
        desk.world.desk.bring_forward(NOTES);
        let window = window("Another", &[]).placed(shown.area);
        for pid in [CHAT, HELPER] {
            let app = has(&desk.world, pid, std::slice::from_ref(&window));
            let _ = app.taking(&["AXFrontmost"]);
        }
        desk.world.desk.show(shown);
        let scope = Scope {
            own: true,
            ..everywhere(Mode::Drive)
        };
        assert!(desk.first(click(CELL), &scope).0.is_empty(), "{what}");
        assert!(window.done().is_empty(), "{what}");
        assert_eq!(desk.pressed(), (1, Some(CELL)), "{what}");
    }
}

#[test]
fn where_nothing_may_come_to_the_front_nothing_does() {
    for mode in [Mode::Background, Mode::DryRun] {
        for scope in [everywhere(mode), only_notes(mode)] {
            let mut desk = side_by_side();
            desk.world.act(click(CELL), &scope).unwrap();
            assert!(desk.sheet.done().is_empty(), "{scope:?}");
        }
    }
}

/// An icon goes from a window behind into the one in front of it.
#[test]
fn a_window_stays_behind_when_it_would_cover_where_a_drag_ends() {
    let mut desk = side_by_side();
    let over = Rect::new(800.0, 100.0, 300.0, 300.0);
    desk.world.desk.open_window(ANOTHER, NOTES, over);
    let (free, covered) = (Point::new(750.0, 350.0), Point::new(900.0, 200.0));
    assert!(desk.drive(drag(CELL, covered)).is_empty());
    assert_eq!(desk.drive(drag(CELL, free)), RAISED);
}

/// The app has a question as soon as it is in front.
#[test]
fn what_came_up_there_meanwhile_is_not_clicked() {
    let mut desk = side_by_side();
    let on = desk.world.desk.clone();
    let _ = desk.sheet.clone().meanwhile(move || {
        on.close_window(ANOTHER);
        on.open_window(ANOTHER, NOTES, SHEETS);
    });
    let done = desk.world.act(click(CELL), &everywhere(Mode::Drive));
    assert_eq!(done, Err("stale_target"));
    assert_eq!(desk.pressed(), (0, None));
}

#[test]
fn nothing_comes_to_the_front_after_a_stop() {
    let mut desk = side_by_side();
    let brake = desk.world.brake.clone();
    let _ = desk.sheet.clone().meanwhile(move || brake.pull());
    let done = desk.world.act(click(CELL), &everywhere(Mode::Drive));
    assert_eq!(done, Err("interrupted"));
    assert_eq!((desk.sheet.done(), desk.pressed()), (vec![], (0, None)));
}

/// Its app tells of no windows, so only the click brings it there.
#[test]
fn what_is_typed_waits_for_a_window_that_only_the_click_brings() {
    let drive = everywhere(Mode::Drive);
    let mut world = world();
    world.show_chat();
    world.later(3, 3 * LOOK, |desk| desk.bring_forward(NOTES));
    world.act(click(IN_THE_MAIL), &drive).unwrap();
    assert_eq!((world.front(), world.sent.sent().len()), (Some(CHAT), 3), "at once");
    world.act(text("hi"), &drive).unwrap();
    assert_eq!(world.front(), Some(NOTES), "or Chat would have it");
    assert_eq!(world.sent.sent(), [(Input::Text("hi".into()), To::System)]);
}

/// The same with a window of the app that is in front.
#[test]
fn it_waits_also_for_another_window_of_the_same_app() {
    let drive = everywhere(Mode::Drive);
    let mut world = world();
    world.desk.open_window(ANOTHER, NOTES, SHEETS);
    world.later(3, 3 * LOOK, |desk| desk.open_window(1, NOTES, MAILS));
    world.act(click(IN_THE_MAIL), &drive).unwrap();
    let first = |world: &World| world.desk.windows()[0].id;
    assert_eq!(first(&world), ANOTHER);
    world.act(text("hi"), &drive).unwrap();
    assert_eq!(first(&world), 1);
}

#[test]
fn it_is_typed_all_the_same_when_no_window_comes() {
    let drive = everywhere(Mode::Drive);
    let mut world = world();
    world.show_chat();
    world.act(click(IN_THE_MAIL), &drive).unwrap();
    world.sent.sent();
    for sent in ["it waited once", "and no more"] {
        world.act(text(sent), &drive).unwrap();
        assert_eq!(world.sent.sent(), [(Input::Text(sent.into()), To::System)]);
        assert!(world.runner.late.is_none());
    }
}
