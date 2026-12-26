//! One page on the screen.

use std::cell::RefCell;
use std::rc::Rc;
use std::{env, fs, iter, process};

use dardo_app::TalkKey;
use dardo_language::ENGLISH;
use dardo_ui::testing::page::*;
use dardo_ui::testing::{Act, Floor, OffScreen, Own, Sheet};
use objc2::rc::Retained;
use objc2::{DowncastTarget, MainThreadMarker};
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControl, NSControlStateValueOff, NSControlStateValueOn, NSEvent, NSEventModifierFlags,
    NSEventType, NSPopUpButton, NSResponder, NSTextField, NSTextInputClient, NSTextView, NSView,
};
use objc2_foundation::{NSPoint, NSRange, NSRect, NSSize, NSString, ns_string};

use super::look;

pub const FLOOR: Floor = Floor {
    width: 360.0,
    top: 10.0,
    bottom: 10.0,
    edge: 10.0,
    pad: 10.0,
    between: 14.0,
};

/// A sheet in a window, and what its controls changed.
pub struct Shown {
    pub sheet: Sheet,
    pub window: OffScreen,
    pub own: Rc<RefCell<Own>>,
}

impl Shown {
    pub fn new(page: Page, mtm: MainThreadMarker) -> Shown {
        let own = Rc::new(RefCell::new(Own::default()));
        let act = {
            let own = own.clone();
            Rc::new(move |what: Box<dyn FnOnce(&mut Own)>| what(&mut own.borrow_mut()))
        };
        let act: Act = act;
        let sheet = Sheet::new(FLOOR, &act, mtm);
        sheet.show(page, true);
        let window = OffScreen::new(sheet.view(), NSSize::new(FLOOR.width, sheet.height()), mtm);
        sheet.view().layoutSubtreeIfNeeded();
        Shown { sheet, window, own }
    }

    pub fn named<T: DowncastTarget>(&self, name: &str) -> Retained<T> {
        look::named(self.sheet.view(), name)
    }
}

fn ask(text: &str) -> Row {
    bare(field(text, "Ask", |text, own| own.search = text, |own| own.search.push('!')).named("Ask"))
}

pub fn a_field_keeps_its_text_its_selection_and_the_keyboard(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([line("Ready"), ask("")]), mtm);
    let field = shown.named::<NSTextField>("Ask");
    assert!(shown.window.window.makeFirstResponder(Some(&field)));
    let editor = field.currentEditor().expect("it has the keyboard");
    editor.setString(ns_string!("open the mail"));
    editor.setSelectedRange(NSRange::new(5, 3));

    // Something comes above it, and something goes.
    let page = Page::from([
        line("Working"),
        sentence("It cannot see the screen."),
        line("Live").with(switch(false, |_, _| {})),
        ask("open the mail"),
    ]);
    shown.sheet.show(page, true);
    shown
        .sheet
        .show(Page::from([line("Ready"), ask("open the mail")]), true);

    let now = shown.named::<NSTextField>("Ask");
    assert_eq!(now, field, "it is the same field");
    let editor = now.currentEditor().expect("it still has the keyboard");
    assert_eq!(editor.string().to_string(), "open the mail");
    assert_eq!(editor.selectedRange(), NSRange::new(5, 3));
}

pub fn a_hint_is_as_high_as_what_is_written_in_its_place(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([ask("")]), mtm);
    let field = shown.named::<NSTextField>("Ask");
    let height = || field.intrinsicContentSize().height;
    let hint = height();
    shown.sheet.show(Page::from([ask("Jump")]), true);
    // A line of its own letters: the middle of both is that of the field.
    assert!((hint - height()).abs() <= 1.0, "{hint} {}", height());
}

pub fn a_cleared_field_is_empty(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([ask("open the mail")]), mtm);
    let field = shown.named::<NSTextField>("Ask");
    shown.window.window.makeFirstResponder(Some(&field));
    shown.sheet.show(Page::from([ask("")]), false);
    assert_eq!(field.stringValue().to_string(), "");
    assert!(field.currentEditor().is_some(), "and one can go on writing");
}

/// A click on a row puts its words there.
pub fn what_comes_into_a_field_is_there_to_go_on_with(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([ask("")]), mtm);
    shown.sheet.show(Page::from([ask("open the mail")]), false);
    let field = shown.named::<NSTextField>("Ask");
    let editor = field.currentEditor().expect("it has the keyboard");
    assert_eq!(editor.string().to_string(), "open the mail");
    assert_eq!(editor.selectedRange(), NSRange::new(13, 0), "where it ends");
}

