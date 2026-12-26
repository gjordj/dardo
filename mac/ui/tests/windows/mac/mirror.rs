//! The same windows, for who reads from the right.

use std::rc::Rc;

use dardo_app::View;
use dardo_language::{ENGLISH, Written};
use dardo_ui::testing::page::*;
use dardo_ui::testing::{Content, Own, Shown, Window, Windows, samples, turn};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControl, NSEventModifierFlags, NSScroller, NSTextField, NSView, NSWindow,
    NSWindowButton,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::look;
use super::pages::{LEFT, RIGHT, key, middle, place};
use super::sheet;
use super::stage::{Mac, rect};

const ALL: [Shown; 10] = [
    Shown::Box,
    Shown::Window(Window::Say),
    Shown::Window(Window::News),
    Shown::Window(Window::MyWords),
    Shown::Window(Window::Shortcuts),
    Shown::Window(Window::History),
    Shown::Window(Window::General),
    Shown::Window(Window::BeforeItActs),
    Shown::Window(Window::Privacy),
    Shown::Window(Window::FirstSteps),
];

fn windows(mtm: MainThreadMarker) -> Windows {
    Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm)
}

fn window(windows: &Windows, shown: Shown) -> &NSWindow {
    match shown {
        Shown::Box => windows.menu_box.window(),
        Shown::Window(window) => &windows.frame(window).window,
    }
}

/// Always in the same words.
fn show(windows: &Windows, shown: Shown, is_from_right: bool) {
    let content = shown.content(&samples::ready(), &samples::own());
    windows.show(
        Content {
            is_from_right,
            ..content
        },
        true,
    );
    let all = window(windows, shown).contentView().expect("a window has one");
    all.layoutSubtreeIfNeeded();
}

/// Words, pictures, and what one uses.
fn is_a_part(view: &NSView) -> bool {
    let role = view.accessibilityRole().map(|role| role.to_string());
    let is_one = match role.as_deref() {
        // Where there are no words, there is only their place.
        Some("AXStaticText") => view.isAccessibilityElement(),
        Some("AXImage") => true,
        _ => view.downcast_ref::<NSControl>().is_some() && view.downcast_ref::<NSScroller>().is_none(),
    };
    is_one && !view.isHiddenOrHasHiddenAncestor()
}

fn parts(all: &NSView) -> Vec<Retained<NSView>> {
    let mut parts = vec![];
    look::each(all, &mut |view| {
        if is_a_part(view) {
            parts.push(view.into());
        }
    });
    parts
}

