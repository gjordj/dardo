//! The windows together: what opens, what closes, and what the app hears.

use std::sync::Arc;

use dardo_app::{Settings, Shortcut, View, Wish};
use dardo_lines::itself::Part;
use dardo_ui::testing::host::*;
use dardo_ui::testing::samples::with;
use dardo_ui::testing::{Shown, Window, samples};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControlStateValueOff, NSControlStateValueOn, NSEvent, NSEventModifierFlags,
    NSEventType, NSPopUpButton, NSTableView, NSTextField, NSWindowSharingType,
};
use objc2_foundation::{NSPoint, NSString};
use tokio::sync::mpsc::error::TryRecvError;

use super::look;
use super::stage::{Mac, Stage};

/// The last one that is over among the samples, in the box.
const LAST: &str = "What is on my calendar tomorrow?, 15:01";
const ESC: u16 = 53;
const RETURN: u16 = 36;
const DOWN: u16 = 125;
const UP: u16 = 126;

fn key(code: u16, modifiers: NSEventModifierFlags) -> Retained<NSEvent> {
    event(NSEventType::KeyDown, code, modifiers)
}

fn event(kind: NSEventType, code: u16, modifiers: NSEventModifierFlags) -> Retained<NSEvent> {
    let writes = NSString::from_str(if code == RETURN { "\r" } else { "" });
    let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        kind, NSPoint::ZERO, modifiers, 0.0, 0, None, &writes, &writes, false, code,
    );
    event.expect("an event")
}

pub fn the_shortcut_opens_the_box_under_the_menu_bar_and_closes_it(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    assert_eq!(stage.app.shown(), []);
    stage.hot_key(Key::Open);
    assert_eq!(stage.app.shown(), [Shown::Box]);
    let frame = stage.window().frame();
    assert_eq!((frame.mid().x, frame.max().y, frame.size.width), (960.0, 1047.0, 380.0));
    stage.hot_key(Key::Open);
    assert_eq!(stage.app.shown(), []);
    assert!(stage.wishes().is_empty(), "that is all of it");
}

pub fn the_box_grows_downwards_for_what_is_wrong(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    let small = stage.window().frame();
    stage.app.hear(samples::broken());
    let tall = stage.window().frame();
    assert!(small.size.height < tall.size.height);
    assert_eq!((tall.min().x, tall.max().y), (small.min().x, small.max().y));
    stage.app.hear(samples::ready());
    assert_eq!(stage.window().frame(), small);
}

pub fn the_arrows_and_return_do_what_they_do_in_a_menu(mtm: MainThreadMarker) {
    let ready = samples::ready();
    let one = View {
        orders: Arc::new(ready.orders[..1].to_vec()),
        ..ready
    };
    let mut stage = Stage::new(one, mtm);
    let press = |stage: &Stage, code: u16| stage.app.key_down(&key(code, NSEventModifierFlags(0)));
    assert!(!press(&stage, DOWN), "it is for somebody else");
    stage.hot_key(Key::Open);
    let lit = |stage: &Stage| {
        let lit = stage
            .window()
            .firstResponder()
            .and_then(|lit| lit.downcast::<NSButton>().ok());
        lit.and_then(|lit| lit.accessibilityLabel())
            .map(|name| name.to_string())
    };
    assert_eq!(lit(&stage), None);
    assert!(!press(&stage, RETURN), "there is nothing to press");
    for (code, name) in [
        (UP, "Quit"),
        (DOWN, "Quit"),
        (UP, "Open the settings"),
        (UP, "Work behind my windows"),
        (UP, LAST),
        (UP, "Live"),
        (UP, "Mute and unmute"),
        (UP, "Mute and unmute"),
        (DOWN, "Live"),
    ] {
        assert!(press(&stage, code));
        assert_eq!(lit(&stage).as_deref(), Some(name));
    }
    assert!(press(&stage, RETURN));
    assert!(matches!(stage.wishes()[..], [Wish::Live(false)]));
    assert_eq!(stage.app.shown(), [Shown::Box], "one sees that it is off");
    stage.hot_key(Key::Open);
    stage.hot_key(Key::Open);
    assert_eq!(lit(&stage), None, "it begins again");
}

