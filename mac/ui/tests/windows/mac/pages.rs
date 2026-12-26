//! The window with the list of its pages: where all of it stands, and how one gets
//! from page to page.

use dardo_app::{View, Wish};
use dardo_lines::itself::ONLY_SHOWS;
use dardo_ui::testing::host::Key;
use dardo_ui::testing::{Shown, Window, samples};
use objc2::rc::Retained;
use objc2::{DowncastTarget, MainThreadMarker};
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControlStateValueOn, NSEvent, NSEventModifierFlags, NSEventType, NSTableView,
    NSTextField, NSView, NSWindow, NSWindowButton,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::look;
use super::stage::Stage;

/// The list, from its top to its end, and how far down each page is.
const LIST: [(Window, &str, f64); 8] = [
    (Window::Say, "What you can say", 69.0),
    (Window::News, "What’s new", 104.0),
    (Window::MyWords, "My words", 169.0),
    (Window::Shortcuts, "Shortcuts", 204.0),
    (Window::History, "History", 239.0),
    (Window::General, "General", 304.0),
    (Window::BeforeItActs, "Before it acts", 339.0),
    (Window::Privacy, "Privacy", 374.0),
];
const SEARCH: &str = "Search your history";
/// As AppKit writes the arrows, and Esc.
pub const LEFT: &str = "\u{F702}";
pub const RIGHT: &str = "\u{F703}";
const DOWN: &str = "\u{F701}";
const UP: &str = "\u{F700}";
const ESC: &str = "\u{1B}";
const RETURN: &str = "\r";

/// The settings are open, at their first page.
fn open(view: View, mtm: MainThreadMarker) -> Stage {
    let stage = Stage::new(view, mtm);
    stage.hot_key(Key::Open);
    stage.press("Open the settings");
    stage.window().layoutIfNeeded();
    stage
}

fn turn(stage: &Stage, page: &str) {
    stage.press(page);
    stage.window().layoutIfNeeded();
}

/// From the left and from the top of the window, and how wide and how high.
pub fn place(view: &NSView) -> [f64; 4] {
    let there = view.convertRect_toView(view.bounds(), None);
    let window = view.window().expect("it is in one").frame().size;
    [
        there.origin.x,
        window.height - there.max().y,
        there.size.width,
        there.size.height,
    ]
}

pub fn middle([left, top, wide, high]: [f64; 4]) -> [f64; 2] {
    [left + wide / 2.0, top + high / 2.0]
}

/// What it stands in.
fn around(view: &NSView) -> Retained<NSView> {
    // SAFETY: nobody takes it away meanwhile.
    unsafe { view.superview() }.expect("it is in another one")
}

/// Who gets a click there.
fn clicked(window: &NSWindow, [left, top]: [f64; 2]) -> Retained<NSView> {
    let all = around(&window.contentView().expect("a window has one"));
    let there = NSPoint::new(left, window.frame().size.height - top);
    all.hitTest(there).expect("somebody gets it")
}

pub fn key(writes: &str, held: NSEventModifierFlags) -> Retained<NSEvent> {
    let code = if writes == ESC { 53 } else { 0 };
    let writes = NSString::from_str(writes);
    let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        NSEventType::KeyDown, NSPoint::ZERO, held, 0.0, 0, None, &writes, &writes, false, code,
    );
    event.expect("an event")
}

/// Whoever has the keyboard hears the key.
fn press(stage: &Stage, writes: &str) {
    let writer = stage.window().firstResponder().expect("somebody has the keyboard");
    writer.keyDown(&key(writes, NSEventModifierFlags(0)));
}

fn has_the_keyboard<T: DowncastTarget>(stage: &Stage) -> Option<Retained<T>> {
    stage.window().firstResponder()?.downcast().ok()
}