/// In a menu, where nobody writes, the row under the pointer has it.
pub fn who_writes_keeps_the_keyboard_while_the_pointer_is_over_a_row(mtm: MainThreadMarker) {
    let agenda = line("Agenda").opens(|_| {}).with(button("Remove", |_| {}));
    let shown = Shown::new(Page::from([ask(""), agenda]), mtm);
    let (field, row) = (shown.named::<NSTextField>("Ask"), shown.named::<NSButton>("Agenda"));
    // Behind its words there is nothing until it is lit.
    let NSSize { width, height } = row.bounds().size;
    let behind = NSRect::new(NSPoint::new(width - 30.0, height / 2.0), NSSize::new(2.0, 2.0));
    let is_lit = || look::ink(&row, behind) > 0.0;
    let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::MouseMoved, NSPoint::ZERO, NSEventModifierFlags(0), 0.0, 0, None, 0, 0, 0.0,
    );
    let event = event.expect("an event");
    for writes in [false, true] {
        let writer: Option<&NSResponder> = writes.then_some(&field);
        shown.window.window.makeFirstResponder(writer);
        row.mouseEntered(&event);
        assert_eq!(field.currentEditor().is_some(), writes);
        assert!(is_lit(), "{writes}");
        row.mouseExited(&event);
        assert_eq!(field.currentEditor().is_some(), writes);
        assert!(!is_lit(), "{writes}");
    }
}

pub fn a_field_on_the_window_itself_is_as_wide_as_the_plates(mtm: MainThreadMarker) {
    for (row, less) in [(ask("").loose(), 0.0), (ask(""), 2.0 * FLOOR.pad)] {
        let shown = Shown::new(Page::from([row, line("Agenda")]), mtm);
        // SAFETY: nobody takes it away meanwhile.
        let around = unsafe { shown.named::<NSTextField>("Ask").superview() }.expect("what it is in");
        let width = around.alignmentRectForFrame(around.frame()).size.width;
        assert_eq!(width, FLOOR.width - 2.0 * FLOOR.edge - less);
    }
}

pub fn what_the_user_does_reaches_the_page(mtm: MainThreadMarker) {
    let speeds = vec![(1, "Slow".to_owned()), (2, "Fast".to_owned())];
    let page = Page::from([
        ask(""),
        line("Voice").with(choice(speeds, &1, |speed, own| own.search += &speed.to_string())),
        line("Live").with(switch(false, |on, own| own.search += &on.to_string())),
        line("Send").with(button("Now", |own| own.search += "now")),
        line("An old task").opens(|own| own.search += "old"),
    ]);
    let shown = Shown::new(page, mtm);
    let did = || std::mem::take(&mut shown.own.borrow_mut().search);
    // SAFETY: nobody else is told.
    let click = |view: &NSControl| unsafe { view.performClick(None) };

    click(&shown.named::<NSButton>("Now"));
    assert_eq!(did(), "now");
    click(&shown.named::<NSButton>("An old task"));
    assert_eq!(did(), "old");
    click(&shown.named::<NSButton>("Live"));
    assert_eq!(did(), "true");
    let menu = shown.named::<NSPopUpButton>("Voice");
    menu.selectItemAtIndex(1);
    // SAFETY: as a click does it.
    unsafe { menu.sendAction_to(menu.action(), menu.target().as_deref()) };
    assert_eq!(did(), "2");

    let field = shown.named::<NSTextField>("Ask");
    shown.window.window.makeFirstResponder(Some(&field));
    let editor = field.currentEditor().expect("it has the keyboard");
    let editor: Retained<NSTextView> = editor.downcast().expect("the editor of the window");
    // SAFETY: a string, where the selection is.
    unsafe { editor.insertText_replacementRange(ns_string!("hello"), editor.selectedRange()) };
    assert_eq!(shown.own.borrow().search, "hello");
    // SAFETY: what Return does.
    unsafe { editor.doCommandBySelector(objc2::sel!(insertNewline:)) };
    assert_eq!(did(), "hello!");
}

/// As the agent writes, and an app that one dictates with.
pub fn what_is_written_through_accessibility_reaches_the_page(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([ask("")]), mtm);
    let field = shown.named::<NSTextField>("Ask");
    shown.window.window.makeFirstResponder(Some(&field));
    let editor = field.currentEditor().expect("it has the keyboard");
    editor.setAccessibilitySelectedText(Some(ns_string!("hello")));
    assert_eq!(shown.own.borrow().search, "hello");
}

