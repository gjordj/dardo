//! The window with the list of its pages where one begins to read, and the one that they
//! look at.

use std::cell::{Cell, OnceCell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSEvent, NSEventModifierFlags, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::one_page::FLOOR;
use super::{Frame, LongPage, Moved, press};
use crate::draw::{Act, Arrow, Aside, Floor, Sheet, arrow, seen};
use crate::own::{ESC, Todo};
use crate::shown::{Body, Looked, Window};

/// It opens like this, and gets no smaller.
const SIZE: NSSize = NSSize::new(706.0, 476.0);
/// From both sides to the middle of the button that closes it, on the plate of the list.
const BUTTON: f64 = 30.5;
/// The list, with what is free around its plate.
const LIST: f64 = 216.0;
const AROUND: f64 = 10.0;
/// The page is next to that plate: what is free around it is its own.
const PAGE: f64 = LIST - AROUND;
/// The name of the page, with room for the light of what stands beside it, and then the
/// page.
const NAME: f64 = 25.0;
const TOP: f64 = 70.0;
const HEAD: Floor = Floor {
    width: SIZE.width - PAGE,
    top: 8.0,
    bottom: 8.0,
    ..FLOOR
};
const BODY: Floor = Floor {
    bottom: 20.0,
    between: 16.0,
    ..HEAD
};
/// Under the list: its words are under the names in that.
const FOOT: Floor = Floor {
    width: LIST - 2.0 * AROUND,
    top: 4.0,
    bottom: 4.0,
    edge: 0.0,
    pad: 14.0,
    ..FLOOR
};
/// From there to the lower edge of the window.
const UNDER: f64 = 12.0;

struct Parts {
    aside: Aside,
    foot: Sheet,
    head: Sheet,
    /// Each at the number of its page, and there since they looked at that.
    bodies: [OnceCell<Sheet>; Window::LISTED],
    long: OnceCell<LongPage>,
    /// Which of them is there now.
    body: RefCell<Option<Retained<NSView>>>,
}

struct Ivars {
    act: Act,
    at: Cell<Window>,
    /// They have just opened a page, and see its beginning.
    begins: Cell<bool>,
    parts: Parts,
}

define_class!(
    /// All that is in the window. It hears the keys that nothing in it knows.
    // SAFETY: it leaves to the originals the keys that it does not know either.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Whole;

    impl Whole {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(keyDown:))]
        fn key_goes_down(&self, event: &NSEvent) {
            let writes = event.charactersIgnoringModifiers().map(|writes| writes.to_string());
            let is_known = match (arrow(event), writes.as_deref()) {
                _ if event.keyCode() == ESC => self.close(),
                (Some(Arrow::Down(by)), _) => self.step(by.into()),
                (_, Some("\r" | " ")) => self.window().is_some_and(|window| press(&window)),
                _ => false,
            };
            if !is_known {
                // SAFETY: with what it was called with.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }

        /// Esc, where one writes.
        #[unsafe(method(cancelOperation:))]
        fn cancels(&self, _: Option<&AnyObject>) {
            self.close();
        }

        #[unsafe(method(performKeyEquivalent:))]
        fn knows(&self, event: &NSEvent) -> bool {
            let held = event.modifierFlags() & NSEventModifierFlags::DeviceIndependentFlagsMask;
            let key = event.charactersIgnoringModifiers().map(|key| key.to_string());
            let looks_for = held == NSEventModifierFlags::Command && key.as_deref() == Some("f");
            // SAFETY: with what it was called with.
            (looks_for && self.look_for()) || unsafe { msg_send![super(self), performKeyEquivalent: event] }
        }
    }
);

impl Whole {
    fn new(act: &Act, mtm: MainThreadMarker) -> Retained<Whole> {
        let parts = Parts {
            aside: Aside::new(LIST, act, mtm),
            foot: Sheet::new(FOOT, act, mtm),
            head: Sheet::new(HEAD, act, mtm),
            bodies: Default::default(),
            long: OnceCell::new(),
            body: RefCell::default(),
        };
        let whole = Whole::alloc(mtm).set_ivars(Ivars {
            act: act.clone(),
            at: Cell::new(Window::General),
            begins: Cell::new(false),
            parts,
        });
        // SAFETY: `init` of an NSView.
        let whole: Retained<Whole> = unsafe { msg_send![super(whole), init] };
        whole.setFrameSize(SIZE);
        let Parts { aside, foot, head, .. } = &whole.ivars().parts;
        let high = NSAutoresizingMaskOptions::ViewHeightSizable;
        // It is flipped: this is what is over a view.
        let low = NSAutoresizingMaskOptions::ViewMinYMargin;
        let stays = NSAutoresizingMaskOptions::ViewNotSizable;
        for (view, follows) in [(aside.view(), high), (foot.view(), low), (head.view(), stays)] {
            view.setAutoresizingMask(follows);
            whole.addSubview(view);
        }
        whole
    }

    /// So far from where one begins to read, and from the top.
    fn place(&self, view: &NSView, [from, top]: [f64; 2], width: f64, height: f64) {
        let there = NSRect::new(NSPoint::new(from, top), NSSize::new(width, height));
        view.setFrame(seen(self, SIZE.width, there));
    }

    fn show(&self, looked: Looked, is_news: bool) {
        let Ivars { act, at, begins, parts } = self.ivars();
        let mtm = self.mtm();
        at.set(looked.window);
        let all = self.bounds().size.height;
        self.place(parts.aside.view(), [0.0, 0.0], LIST, all);
        parts.foot.show(looked.foot, is_news);
        // Its words can have a second line.
        let high = parts.foot.height();
        self.place(parts.foot.view(), [AROUND, all - UNDER - high], FOOT.width, high);
        parts.head.show(looked.head, is_news);
        self.place(parts.head.view(), [PAGE, NAME], HEAD.width, TOP - NAME);
        match looked.body {
            Body::Page(page) => {
                let make = || Sheet::new(BODY, act, mtm);
                let sheet = parts.bodies[looked.window as usize].get_or_init(make);
                let is_new = self.put(sheet.view());
                sheet.show(page, is_news);
                if begins.take() || is_new {
                    sheet.begin();
                }
            }
            Body::Long { name, rows, under } => {
                let place = [BODY.edge, BODY.top, BODY.width - 2.0 * BODY.edge];
                let long = parts.long.get_or_init(|| LongPage::new(place, act, mtm));
                self.put(long.view());
                long.show(name, rows, under, is_news);
            }
        }
        // Last: what had the keyboard may be gone.
        let (name, groups) = looked.list;
        parts.aside.show(name, &groups);
    }

    /// In the place of what was there. Whether that was something else.
    fn put(&self, view: &NSView) -> bool {
        let height = self.bounds().size.height - TOP;
        self.place(view, [PAGE, TOP], BODY.width, height);
        // SAFETY: nobody takes it away meanwhile.
        if unsafe { view.superview() }.is_some() {
            return false;
        }
        if let Some(before) = self.ivars().parts.body.replace(Some(view.retain())) {
            before.removeFromSuperview();
        }
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewHeightSizable);
        self.addSubview(view);
        true
    }

    /// Whoever has the keyboard in the list goes from page to page, and in a long page
    /// from row to row.
    fn step(&self, by: isize) -> bool {
        let Parts { aside, long, .. } = &self.ivars().parts;
        if aside.has_the_keyboard() {
            aside.step(by);
            return true;
        }
        long.get().is_some_and(|long| long.step(by))
    }

    /// Whether there is a field for that.
    fn look_for(&self) -> bool {
        let field = self.ivars().parts.head.field();
        let window = self.window();
        field.is_some_and(|field| window.is_some_and(|window| window.makeFirstResponder(Some(&field))))
    }

    fn close(&self) -> bool {
        let at = self.ivars().at.get();
        (self.ivars().act)(Box::new(move |own| own.todo.push(Todo::Close(at))));
        true
    }
}

pub struct ManyPages {
    pub frame: Frame,
    whole: Retained<Whole>,
}

impl ManyPages {
    pub fn new(act: &Act, moved: Moved, mtm: MainThreadMarker) -> ManyPages {
        let whole = Whole::new(act, mtm);
        let frame = Frame::new("", &whole, moved, mtm);
        frame.grows_from(SIZE);
        frame.put_the_button(BUTTON);
        ManyPages { frame, whole }
    }

    pub fn show(&self, looked: Looked, is_news: bool) {
        self.frame.name(looked.title);
        self.whole.show(looked, is_news);
    }

    /// They have just opened a page, and it comes next.
    pub fn begins(&self) {
        self.whole.ivars().begins.set(true);
    }
}