pub fn the_box_closes_with_esc_and_when_they_go_elsewhere(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    let esc = key(ESC, NSEventModifierFlags(0));
    stage.hot_key(Key::Open);
    assert!(
        !stage.app.key_down(&key(0, NSEventModifierFlags(0))),
        "an a means nothing"
    );
    assert!(stage.app.key_down(&esc));
    assert_eq!(stage.app.shown(), []);
    assert!(!stage.app.key_down(&esc), "it is for somebody else now");

    stage.hot_key(Key::Open);
    let window = stage.window();
    // What AppKit does when another window gets the keyboard.
    window.resignKeyWindow();
    assert_eq!(stage.app.shown(), []);
}

pub fn the_click_that_closes_the_box_does_not_open_it_again(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.app.clicked();
    assert_eq!(stage.app.shown(), [Shown::Box]);
    // The mouse goes down on the icon, and AppKit closes the box.
    stage.window().resignKeyWindow();
    // It goes up again.
    stage.app.clicked();
    assert_eq!(stage.app.shown(), []);
}

pub fn the_app_behind_gets_the_keyboard_after_the_last_of_ours(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    let left = || {
        stage.settle();
        stage.mac.left.get()
    };
    stage.hot_key(Key::Open);
    stage.press("Open the settings");
    assert_eq!(left(), 0, "the settings open as the box closes");
    stage.press("Open my words");
    stage.close();
    assert_eq!(left(), 0, "the settings are still there");
    stage.app.open_again();
    stage.close();
    assert_eq!(left(), 1);
    stage.hot_key(Key::Open);
    stage.hot_key(Key::Open);
    assert_eq!(left(), 2, "the box, too");
}

pub fn the_menus_have_the_keys_that_one_expects_in_a_field(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    let menus = stage.app.menu().itemArray();
    let items = menus
        .iter()
        .flat_map(|menu| menu.submenu().expect("a menu").itemArray());
    let keys: Vec<String> = items.map(|item| item.keyEquivalent().to_string()).collect();
    assert_eq!(keys, [",", "q", "z", "Z", "x", "c", "v", "a", "w"]);
}

pub fn a_window_shows_what_is_new_only_while_it_is_open(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    stage.app.hear(samples::broken());
    assert!(stage.has("Try again"));
    stage.hot_key(Key::Open);
    stage.app.hear(samples::ready());
    assert!(stage.has("Try again"), "nobody sees it");
    stage.hot_key(Key::Open);
    assert!(!stage.has("Try again"));
}

/// In a screenshot, a recording or a screen that is shared.
pub fn others_see_all_of_them_until_the_user_turns_that_off(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    let menu_box = stage.window();
    stage.press("Open the settings");
    let settings = stage.window();
    let sharing = || [&menu_box, &settings].map(|window| window.sharingType());
    assert_eq!(sharing(), [NSWindowSharingType::ReadOnly; 2]);
    stage
        .app
        .hear(with(samples::ready(), |settings| settings.in_screenshots = false));
    assert_eq!(sharing(), [NSWindowSharingType::None; 2]);
    stage.press("Open my words");
    assert_eq!(stage.window().sharingType(), NSWindowSharingType::None);
}

pub fn the_settings_find_out_what_they_show(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    stage.press("Open the settings");
    assert_eq!(stage.app.shown(), [Shown::Window(Window::Settings)]);
    assert!(matches!(stage.wishes()[..], [Wish::SeeVersion]));
    let microphone = stage.named::<NSPopUpButton>("Microphone");
    let names = microphone.itemTitles();
    assert!(names.iter().any(|name| name.to_string() == "Studio Display Microphone"));
    stage.press("GitHub");
    assert_eq!(*stage.mac.pages.borrow(), ["https://github.com/manurueda/dardo"]);
}

pub fn what_takes_a_moment_comes_later(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    stage.press("Open the settings");
    let opens = stage.named::<NSButton>("Open at login");
    assert_eq!(opens.state(), NSControlStateValueOff);
    stage.wait_until(|| opens.state() == NSControlStateValueOn);
    stage.press("Open at login");
    stage.wait_until(|| opens.state() == NSControlStateValueOff);
}