pub fn a_control_shows_what_the_user_did_until_there_is_news(mtm: MainThreadMarker) {
    let page = || Page::from([line("Live").with(switch(false, |_, _| {})), ask("")]);
    let shown = Shown::new(page(), mtm);
    let switch = shown.named::<NSButton>("Live");
    switch.setState(NSControlStateValueOn);
    shown.sheet.show(page(), false);
    assert_eq!(switch.state(), NSControlStateValueOn, "the app has not answered yet");
    shown.sheet.show(page(), true);
    assert_eq!(switch.state(), NSControlStateValueOff, "it stays off, says the app");
}

pub fn two_options_may_have_the_same_name(mtm: MainThreadMarker) {
    let microphones = vec![
        (1, "USB Audio".to_owned()),
        (2, "USB Audio".to_owned()),
        (3, "Mac".to_owned()),
    ];
    let page = Page::from([line("Microphone").with(choice(microphones, &2, |_, _| {}))]);
    let shown = Shown::new(page, mtm);
    let menu = shown.named::<NSPopUpButton>("Microphone");
    assert_eq!((menu.numberOfItems(), menu.indexOfSelectedItem()), (3, 1));
}

/// With what mutes it: a key twice, or others.
fn mutes() -> Row {
    let texts = &ENGLISH.keys;
    let twice = Item {
        words: "Control twice".into(),
        keys: Some(ToPress {
            keys: TalkKey::ControlTwice.keys(ENGLISH),
            how: texts.press,
            short: TalkKey::ControlTwice.shown(texts),
            has_light: true,
        }),
    };
    line("Mute").with(choice(vec![(1, twice), (2, "Others".to_owned().into())], &1, |_, _| {}))
}

pub fn keys_to_press_are_seen_as_a_picture_and_heard_as_words(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([mutes()]), mtm);
    let menu = shown.named::<NSPopUpButton>("Mute");
    let items = menu.itemArray();
    let items = items
        .iter()
        .map(|item| (item.title().to_string(), item.attributedTitle().is_some()));
    let expected = [("Control twice".to_owned(), true), ("Others".to_owned(), false)];
    assert_eq!(items.collect::<Vec<_>>(), expected);
    // VoiceOver stops at its cell.
    let value = menu.cell().and_then(|cell| cell.accessibilityValue());
    let value = value.and_then(|value| value.downcast::<NSString>().ok());
    assert_eq!(value.map(|value| value.to_string()).as_deref(), Some("Control twice"));
}

pub fn a_row_with_keys_is_as_high_as_the_others_and_touches_none(mtm: MainThreadMarker) {
    let voice = |name: &str| line(name).with(choice(vec![(1, "Slow".to_owned())], &1, |_, _| {}));
    let usual = Shown::new(Page::from([voice("Above"), voice("Mute"), voice("Below")]), mtm);
    let shown = Shown::new(Page::from([voice("Above"), mutes(), voice("Below")]), mtm);
    assert_eq!(shown.sheet.height(), usual.sheet.height());
    let [above, keys, below] = ["Above", "Mute", "Below"].map(|name| {
        let menu = shown.named::<NSPopUpButton>(name);
        menu.convertRect_toView(menu.bounds(), None)
    });
    let row = (above.mid().y - below.mid().y) / 2.0;
    assert_eq!(above.mid().y - keys.mid().y, row);
    // Its light goes over what a control has, and not as far as the lines.
    let high = keys.size.height;
    assert!(above.size.height < high && high < row, "{high} in {row}");
}

pub fn keys_among_the_words_of_a_row_are_seen_and_heard_where_they_belong(mtm: MainThreadMarker) {
    let row = |keys: &str, then: &str| {
        let keys = TalkKey::Keys(keys.parse().expect("a shortcut"));
        let keys = keys.keys(ENGLISH);
        let row = line("Pressed").keyed(keys, then, ENGLISH);
        row.noted("0.3 s").marked(Mark::Done, ENGLISH)
    };
    let typed = line("Typed").noted("0.3 s").marked(Mark::Done, ENGLISH);
    let usual = Shown::new(Page::from([typed]), mtm);
    let shown = Shown::new(Page::from([row("shift+cmd+t", "in Notes")]), mtm);
    assert_eq!(shown.sheet.height(), usual.sheet.height());
    let sides = |view: &NSView| {
        let place = view.convertRect_toView(view.bounds(), None);
        [place.min().x, place.max().x]
    };
    let heard = |words: &str| sides(&look::saying(shown.sheet.view(), words));
    let keys = shown.named::<NSView>("shift, command and T");
    let [before, then] = [heard("Pressed"), heard("in Notes")];
    let [from, to] = sides(&keys);
    assert!(before[1] < from && to < then[0], "{before:?} {from} {to} {then:?}");
    assert!(look::ink(&keys, keys.bounds()) > 0.5, "they are drawn");
    assert!(then[1] < heard("0.3 s")[0]);

    shown.sheet.show(Page::from([row("cmd+w", "in Mail")]), true);
    shown.sheet.view().layoutSubtreeIfNeeded();
    shown.named::<NSView>("command and W");
    look::saying(shown.sheet.view(), "in Mail");
    assert!(
        !look::has(shown.sheet.view(), "shift, command and T"),
        "others are gone"
    );
}

