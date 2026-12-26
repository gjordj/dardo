//! Each window with all that can be in it.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use dardo_app::{Missing, Update, View};
use dardo_language::Written;
use dardo_protocol::Label;
use dardo_protocol::brain::Tokens;
use dardo_ui::testing::{Shown, Window, Windows, samples};
use objc2::MainThreadMarker;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControl, NSPopUpButton, NSScreen, NSStackView, NSTextView, NSView, NSWindow,
};
use objc2_foundation::{NSPoint, NSString};

use super::look;
use super::stage::Mac;

type Case = (Window, View);

/// Of the window with the list, and the one with the first steps.
const ALL: [Window; 9] = [
    Window::Say,
    Window::News,
    Window::MyWords,
    Window::Shortcuts,
    Window::History,
    Window::General,
    Window::BeforeItActs,
    Window::Privacy,
    Window::FirstSteps,
];

/// Those that have only our words. The user's are cut when they are long.
fn ours() -> Vec<Case> {
    let steps = [
        samples::installed(),
        samples::allowing(),
        samples::refused(),
        samples::stale(),
        samples::ready(),
    ];
    let steps = steps.map(|view| (Window::FirstSteps, view));
    let learn = [Window::Say, Window::News].map(|window| (window, samples::ready()));
    let words = samples::with_words(&["STAGE", "Supabase"]);
    let words = (Window::MyWords, words);
    let shortcuts = samples::with_shortcuts(&[("agenda", "abre Calendar"), ("mail", "open Gmail")]);
    let shortcuts = (Window::Shortcuts, shortcuts);
    let news = [
        Update::UpToDate,
        Update::Coming(samples::release()),
        Update::Out(samples::release()),
        Update::NoAnswer,
    ];
    let news = news.map(|update| (Window::General, samples::with_news(update)));
    let programs = samples::with(samples::ready(), |settings| settings.programs_ask = true);
    let pays = samples::with(samples::ready(), |settings| settings.pays = true);
    let settings = [
        (Window::General, programs),
        (Window::BeforeItActs, pays),
        (Window::Privacy, samples::ready()),
        (Window::Privacy, samples::recorded()),
    ];
    let lists = learn.into_iter().chain([words, shortcuts]);
    lists.chain(news).chain(settings).chain(steps).collect()
}

/// In every language that there is.
fn in_all_languages(cases: Vec<Case>) -> Vec<Case> {
    let written = Written::all().flat_map(|language| {
        let shown_in = Some(language);
        cases.iter().map(move |(window, view)| {
            let view = view.clone();
            (*window, View { shown_in, ..view })
        })
    });
    written.collect()
}

/// Lays it out, and tells of all that one can see in it.
fn each_seen(window: &NSWindow, tell: &mut dyn FnMut(&NSView)) {
    let page = window.contentView().expect("a window has one");
    page.layoutSubtreeIfNeeded();
    look::each(&page, &mut |view| {
        if !view.isHiddenOrHasHiddenAncestor() {
            tell(view);
        }
    });
}

/// Lays out one after the other, and collects what is wrong with each.
fn wrong(cases: Vec<Case>, is_wrong: fn(&NSWindow, &NSView) -> bool, mtm: MainThreadMarker) -> Vec<String> {
    let windows = Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm);
    let own = samples::own();
    let mut all = vec![];
    for (shown, view) in cases {
        let window = &windows.frame(shown).window;
        windows.show(Shown::Window(shown).content(&view, &own), true);
        each_seen(window, &mut |view| {
            if is_wrong(window, view) {
                all.push(format!("{shown:?}: {view:?} {:?}", view.accessibilityLabel()));
            }
        });
    }
    all
}

fn is_cut(_: &NSWindow, view: &NSView) -> bool {
    // Words that are cut can be read whole under the pointer. A row says more
    // of itself there.
    if view.toolTip().is_some() && view.downcast_ref::<NSStackView>().is_none() {
        return true;
    }
    let button = view.downcast_ref::<NSButton>();
    let is_text = view
        .accessibilityRole()
        .is_some_and(|role| role.to_string() == "AXStaticText");
    let [needs, has] = [view.intrinsicContentSize(), view.frame().size];
    // The next line has to be in sight too.
    if (is_text || button.is_some()) && needs.height > has.height + 0.5 {
        return true;
    }
    // One in a list of many has its own words, of the user or of a Mac.
    let is_ours = button.is_some_and(|button| button.downcast_ref::<NSPopUpButton>().is_none());
    is_ours && needs.width > has.width + 0.5
}

pub fn nothing_is_cut_off(mtm: MainThreadMarker) {
    let cut = wrong(in_all_languages(ours()), is_cut, mtm);
    assert!(cut.is_empty(), "{cut:#?}");
}

/// What they asked for is theirs, and cut when it is long.
pub fn nothing_of_ours_is_cut_off_in_the_box(mtm: MainThreadMarker) {
    // As much as a day can take.
    let used = Tokens {
        input: 888_000_000,
        output: 888_000,
        microdollars: 8_888_000_000,
        ..Tokens::default()
    };
    let asks = View {
        doing: Some(Label::Asking),
        tokens: Some((used, samples::NOW)),
        ..samples::ready()
    };
    let with_keys = |keys: &str| View {
        settings: samples::with_keys(keys).settings,
        ..asks.clone()
    };
    let own = samples::own();
    let mut records = samples::own();
    records.is_recording = true;
    let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
    let cases = [
        (asks.clone(), &own),
        (asks.clone(), &records),
        (samples::on_a_call(), &own),
        (samples::loading(), &own),
        (samples::without_internet(), &own),
        (samples::recorded(), &own),
        (samples::broken(), &own),
        (samples::without_claude(program, false), &own),
        (samples::without_claude(sign_in, false), &own),
        (samples::installed(), &own),
        (samples::allowing(), &own),
        (samples::refused(), &own),
        (samples::stale(), &own),
        (with_keys("cmd+k"), &own),
        (with_keys("option+space"), &own),
        (with_keys("control+option+shift+cmd+space"), &own),
    ];
    let windows = Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm);
    let window = windows.menu_box.open(None, Mac::default().display);
    for (view, own) in cases {
        let view = View {
            orders: Arc::default(),
            ..view
        };
        windows.show(Shown::Box.content(&view, own), true);
        each_seen(window, &mut |part| {
            let why = || (view.status(), &view.settings.talk, part.accessibilityLabel());
            assert!(!is_cut(window, part), "{part:?} {:?}", why());
        });
    }
}