pub fn permissions_are_looked_at_for_as_long_as_they_show(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    stage.wishes();
    stage.app.came_to_the_front();
    assert!(stage.wishes().is_empty(), "nobody looks");
    stage.app.hear(samples::installed());
    assert_eq!(stage.app.shown(), [Shown::Window(Window::FirstSteps)]);
    stage.wishes();
    stage.app.came_to_the_front();
    assert!(matches!(stage.wishes()[..], [Wish::SeePermissions]));
    stage.wait(1.1);
    assert!(matches!(stage.wishes()[..], [Wish::SeePermissions]));
    stage.close();
    stage.wait(1.1);
    assert!(stage.wishes().is_empty());
}

pub fn the_first_steps_open_by_themselves_and_go(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::installed(), mtm);
    assert_eq!(stage.app.shown(), [Shown::Window(Window::FirstSteps)]);
    stage.wishes();
    stage.press("Allow");
    assert!(matches!(stage.wishes()[..], [Wish::Agree(true), Wish::Allow]));
    stage.app.hear(samples::allowing());
    assert!(!stage.has("Allow"), "macOS has the word");
    stage.app.hear(samples::refused());
    stage.press("Open System Settings");
    assert!(matches!(stage.wishes()[..], [Wish::OpenSystemSettings]));
    stage.app.hear(samples::stale());
    stage.press("Restart Dardo");
    assert!(stage.mac.comes_back.get() && stage.mac.has_quit.get());

    // Dardo is opened again, before all of it is there and after that.
    stage.close();
    assert_eq!(stage.app.shown(), []);
    stage.app.open_again();
    assert_eq!(stage.app.shown(), [Shown::Window(Window::FirstSteps)]);
    stage.app.hear(samples::ready());
    assert_eq!(stage.app.shown(), [], "they are done");
    for _ in 0..2 {
        stage.app.open_again();
        assert_eq!(stage.app.shown(), [Shown::Window(Window::Settings)]);
    }
}

pub fn the_agent_opens_a_window_and_hears_its_number(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    let parts = [
        (Part::Settings, Shown::Window(Window::Settings)),
        (Part::History, Shown::Window(Window::History)),
        (Part::MyWords, Shown::Window(Window::MyWords)),
        (Part::Shortcuts, Shown::Window(Window::Shortcuts)),
        (Part::Menu, Shown::Box),
        // It is there already.
        (Part::Settings, Shown::Window(Window::Settings)),
    ];
    for (part, shown) in parts {
        let number = stage.ask(part, true);
        assert!(stage.app.shown().contains(&shown), "{part:?}");
        assert_eq!(number, stage.mac.number(&stage.window()), "{part:?}");
    }
    assert_eq!(stage.mac.front.borrow().len(), parts.len());
    assert!(!stage.app.shown().contains(&Shown::Box), "it goes with the next one");
    let finds_out = |wish: &Wish| matches!(wish, Wish::SeeVersion);
    assert!(stage.wishes().iter().any(finds_out), "as when the user opens it");
}

pub fn a_window_behind_takes_nothing_from_the_user(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    assert_eq!(stage.ask(Part::History, false), Some(2));
    assert_eq!(stage.app.shown(), [Shown::Box, Shown::Window(Window::History)]);
    assert_eq!(stage.mac.front.borrow().len(), 1, "theirs");
    stage.hot_key(Key::Open);
    assert_eq!(stage.ask(Part::Menu, false), None, "it would be gone at once");
    assert_eq!(stage.app.shown(), [Shown::Window(Window::History)]);
}

pub fn what_a_window_asks_goes_away_when_they_cancel(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    stage.ask(Part::History, true);
    assert!(!stage.cancel(), "it asks nothing");
    stage.press("Delete all");
    assert!(stage.has("Delete"));
    assert!(stage.cancel());
    assert!(stage.has("Delete all") && !stage.has("Delete"));

    stage.ask(Part::Menu, true);
    let ours = stage.mac.ours.borrow().clone();
    stage.choose("Mute and unmute", "Other keys…");
    assert!(stage.has("Cancel") && stage.mac.ours.borrow().is_empty());
    assert!(stage.cancel());
    assert_eq!(*stage.mac.ours.borrow(), ours, "the keys are what they were");
    assert!(!stage.has("Cancel") && !stage.cancel(), "once");
    let changes = |wish: &Wish| matches!(wish, Wish::Forget | Wish::Change(_));
    assert!(!stage.wishes().iter().any(changes));
}