/// A picture that AppKit reads, black in its upper half and white in the lower one.
fn bmp(wide: u32, high: u32) -> Vec<u8> {
    let row = (3 * wide).next_multiple_of(4);
    let mut file = b"BM".to_vec();
    let bits = 1 | (24 << 16);
    let head = [54 + row * high, 0, 54, 40, wide, high, bits, 0, 0, 0, 0, 0, 0];
    file.extend(head.into_iter().flat_map(u32::to_le_bytes));
    // Its lowest line comes first.
    for line in 0..high {
        let shade = if line < high / 2 { 0xFF } else { 0x00 };
        file.extend(iter::repeat_n(shade, row as usize));
    }
    file
}

pub fn a_picture_is_small_and_upright_and_a_lost_one_takes_no_room(mtm: MainThreadMarker) {
    let file = env::temp_dir().join(format!("dardo-picture-{}.bmp", process::id()));
    let shown = |between: Option<Row>| {
        let rows = [Some(line("Opened Notes")), between, Some(line("Typed"))];
        Shown::new(Page(rows.into_iter().flatten().collect()), mtm)
    };
    let with_it = || shown(Some(picture(file.to_string_lossy(), ENGLISH)));
    let without = shown(None).sheet.height();
    assert_eq!(with_it().sheet.height(), without, "there is no such file");
    for (pixels, points) in [
        ([640, 400], [320.0, 200.0]),
        ([400, 640], [150.0, 240.0]),
        ([200, 100], [100.0, 50.0]),
    ] {
        let [wide, high] = pixels;
        fs::write(&file, bmp(wide, high)).expect("one can write there");
        let shown = with_it();
        let view = shown.named::<NSView>("What was on the screen");
        let NSSize { width, height } = view.bounds().size;
        assert_eq!([width, height], points);
        assert_eq!(shown.sheet.height(), without + height);
        let [above, below] = [0.25, 0.75].map(|down| look::light(&view, [0.5, down]));
        assert!(above < 0.1 && below > 0.9, "{above} over {below}");
        let corner = NSRect::new(NSPoint::ZERO, NSSize::new(1.0, 1.0));
        assert!(look::ink(&view, corner) < 0.5, "it is round");
    }
    fs::remove_file(&file).expect("it is there");
}

pub fn a_row_that_is_one_button_has_all_that_others_have(mtm: MainThreadMarker) {
    let long = "Find the cheapest train to Valencia on Friday morning, before eleven";
    let row = |words: &str| line(words).noted("15:04").marked(Mark::Failed, ENGLISH).cut();
    let usual = Shown::new(Page::from([row(long), row("Mail")]), mtm);
    let page = Page::from([row(long).opens(|_| {}), row("Mail").opens(|_| {})]);
    let shown = Shown::new(page, mtm);
    assert_eq!(shown.sheet.height(), usual.sheet.height());
    let [cut, whole] = [long, "Mail"].map(|words| {
        let button = shown.named::<NSButton>(&format!("{words}, Not done, 15:04"));
        button.toolTip().map(|tip| tip.to_string())
    });
    assert_eq!((cut.as_deref(), whole), (Some(long), None));
    // Its sign stands between the words and the time.
    let sign = |name: &str| {
        let button = shown.named::<NSButton>(name);
        let NSSize { width, height } = button.bounds().size;
        let before_the_time = NSRect::new(NSPoint::new(width - 68.0, 0.0), NSSize::new(22.0, height));
        look::ink(&button, before_the_time)
    };
    assert!(sign("Mail, Not done, 15:04") > 0.5);
    let without = line("Mail").noted("15:04").cut().opens(|_| {});
    shown.sheet.show(Page::from([without]), true);
    assert_eq!(sign("Mail, 15:04"), 0.0);
}