/// What VoiceOver does not say of it, if it stops there.
fn unsaid(view: &NSView) -> Option<&'static str> {
    // What one writes in lies over the field, and only the field is found.
    if view.downcast_ref::<NSTextView>().is_some() {
        return None;
    }
    // Of AppKit's own controls it finds the cell, and macOS says that it has the
    // name of the view.
    let cell = view.downcast_ref::<NSControl>().and_then(|control| control.cell());
    let cell = cell.as_deref().map(ProtocolObject::<dyn NSAccessibility>::from_ref);
    let parts = [Some(ProtocolObject::from_ref(view)), cell];
    let part = parts.into_iter().flatten().find(|part| part.isAccessibilityElement())?;
    let role = part.accessibilityRole().map(|role| role.to_string());
    let has_name = view.accessibilityLabel().is_some_and(|name| !name.is_empty());
    let value = part.accessibilityValue();
    let words = value.as_ref().and_then(|value| value.downcast_ref::<NSString>());
    match role.as_deref() {
        None | Some("" | "AXUnknown") => Some("what it is"),
        Some("AXStaticText") => words.is_none_or(|words| words.is_empty()).then_some("any words"),
        // It only holds the others. And macOS itself says what a bar to scroll with
        // is: there is one where somebody uses a mouse.
        Some("AXScrollArea" | "AXScrollBar") => None,
        _ if !has_name => Some("its name"),
        Some("AXCheckBox" | "AXPopUpButton" | "AXTextField" | "AXIncrementor" | "AXRadioButton") if value.is_none() => {
            Some("its value")
        }
        _ => None,
    }
}

/// On every page, however things are and whatever it asks.
pub fn voice_over_has_something_to_say_wherever_it_stops(mtm: MainThreadMarker) {
    let mut asks = samples::own();
    asks.forgets = true;
    asks.is_recording = true;
    asks.shortcut.text = "When I say “mail”, open Safari".into();
    asks.shortcut.is_entered = true;
    let views = [
        samples::ready(),
        samples::recorded(),
        samples::with_words(&["STAGE"]),
        samples::with_shortcuts(&[("mail", "open Gmail")]),
        samples::muted(),
        samples::on_a_call(),
        samples::loading(),
        samples::working(),
        samples::broken(),
        samples::blind(),
        samples::without_internet(),
        samples::new(),
        samples::without_claude(Some(Missing::Program), true),
        samples::without_claude(Some(Missing::SignIn), false),
        samples::installed(),
        samples::allowing(),
        samples::refused(),
        samples::stale(),
    ];
    let windows = Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm);
    let menu = (Shown::Box, windows.menu_box.open(None, Mac::default().display));
    let others = ALL.map(|window| (Shown::Window(window), &*windows.frame(window).window));
    let pages: Vec<_> = [menu].into_iter().chain(others).collect();
    let mut all = BTreeSet::new();
    for own in [samples::own(), asks] {
        for (view, &(shown, window)) in views.iter().flat_map(|view| pages.iter().map(move |page| (view, page))) {
            windows.show(shown.content(view, &own), true);
            each_seen(window, &mut |part| {
                let what = unsaid(part).map(|what| format!("{shown:?} while {:?}: {part:?} not {what}", view.status()));
                all.extend(what);
            });
        }
    }
    assert!(all.is_empty(), "{all:#?}");
}

/// The agent takes the words of a dialog for what each of its buttons does.
pub fn none_of_them_calls_itself_a_question(mtm: MainThreadMarker) {
    let windows = Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm);
    let all = ALL.map(|window| &*windows.frame(window).window);
    let menu = windows.menu_box.open(None, Mac::default().display);
    for window in all.into_iter().chain([menu]) {
        let kind = window.accessibilitySubrole().map(|kind| kind.to_string());
        assert_eq!(kind.as_deref(), Some("AXStandardWindow"), "{}", window.title());
    }
}

pub fn a_window_is_as_high_as_its_page(mtm: MainThreadMarker) {
    let windows = Windows::new(Rc::new(|_| {}), Rc::new(|| {}), mtm);
    let window = &windows.frame(Window::FirstSteps).window;
    let show = |view: &View| {
        let content = Shown::Window(Window::FirstSteps).content(view, &samples::own());
        windows.show(content, true);
        window.frame()
    };
    // One of them has a button more.
    let (less, more) = (samples::ready(), samples::installed());
    let usual = show(&less);
    let taller = show(&more);
    assert!(taller.size.height > usual.size.height);
    assert_eq!(taller.max().y, usual.max().y, "its upper edge stays there");

    show(&less);
    let screen = NSScreen::screens(mtm)
        .firstObject()
        .expect("a Mac with a screen")
        .visibleFrame();
    window.setFrameOrigin(NSPoint::new(100.0, screen.min().y + 5.0));
    assert_eq!(
        show(&more).min().y,
        screen.min().y,
        "it goes up when there is none below"
    );
}