pub fn every_part_is_where_the_drawing_has_it(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    let window = stage.window();
    assert_eq!(window.frame().size, NSSize::new(706.0, 476.0));
    for (_, name, top) in LIST {
        assert_eq!(
            place(&stage.named::<NSButton>(name)),
            [16.0, top, 184.0, 34.0],
            "{name}"
        );
    }
    for (name, top) in [("Learn", 48.0), ("Yours", 148.0), ("Settings", 283.0)] {
        assert_eq!(place(&stage.saying(name))[..2], [24.0, top], "{name}");
    }
    // The title, on a line with what is beside it, and the first row of the page.
    let near = |[left, top]: [f64; 2], [x, y]: [f64; 2]| (left - x).abs() <= 1.0 && (top - y).abs() <= 1.0;
    let title = place(&stage.saying("General"));
    assert!(near([title[0], middle(title)[1]], [242.0, 47.0]), "{title:?}");
    let first = place(&stage.saying("Microphone"));
    assert!(near([first[0], middle(first)[1]], [272.0, 100.0]), "{first:?}");
    let switch = place(&stage.named::<NSButton>("Open at login"));
    assert_eq!(switch[0] + switch[2], 670.0, "{switch:?}");
    let version = place(&stage.named::<NSButton>("1.2.3"));
    // What it lies on under the pointer goes farther than its words.
    assert!(
        near([version[0] + 10.0, middle(version)[1]], [24.0, 446.0]),
        "{version:?}"
    );

    turn(&stage, "History");
    let field = around(&stage.named::<NSTextField>(SEARCH));
    let [left, top, wide, high] = place(&field);
    // The light around it is not counted.
    assert_eq!(
        [left + 6.0, top + 6.0, wide - 12.0, high - 12.0],
        [536.0, 33.0, 150.0, 28.0]
    );
    turn(&stage, "Before it acts");
    let way = |name: &str| place(&stage.named::<NSButton>(name));
    let (first, last) = (way("Count down"), way("At once"));
    assert!(
        near([first[0], last[0] + last[2]], [242.0, 670.0]),
        "{first:?} {last:?}"
    );
}

pub fn a_click_opens_a_page_and_the_window_stays(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    let window = stage.window();
    let frame = window.frame();
    for (page, name, _) in LIST.into_iter().rev() {
        turn(&stage, name);
        assert_eq!(stage.app.shown(), [Shown::Window(page)]);
        let is_chosen = |name: &str| stage.named::<NSButton>(name).state() == NSControlStateValueOn;
        let chosen: Vec<&str> = LIST
            .map(|(_, name, _)| name)
            .into_iter()
            .filter(|name| is_chosen(name))
            .collect();
        assert_eq!(chosen, [name]);
        assert_eq!(window.title().to_string(), name, "one hears it");
        let says = stage.named::<NSButton>(name).accessibilityIdentifier();
        let says = says.map(|says| says.to_string());
        assert_eq!(says.as_deref(), Some(ONLY_SHOWS), "the agent may go there: {name}");
        assert!(stage.window() == window && window.frame() == frame, "{name}");
    }
}

pub fn the_settings_open_where_they_were_the_last_time(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    turn(&stage, "Privacy");
    turn(&stage, "My words");
    stage.close();
    assert_eq!(stage.app.shown(), []);
    stage.app.open_again();
    assert_eq!(stage.app.shown(), [Shown::Window(Window::Privacy)], "of the settings");
}

pub fn the_arrows_go_from_page_to_page_and_esc_closes_the_window(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    let lit = || {
        let lit = has_the_keyboard::<NSButton>(&stage).and_then(|lit| lit.accessibilityLabel());
        lit.map(|name| name.to_string())
    };
    assert_eq!(lit().as_deref(), Some("General"), "the page that they look at");
    for (arrow, page, name) in [
        (DOWN, Window::BeforeItActs, "Before it acts"),
        (DOWN, Window::Privacy, "Privacy"),
        (DOWN, Window::Privacy, "Privacy"),
        (UP, Window::BeforeItActs, "Before it acts"),
        (UP, Window::General, "General"),
        (UP, Window::History, "History"),
    ] {
        press(&stage, arrow);
        assert_eq!(stage.app.shown(), [Shown::Window(page)]);
        assert_eq!(lit().as_deref(), Some(name));
    }
    // From row to row, once one of them has the keyboard.
    stage.window().layoutIfNeeded();
    let last = "What is on my calendar tomorrow?, 15:01";
    stage.window().makeFirstResponder(Some(&stage.named::<NSButton>(last)));
    press(&stage, DOWN);
    assert_eq!(lit().as_deref(), Some("Put the March invoices in one folder, 14:39"));
    press(&stage, RETURN);
    stage.saying("Put the March invoices in one folder");
    assert_eq!(stage.app.shown(), [Shown::Window(Window::History)]);
    assert_eq!(lit().as_deref(), Some("History"), "the row that had it is gone");
    press(&stage, ESC);
    assert_eq!(stage.app.shown(), []);
}

pub fn the_field_to_look_for_something_is_a_key_and_a_click_away(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    let window = stage.window();
    let find = key("f", NSEventModifierFlags::Command);
    assert!(!window.performKeyEquivalent(&find), "there is nothing to look for here");
    turn(&stage, "History");
    assert!(window.performKeyEquivalent(&find));
    let field = stage.named::<NSTextField>(SEARCH);
    assert!(field.currentEditor().is_some(), "one can write in it");
    let there = clicked(&window, middle(place(&around(&field))));
    assert!(
        there.isDescendantOf(&around(&field)),
        "macOS has nothing over it: {there:?}"
    );
    let table = look::first::<NSTableView>(&window.contentView().expect("a window has one"));
    let all = table.numberOfRows();
    stage.enter(SEARCH, "invoices");
    assert_eq!(
        (all > 2, table.numberOfRows()),
        (true, 2),
        "the day, and the one that has it"
    );
}