/// In another language the same words can be half as long again.
pub fn what_has_no_room_on_a_line_goes_on_in_the_next_one(mtm: MainThreadMarker) {
    let long = "What it does without asking me, on this Mac and on all the others";
    let live = |words: &str| line(words).with(switch(false, |_, _| {}).named("Live"));
    let news = |words: &str| label(words).loose().opens(|_| {});
    let used = |words: &str| line(words).noted("888k in and 888k out, for 88 dollars");
    let usual = Shown::new(Page::from([live("Live"), news("1.2.3"), used("Tokens")]), mtm);
    let shown = Shown::new(Page::from([live(long), news(long), used(long)]), mtm);
    let [body, small] = [21.0, 16.0];
    let more = shown.sheet.height() - usual.sheet.height();
    assert_eq!(more, body + small + 2.0 * body, "a line, one of small letters, and two");
    // The switch is where it is in every row, and beside the middle of the words.
    let place = |view: &NSView| view.convertRect_toView(view.bounds(), None);
    let [words, switch] = [
        place(&look::saying(shown.sheet.view(), long)),
        place(&shown.named::<NSButton>("Live")),
    ];
    assert_eq!(switch.max().x, FLOOR.width - FLOOR.edge - FLOOR.pad);
    assert!(words.max().x < switch.min().x);
    assert!((words.mid().y - switch.mid().y).abs() <= 0.5, "{words:?} {switch:?}");
    // One goes from a short one to a long one, and back.
    shown
        .sheet
        .show(Page::from([live("Live"), news("1.2.3"), used("Tokens")]), true);
    assert_eq!(shown.sheet.height(), usual.sheet.height());
}

pub fn there_is_more_under_the_pointer_and_for_who_hears_it(mtm: MainThreadMarker) {
    let used = || line("Tokens today").noted("4k in");
    let more = "3k of them again.".to_owned();
    let shown = Shown::new(Page::from([line("Listening"), used().hinted(&more)]), mtm);
    let told = || {
        let mut tips = vec![];
        look::each(shown.sheet.view(), &mut |view| {
            tips.extend(view.toolTip().map(|tip| tip.to_string()));
        });
        let help = look::saying(shown.sheet.view(), "4k in").accessibilityHelp();
        (tips, help.map(|help| help.to_string()))
    };
    assert_eq!(told(), (vec![more.clone()], Some(more.clone())));
    shown.sheet.show(Page::from([line("Listening"), used()]), true);
    assert_eq!(told(), (vec![], None));
}

pub fn more_of_a_row_is_the_help_of_what_one_uses_in_it(mtm: MainThreadMarker) {
    let shown = Shown::new(Page::from([mutes().hinted("Twice again unmutes it.")]), mtm);
    let menu = shown.named::<NSPopUpButton>("Mute");
    let help = || menu.accessibilityHelp().map(|help| help.to_string());
    assert_eq!(help().as_deref(), Some("Twice again unmutes it."));
    shown.sheet.show(Page::from([mutes()]), true);
    assert_eq!(help(), None);
}

pub fn every_note_ends_at_the_edge(mtm: MainThreadMarker) {
    // The first is only there to be read, and all of the second is a button.
    let page = Page::from([
        label("Tokens today").noted("4k in"),
        line("Settings").noted("4k in").opens(|_| {}),
    ]);
    let shown = Shown::new(page, mtm);
    let read = look::saying(shown.sheet.view(), "4k in");
    let button = shown.named::<NSButton>("Settings, 4k in");
    let (read, button) = (look::ends(&read), look::ends(&button));
    assert!((read - button).abs() <= 0.5, "{read} {button}");
}

pub fn every_control_has_a_name_to_be_spoken(mtm: MainThreadMarker) {
    let page = Page::from([
        ask(""),
        line("Live").with(switch(false, |_, _| {})),
        line("Settings").opens(|_| {}),
        line("Notes").with(button("Remove", |_| {}).named("Remove the notes for Mail")),
    ]);
    let shown = Shown::new(page, mtm);
    for name in ["Ask", "Live", "Settings", "Remove the notes for Mail"] {
        shown.named::<NSView>(name);
    }
}

pub fn a_line_with_nothing_to_press_is_a_text_for_who_hears_it(mtm: MainThreadMarker) {
    let read = phrase("“Undo”", "").needing("In a text");
    let tried = phrase("“Open Notes”", "Goes to it").tried("Try it", |own| own.search = "Notes".into());
    let shown = Shown::new(Page::from([Row::from(read), Row::from(tried)]), mtm);
    let read = look::saying(shown.sheet.view(), "“Undo”, In a text");
    let cell = read.downcast_ref::<NSControl>().and_then(|control| control.cell());
    let cell = cell.expect("it is a button of AppKit");
    assert!(read.isAccessibilityElement() && !cell.isAccessibilityElement());
    let tried = shown.named::<NSButton>("“Open Notes”, Goes to it, Try it");
    // SAFETY: nobody else is told.
    unsafe { tried.performClick(None) };
    assert_eq!(shown.own.borrow().search, "Notes");
}