/// As in every question of a Mac, and Return says yes to none of them.
pub fn esc_keeps_what_a_window_asks_about(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::with_shortcuts(&[("agenda", "abre Calendar")]), mtm);
    let press = |stage: &Stage, code: u16| stage.app.key_down(&key(code, NSEventModifierFlags(0)));
    // Also through a button that has the key.
    let does = |stage: &Stage, code: u16| {
        press(stage, code) || stage.window().performKeyEquivalent(&key(code, NSEventModifierFlags(0)))
    };
    stage.ask(Part::History, true);
    assert!(!press(&stage, ESC), "it asks nothing");
    stage.press("Delete all");
    assert!(!does(&stage, RETURN));
    assert!(!stage.app.key_down(&key(ESC, NSEventModifierFlags::Command)));
    assert!(stage.has("Delete"));
    assert!(press(&stage, ESC));
    assert!(stage.has("Delete all") && !stage.has("Delete"));
    assert!(!press(&stage, ESC), "it is for somebody else now");

    stage.ask(Part::Shortcuts, true);
    let new = "Cuando diga agenda, abre Notas";
    stage.enter("Add a shortcut", new);
    assert!(stage.has("Change it"));
    assert!(!does(&stage, RETURN));
    assert!(press(&stage, ESC));
    assert!(!stage.has("Change it"));
    let written = stage.named::<NSTextField>("Add a shortcut").stringValue();
    assert_eq!(written.to_string(), new, "to write it another way");
    let changes = |wish: &Wish| matches!(wish, Wish::Forget | Wish::Change(_));
    assert!(!stage.wishes().iter().any(changes));
}

pub fn what_is_missing_leads_to_them_again(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::installed(), mtm);
    stage.close();
    stage.hot_key(Key::Open);
    assert_eq!(stage.app.shown(), [Shown::Box]);
    stage.press("Read, What is sent");
    assert_eq!(stage.app.shown(), [Shown::Window(Window::FirstSteps)]);
}

pub fn the_app_hears_that_there_is_no_icon(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    stage.wishes();
    let view = View {
        seeks_icon: true,
        ..samples::ready()
    };
    stage.app.hear(view);
    assert!(matches!(stage.wishes()[..], [Wish::Icon(None)]));
}

pub fn the_next_keys_are_the_new_shortcut(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    let ours = stage.mac.ours.borrow().clone();
    assert_eq!(ours, [(Key::Open, Shortcut::open())]);
    let begin = |stage: &Stage| {
        stage.hot_key(Key::Open);
        stage.choose("Mute and unmute", "Other keys…");
    };
    begin(&stage);
    assert_eq!(*stage.mac.ours.borrow(), [], "they can press the old ones too");
    stage.app.clicked();
    assert_eq!(*stage.mac.ours.borrow(), ours, "they closed the box");

    let hold = |stage: &Stage, all: &[NSEventModifierFlags]| {
        for held in all {
            // Caps Lock is on all the while, and nobody presses it.
            let held = *held | NSEventModifierFlags::CapsLock;
            assert!(!stage.app.key_down(&event(NSEventType::FlagsChanged, 55, held)));
        }
    };
    let (nothing, one) = (NSEventModifierFlags(0), NSEventModifierFlags::Command);
    let modifiers = one | NSEventModifierFlags::Option;
    begin(&stage);
    hold(&stage, &[one, nothing]);
    stage.saying("Press another key with them, such as Space or a letter.");
    assert!(stage.app.key_down(&key(40, modifiers)), "nobody else gets them");
    assert_eq!(*stage.mac.ours.borrow(), ours, "until the app has answered");
    let Some(Wish::Change(change)) = stage.wishes().pop() else {
        panic!("no other shortcut");
    };
    stage.app.hear(with(samples::ready(), change));
    let talk: Shortcut = "option+cmd+k".parse().expect("a shortcut");
    assert_eq!(stage.mac.ours.borrow()[0], (Key::Talk, talk));

    stage.choose("Mute and unmute", "Other keys…");
    hold(&stage, &[one, modifiers, one, nothing]);
    let Some(Wish::Change(change)) = stage.wishes().pop() else {
        panic!("modifiers alone are no shortcut");
    };
    stage.app.hear(with(samples::ready(), change));
    assert_eq!(*stage.mac.ours.borrow(), ours, "macOS does not hear those for us");
}