pub fn what_holds_of_three_is_seen_heard_and_a_key_away(mtm: MainThreadMarker) {
    let mut stage = open(samples::ready(), mtm);
    turn(&stage, "Before it acts");
    let holds = |stage: &Stage, name: &str| stage.named::<NSButton>(name).state() == NSControlStateValueOn;
    assert!(holds(&stage, "Count down") && stage.has("Seconds to cancel"));
    stage
        .window()
        .makeFirstResponder(Some(&stage.named::<NSButton>("Count down")));
    stage.wishes();
    press(&stage, RIGHT);
    let Some(Wish::Change(change)) = stage.wishes().pop() else {
        panic!("the settings are others");
    };
    stage.app.hear(samples::with(samples::ready(), change));
    assert!(holds(&stage, "Ask me") && !holds(&stage, "Count down"));
    let lit = has_the_keyboard::<NSButton>(&stage).expect("the way that holds has it");
    assert!(lit == stage.named::<NSButton>("Ask me"));
    assert!(
        !stage.has("Seconds to cancel") && !stage.has("Pay"),
        "who is asked needs none of it"
    );
}

pub fn the_button_that_closes_it_stays_on_the_plate_of_the_list(mtm: MainThreadMarker) {
    let stage = open(samples::ready(), mtm);
    let window = stage.window();
    let button = || {
        let button = window.standardWindowButton(NSWindowButton::CloseButton);
        middle(place(&button.expect("one can close it")))
    };
    assert_eq!(button(), [30.5; 2]);
    // Another title, and another height.
    turn(&stage, "Privacy");
    assert_eq!(button(), [30.5; 2]);
    let NSRect { origin, size } = window.frame();
    window.setFrame_display(NSRect::new(origin, NSSize::new(size.width, 600.0)), false);
    window.layoutIfNeeded();
    assert_eq!(button(), [30.5; 2]);
    assert!(
        clicked(&window, [30.5; 2]).downcast::<NSButton>().is_ok(),
        "a click closes it"
    );
}

pub fn it_gets_higher_and_no_wider(mtm: MainThreadMarker) {
    let stage = open(samples::busy(200), mtm);
    let window = stage.window();
    turn(&stage, "History");
    let list = || look::first::<NSTableView>(&window.contentView().expect("a window has one"));
    let seen = || list().visibleRect().size.height;
    let (rows, under, first) = (seen(), place(&stage.named::<NSButton>("Delete all")), LIST[0].1);
    let [version, page] = [
        place(&stage.named::<NSButton>("1.2.3")),
        place(&stage.named::<NSButton>(first)),
    ];
    let NSRect { origin, size } = window.frame();
    window.setFrame_display(NSRect::new(origin, NSSize::new(size.width, size.height + 200.0)), false);
    window.layoutIfNeeded();
    assert_eq!(seen(), rows + 200.0, "one sees more of a long page");
    let lower = |name: &str| place(&stage.named::<NSButton>(name))[1];
    assert_eq!(
        [lower("Delete all"), lower("1.2.3")],
        [under[1] + 200.0, version[1] + 200.0]
    );
    assert_eq!(lower(first), page[1], "and the list begins where it did");
    assert_eq!(window.contentMinSize(), size);
    assert_eq!(window.contentMaxSize().width, size.width);
}

pub fn a_page_begins_at_its_top_and_a_long_one_stays_where_it_was(mtm: MainThreadMarker) {
    let words: Vec<String> = (0..60).map(|word| format!("Word {word}")).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let view = samples::with_words(&words);
    let orders = samples::busy(200).orders;
    let stage = open(View { orders, ..view }, mtm);
    turn(&stage, "My words");
    let top = |name: &str| place(&stage.named::<NSButton>(name))[1];
    let begins = top("Remove Word 59");
    let row = stage.named::<NSButton>("Remove Word 0");
    row.scrollRectToVisible(row.bounds());
    assert!(top("Remove Word 59") < begins, "they have scrolled it");
    turn(&stage, "History");
    let list = || look::first::<NSTableView>(&stage.window().contentView().expect("a window has one"));
    list().scrollRowToVisible(150);
    let there = list().visibleRect();
    turn(&stage, "My words");
    assert_eq!(top("Remove Word 59"), begins);
    turn(&stage, "History");
    assert_eq!(list().visibleRect(), there, "they find again what they looked at");
}
