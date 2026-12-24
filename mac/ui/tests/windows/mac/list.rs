//! A page that can be very long.

use std::cell::RefCell;
use std::rc::Rc;

use dardo_ui::testing::page::*;
use dardo_ui::testing::{Act, Body, Content, List, OffScreen, Own, Window, samples};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSButton, NSTableView};
use objc2_foundation::NSSize;

use super::look;

/// From the edge of the list to its words.
const PAD: f64 = 16.0;

struct Shown {
    list: List,
    table: Retained<NSTableView>,
    window: OffScreen,
    own: Rc<RefCell<Own>>,
}

impl Shown {
    fn new(rows: usize, mtm: MainThreadMarker) -> Shown {
        Shown::with(page(rows), 240.0, mtm)
    }

    fn with(page: Page, width: f64, mtm: MainThreadMarker) -> Shown {
        let own = Rc::new(RefCell::new(Own::default()));
        let act = {
            let own = own.clone();
            Rc::new(move |what: Box<dyn FnOnce(&mut Own)>| what(&mut own.borrow_mut()))
        };
        let act: Act = act;
        let list = List::new(PAD, &act, mtm);
        list.show("Tasks", page);
        let window = OffScreen::new(list.view(), NSSize::new(width, 300.0), mtm);
        list.view().layoutSubtreeIfNeeded();
        let table = look::first(list.view());
        Shown {
            list,
            table,
            window,
            own,
        }
    }

    /// The row that has the keyboard.
    fn lit(&self) -> Retained<NSButton> {
        let lit = self.window.window.firstResponder();
        lit.and_then(|lit| lit.downcast().ok()).expect("one has it")
    }
}

/// The first one is a heading.
fn page(rows: usize) -> Page {
    let entry = |n: usize| {
        line(format!("Task {n}"))
            .close()
            .opens(move |own| own.search += &format!("{n} "))
    };
    Page([label("Today")].into_iter().chain((1..rows).map(entry)).collect())
}

pub fn a_long_list_makes_only_the_rows_one_sees(mtm: MainThreadMarker) {
    let shown = Shown::new(200, mtm);
    assert_eq!(shown.table.numberOfRows(), 200);
    let made = |row| shown.table.viewAtColumn_row_makeIfNecessary(0, row, false).is_some();
    assert!(made(0) && made(5) && !made(150));
}

pub fn the_arrows_go_from_one_to_the_next_that_can_be_pressed(mtm: MainThreadMarker) {
    let shown = Shown::new(200, mtm);
    assert!(!shown.list.step(1), "none of them has the keyboard");
    let first = look::named::<NSButton>(shown.list.view(), "Task 1");
    shown.window.window.makeFirstResponder(Some(&first));
    let step = |by: isize| {
        assert!(shown.list.step(by));
        shown.lit().accessibilityLabel().expect("it has a name").to_string()
    };
    assert_eq!([1, 1, -1, -1].map(step), ["Task 2", "Task 3", "Task 2", "Task 1"]);
    assert_eq!(step(-1), "Task 1", "a heading is no task");
    let last = (1..40).map(|_| step(1)).last();
    assert_eq!(last.as_deref(), Some("Task 40"), "it comes into sight");
    // SAFETY: a button asks nothing of who presses it.
    unsafe { shown.lit().performClick(None) };
    assert_eq!(shown.own.borrow().search, "40 ");
}

pub fn a_list_stays_where_one_scrolled_it(mtm: MainThreadMarker) {
    let shown = Shown::new(200, mtm);
    shown.table.scrollRowToVisible(150);
    let before = shown.table.visibleRect();
    shown.list.show("Tasks", page(200));
    shown.list.show("Tasks", page(201));
    assert_eq!(shown.table.visibleRect(), before);
}

pub fn a_line_of_the_history_fits_wherever_it_stands(mtm: MainThreadMarker) {
    let history = dardo_ui::testing::Shown::Window(Window::History);
    let Content::Looked(looked) = history.content(&samples::ready(), &samples::own()) else {
        panic!("it is in the window with the list")
    };
    let Body::Long { rows: page, .. } = looked.body else {
        panic!("it can be very long")
    };
    let failed = page.0.iter().find(|row| row.mark.is_some()).expect("one that failed");
    for width in [430.0, 460.0] {
        let shown = Shown::with(page.clone(), width, mtm);
        let row = |words: &str, sign: &str, time: &str| {
            let heard = [words, sign, time].into_iter().filter(|part| !part.is_empty());
            let heard: Vec<&str> = heard.collect();
            look::named::<NSButton>(shown.list.view(), &heard.join(", "))
        };
        let long = row(&failed.words, "Not done", &failed.note);
        assert!(
            long.toolTip().is_some(),
            "its words are cut, and there under the pointer"
        );
        for one in page.0.iter().filter(|row| row.press.is_some()) {
            let sign = if one.mark.is_some() { "Not done" } else { "" };
            let end = look::ends(&row(&one.words, sign, &one.note));
            // A 1 has more room around it than a 9.
            assert!((width - PAD - end).abs() <= 2.0, "{}: {end} of {width}", one.note);
        }
    }
}