/// macOS says nothing of a key that goes up when it is not ours any more.
pub fn it_does_not_go_on_listening_when_the_keys_they_hold_change(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    let talks = |wishes: Vec<Wish>| -> Vec<bool> {
        let talks = wishes.into_iter().filter_map(|wish| match wish {
            Wish::Talk(on) => Some(on),
            _ => None,
        });
        talks.collect()
    };
    stage.hot_key(Key::Talk);
    let another = |settings: &mut Settings| settings.stop = "option+cmd+k".parse().ok();
    stage.app.hear(with(samples::ready(), another));
    assert_eq!(talks(stage.wishes()), [true, false]);
    stage.app.hear(samples::ready());
    assert!(talks(stage.wishes()).is_empty(), "once is enough");
}

pub fn the_app_hears_that_macos_dictates_with_the_same_keys(mtm: MainThreadMarker) {
    let mac = Mac {
        dictates: true,
        ..Mac::default()
    };
    let mut stage = Stage::on(mac, samples::ready(), mtm);
    assert!(matches!(&stage.wishes()[..], [Wish::TalkKeys(Err(_))]));
}

pub fn the_app_hears_that_somebody_else_has_our_keys(mtm: MainThreadMarker) {
    let theirs = || "option+cmd+k".parse::<Shortcut>().expect("a shortcut");
    let talk = |settings: &mut Settings| settings.talk = Some(theirs());
    let mac = Mac {
        taken: vec![theirs()],
        ..Mac::default()
    };
    let mut stage = Stage::on(mac, with(samples::ready(), talk), mtm);
    assert!(matches!(&stage.wishes()[..], [Wish::TalkKeys(Err(_))]));
    stage.app.hear(with(samples::working(), talk));
    assert!(stage.wishes().is_empty(), "it knows");
}

pub fn what_is_sent_is_there_to_read_again(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    stage.press("Open the settings");
    stage.press("Read what is sent");
    assert_eq!(
        stage.app.shown(),
        [Shown::Window(Window::Settings), Shown::Window(Window::FirstSteps)]
    );
    assert!(!stage.has("Allow"), "they did that");
    stage.app.hear(samples::working());
    stage.close();
    assert_eq!(
        stage.app.shown(),
        [Shown::Window(Window::Settings)],
        "it stays for as long as they read"
    );
}

/// The table of the history, once it has opened at this one.
fn history(stage: &Stage, at: &str) -> Retained<NSTableView> {
    stage.hot_key(Key::Open);
    stage.press(at);
    look::first(&stage.window().contentView().expect("a window has one"))
}

pub fn the_history_opens_at_what_they_click(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::ready(), mtm);
    let table = history(&stage, "Put the March invoices in one folder, 14:39");
    assert_eq!(
        stage.app.shown(),
        [Shown::Window(Window::History)],
        "the box makes room"
    );
    assert_eq!(stage.window().title().to_string(), "History");
    // Under the day, and the last one.
    assert_eq!(table.selectedRow(), 2);
    history(&stage, LAST);
    assert_eq!(table.selectedRow(), 1);
}

pub fn the_history_opens_where_the_chosen_one_is(mtm: MainThreadMarker) {
    let stage = Stage::new(samples::busy(200), mtm);
    let last = "Book the dentist for Monday at 9:30, 15:03";
    let table = history(&stage, last);
    let is_seen = |row: isize| table.rowsInRect(table.visibleRect()).contains(row as usize);
    assert!(is_seen(1) && !is_seen(150));
    table.scrollRowToVisible(150);
    assert!(is_seen(150) && !is_seen(1), "they look there");
    history(&stage, last);
    assert!(is_seen(1));
}

pub fn nobody_wishes_for_anything_after_they_quit(mtm: MainThreadMarker) {
    let mut stage = Stage::new(samples::ready(), mtm);
    stage.hot_key(Key::Open);
    stage.press("Quit");
    assert!(stage.mac.has_quit.get());
    stage.wishes();
    stage.app.end();
    assert!(matches!(stage.wishes.try_recv(), Err(TryRecvError::Disconnected)));
    stage.hot_key(Key::Stop);
}
