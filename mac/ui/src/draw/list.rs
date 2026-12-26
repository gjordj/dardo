//! A page that can be very long: only the rows one sees are made.

use std::cell::RefCell;

use dardo_stage::Scroll;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSButton, NSColor, NSControlTextEditingDelegate, NSEvent, NSTableColumn, NSTableView,
    NSTableViewDataSource, NSTableViewDelegate, NSTableViewSelectionHighlightStyle, NSTableViewStyle, NSView,
};
use objc2_foundation::{NSInteger, NSObjectProtocol, NSSize, NSString, ns_string};

use super::mirror::{is_from_right, turn};
use super::row::{Room, RowView};
use super::target::Act;
use crate::page::{Page, Row};

const HEIGHT: f64 = 32.0;

define_class!(
    /// AppKit's own takes the arrows, to choose a row. Here a row has the keyboard, and
    /// what this is in goes from one to the next.
    // SAFETY: nothing else of what NSTableView does is changed.
    #[unsafe(super(NSTableView))]
    #[thread_kind = MainThreadOnly]
    struct Table;

    impl Table {
        #[unsafe(method(keyDown:))]
        fn key_goes_down(&self, event: &NSEvent) {
            // SAFETY: it holds this one, and is there meanwhile.
            if let Some(next) = unsafe { self.nextResponder() } {
                next.keyDown(event);
            }
        }
    }
);

struct Ivars {
    rows: RefCell<Vec<Row>>,
    /// From the edge to the words.
    pad: f64,
    act: Act,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Rows;

    unsafe impl NSObjectProtocol for Rows {}

    unsafe impl NSTableViewDataSource for Rows {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn count(&self, _: &NSTableView) -> NSInteger {
            self.ivars().rows.borrow().len() as NSInteger
        }
    }

    unsafe impl NSControlTextEditingDelegate for Rows {}

    unsafe impl NSTableViewDelegate for Rows {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn view(&self, table: &NSTableView, _: Option<&NSTableColumn>, place: NSInteger) -> Option<Retained<NSView>> {
            self.make(table, place)
        }

        /// What there is to press is in the rows.
        #[unsafe(method(tableView:shouldSelectRow:))]
        fn can_be_chosen(&self, _: &NSTableView, _: NSInteger) -> bool {
            false
        }
    }
);

impl Rows {
    fn make(&self, table: &NSTableView, place: NSInteger) -> Option<Retained<NSView>> {
        let row = self.ivars().rows.borrow().get(usize::try_from(place).ok()?).cloned()?;
        let room = Room {
            width: table.bounds().size.width,
            pad: self.ivars().pad,
        };
        let made = RowView::new(row, room, &self.ivars().act, self.mtm());
        let view = made.view();
        turn(view, is_from_right(table));
        Some(view.into())
    }
}

pub struct List {
    scroll: Retained<Scroll>,
    table: Retained<NSTableView>,
    rows: Retained<Rows>,
}

impl List {
    /// `pad`: from its edge to the words.
    pub fn new(pad: f64, act: &Act, mtm: MainThreadMarker) -> List {
        let rows = Rows::alloc(mtm).set_ivars(Ivars {
            rows: RefCell::default(),
            pad,
            act: act.clone(),
        });
        // SAFETY: `init` of an NSObject.
        let rows: Retained<Rows> = unsafe { msg_send![super(rows), init] };
        // SAFETY: `init` of an NSTableView.
        let table: Retained<Table> = unsafe { msg_send![Table::alloc(mtm), init] };
        let table = table.into_super();
        table.addTableColumn(&NSTableColumn::initWithIdentifier(
            NSTableColumn::alloc(mtm),
            ns_string!("rows"),
        ));
        table.setHeaderView(None);
        table.setStyle(NSTableViewStyle::Plain);
        table.setBackgroundColor(&NSColor::clearColor());
        table.setSelectionHighlightStyle(NSTableViewSelectionHighlightStyle::None);
        table.setRefusesFirstResponder(true);
        table.setRowHeight(HEIGHT);
        table.setIntercellSpacing(NSSize::ZERO);
        // SAFETY: the list holds them for as long as the table is there.
        unsafe {
            table.setDataSource(Some(ProtocolObject::from_ref(&*rows)));
            table.setDelegate(Some(ProtocolObject::from_ref(&*rows)));
        }
        let scroll = Scroll::new(&table, mtm);
        List { scroll, table, rows }
    }

    /// `name`: what VoiceOver calls it.
    pub fn show(&self, name: &str, page: Page) {
        self.table.setAccessibilityLabel(Some(&NSString::from_str(name)));
        let rows = &self.rows.ivars().rows;
        if *rows.borrow() != page.0 {
            *rows.borrow_mut() = page.0;
            self.table.reloadData();
        }
    }

    /// The keyboard goes from the row that has it to the next one that can be pressed,
    /// or to the one above. Whether one of them had it.
    pub fn step(&self, by: isize) -> bool {
        let Some(window) = self.table.window() else {
            return false;
        };
        let has_it = window.firstResponder().and_then(|one| one.downcast::<NSView>().ok());
        let now = has_it.map_or(-1, |view| self.table.rowForView(&view));
        let Ok(now) = usize::try_from(now) else { return false };
        let next = {
            let rows = self.rows.ivars().rows.borrow();
            let next = |place: &usize| place.checked_add_signed(by).filter(|place| *place < rows.len());
            let mut all = std::iter::successors(next(&now), next);
            all.find(|place| rows[*place].press.is_some())
        };
        if let Some(next) = next {
            let next = next as NSInteger;
            self.table.scrollRowToVisible(next);
            let row = self.table.viewAtColumn_row_makeIfNecessary(0, next, true);
            let button = row.and_then(|row| row.subviews().iter().find_map(|view| view.downcast::<NSButton>().ok()));
            if let Some(button) = button {
                window.makeFirstResponder(Some(&button));
            }
        }
        true
    }

    pub fn view(&self) -> &NSView {
        &self.scroll
    }
}