pub fn all_of_a_window_stands_as_in_a_mirror(mtm: MainThreadMarker) {
    let windows = windows(mtm);
    windows.menu_box.open(None, Mac::default().display);
    let mut wrong = vec![];
    for shown in ALL {
        let places = |is_from_right: bool| {
            show(&windows, shown, is_from_right);
            let window = window(&windows, shown);
            let parts = parts(&window.contentView().expect("a window has one"));
            let places: Vec<_> = parts.iter().map(|part| place(part)).collect();
            (parts, places)
        };
        let wide = window(&windows, shown).frame().size.width;
        let (parts, usual) = places(false);
        assert!(parts.len() > 3, "{shown:?}");
        // AppKit makes the rows of a long list anew.
        let (_, turned) = places(true);
        assert_eq!(turned.len(), usual.len(), "{shown:?}");
        for (part, ([left, top, width, height], now)) in parts.iter().zip(usual.iter().zip(&turned)) {
            let there = [wide - left - width, *top, *width, *height];
            if there.iter().zip(now).any(|(there, now)| (there - now).abs() > 0.5) {
                wrong.push(format!("{shown:?}: {part:?} at {now:?} and not {there:?}"));
            }
        }
        if places(false).1 != usual {
            wrong.push(format!("{shown:?} is not as it was"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

pub fn the_language_says_from_where_one_reads_and_the_window_stays(mtm: MainThreadMarker) {
    let windows = windows(mtm);
    let shown = Shown::Window(Window::General);
    let window = window(&windows, shown);
    // The list, and the button that closes the window over it.
    let list = |code: &str| {
        let shown_in = Written::of(code);
        let view = View {
            shown_in,
            ..samples::ready()
        };
        windows.show(shown.content(&view, &samples::own()), true);
        let all = window.contentView().expect("a window has one");
        all.layoutSubtreeIfNeeded();
        let name = shown_in.expect("there are texts in it").texts().window.say;
        let closes = window.standardWindowButton(NSWindowButton::CloseButton);
        [
            place(&look::named::<NSButton>(&all, name))[0],
            middle(place(&closes.expect("one can close it")))[0],
        ]
    };
    let usual = [16.0, 30.5];
    for (code, there) in [
        ("en", usual),
        ("ar", [506.0, 675.5]),
        ("es", usual),
        ("he", [506.0, 675.5]),
        ("en", usual),
    ] {
        assert_eq!(list(code), there, "{code}");
    }
}

pub fn the_box_opens_with_its_dart_under_the_one_in_the_menu_bar(mtm: MainThreadMarker) {
    let windows = windows(mtm);
    let icon = rect(1000.0, 1056.0, 30.0, 24.0);
    for (is_from_right, left) in [(false, 1015.0 - 45.0), (true, 1015.0 - 335.0)] {
        show(&windows, Shown::Box, is_from_right);
        let window = windows.menu_box.open(Some(icon), Mac::default().display);
        assert_eq!(window.frame().min().x, left, "{is_from_right}");
        windows.menu_box.close();
    }
}

fn from_right(page: Page, mtm: MainThreadMarker) -> sheet::Shown {
    let shown = sheet::Shown::new(page, mtm);
    turn(shown.sheet.view(), true);
    shown.sheet.view().layoutSubtreeIfNeeded();
    shown
}

/// Rows that do not end as they begin.
fn page() -> Page {
    Page::from([
        line("Open at login").with(switch(true, |_, _| {})),
        line("Voice").with(choice(
            vec![(1, "Slow".to_owned()), (2, "Fast".to_owned())],
            &1,
            |_, _| {},
        )),
        line("Settings")
            .noted("4k in")
            .marked(Mark::Done, ENGLISH)
            .opens(|_| {}),
        label("Tokens today").noted("4k in"),
        line("Typed").noted("0.3 s").marked(Mark::Failed, ENGLISH),
        line("Hear me").signed(Sign::Microphone),
        Row::from(phrase("“Undo”", "Takes it back").signed(Sign::Spark, "New")),
        bare(button("Delete all", |_| {})),
    ])
}

pub fn what_is_drawn_is_there_too(mtm: MainThreadMarker) {
    let [usual, turned] = [sheet::Shown::new(page(), mtm), from_right(page(), mtm)].map(|shown| {
        let parts = parts(shown.sheet.view());
        let inked = parts.iter().map(|part| (format!("{part:?}"), look::across(part)));
        inked.collect::<Vec<_>>()
    });
    assert_eq!(usual.len(), turned.len());
    let wide = sheet::FLOOR.width;
    for ((part, [from, to]), (_, [left, right])) in usual.iter().zip(&turned) {
        // Letters are not turned, and have not as much air at both of their sides.
        let is_near = |there: f64, now: f64| (there - now).abs() <= 2.0;
        assert!(
            is_near(wide - to, *left) && is_near(wide - from, *right),
            "{part}: from {from} to {to}, and then from {left} to {right}"
        );
    }
}

pub fn a_hint_and_what_one_writes_begin_at_the_right(mtm: MainThreadMarker) {
    let ask = |text: &str| Page::from([bare(field(text, "Ask", |_, _| {}, |_| {}).named("Ask"))]);
    for text in ["", "open"] {
        let shown = from_right(ask(text), mtm);
        let field = shown.named::<NSTextField>("Ask");
        let NSSize { width, height } = field.bounds().size;
        let ink = |from: f64, to: f64| {
            let part = NSRect::new(NSPoint::new(from, 0.0), NSSize::new(to - from, height));
            look::ink(&field, part)
        };
        for is_again in [false, true] {
            if is_again {
                shown.sheet.show(ask(text), true);
            }
            assert!(ink(width - 40.0, width) > 0.5, "{text:?} {is_again}");
            assert_eq!(ink(0.0, width - 100.0), 0.0, "{text:?} {is_again}");
        }
    }
}

pub fn the_arrow_to_the_left_goes_on(mtm: MainThreadMarker) {
    let all = vec![
        (1, Sign::Timer, "Later"),
        (2, Sign::Ask, "Ask me"),
        (3, Sign::Bolt, "At once"),
    ];
    let choose = |way, own: &mut Own| own.search += &format!("{way} ");
    let shown = from_right(Page::from([bare(ways(all, &1, choose).named("When"))]), mtm);
    let [first, second] = ["Later", "Ask me"].map(|name| shown.named::<NSButton>(name));
    let window = &shown.window.window;
    window.makeFirstResponder(Some(&first));
    for (writes, now) in [(RIGHT, &first), (LEFT, &second), (RIGHT, &first)] {
        let writer = window.firstResponder().expect("one of them has the keyboard");
        writer.keyDown(&key(writes, NSEventModifierFlags(0)));
        let writer = window
            .firstResponder()
            .and_then(|writer| writer.downcast::<NSButton>().ok());
        assert_eq!(writer.as_ref(), Some(now));
    }
    assert_eq!(shown.own.borrow().search, "2 1 ");
}
