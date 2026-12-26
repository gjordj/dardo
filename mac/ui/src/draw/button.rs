//! What one presses: AppKit's own button, with a face of ours.

use std::cell::{Cell, RefCell};
use std::ptr;

use dardo_stage::track;
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityStaticTextRole, NSAccessibilitySwitchSubrole, NSButton, NSButtonType,
    NSControlStateValueOff, NSControlStateValueOn, NSEvent, NSFocusRingType, NSTextView, NSTrackingAreaOptions, NSView,
    NSWindow,
};
use objc2_foundation::{NSEdgeInsets, NSRect, NSSize, ns_string};

use super::faces::{Face, On, State};
use super::look::Theme;
use super::mirror::{draw_as_read, seen};
use super::phrase;
use super::target::Target;

pub struct Ivars {
    face: Face,
    /// AppKit has no words of ours: it would draw them too.
    on: RefCell<On>,
    is_near: Cell<bool>,
    /// AppKit does not keep whom a button tells.
    tells: Retained<Target>,
}

define_class!(
    // SAFETY: a button that draws itself. It calls the originals of the other
    // methods it changes.
    #[unsafe(super(NSButton))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Button;

    impl Button {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            let state = State {
                is_on: self.state() == NSControlStateValueOn,
                is_near: self.is_lit(),
                is_down: self.isHighlighted(),
                is_enabled: self.isEnabled(),
                theme: Theme::of(self),
            };
            let Ivars { face, on, .. } = self.ivars();
            draw_as_read(self, || face.draw(self.bounds(), &on.borrow(), state));
        }

        #[unsafe(method(wantsUpdateLayer))]
        fn draws_no_layer(&self) -> bool {
            false
        }

        #[unsafe(method(intrinsicContentSize))]
        fn size(&self) -> NSSize {
            let Ivars { face, on, .. } = self.ivars();
            face.size(&on.borrow())
        }

        #[unsafe(method(alignmentRectInsets))]
        fn insets(&self) -> NSEdgeInsets {
            self.ivars().face.over()
        }

        #[unsafe(method(focusRingMaskBounds))]
        fn ring(&self) -> NSRect {
            self.bounds()
        }

        #[unsafe(method(drawFocusRingMask))]
        fn draw_ring(&self) {
            self.ivars().face.outline(self.bounds()).fill();
        }

        #[unsafe(method(mouseEntered:))]
        fn comes_near(&self, _: &NSEvent) {
            self.is_near(true);
        }

        #[unsafe(method(mouseExited:))]
        fn goes_away(&self, _: &NSEvent) {
            self.is_near(false);
        }

        /// Of several of which one holds, Tab stops at that one, and the arrows go to
        /// the others.
        #[unsafe(method(canBecomeKeyView))]
        fn is_on_the_way(&self) -> bool {
            // SAFETY: with what it was called with.
            let can: bool = unsafe { msg_send![super(self), canBecomeKeyView] };
            can && (!self.ivars().face.is_one_of_several() || self.state() == NSControlStateValueOn)
        }

        #[unsafe(method(becomeFirstResponder))]
        fn gets_keyboard(&self) -> bool {
            NSView::setNeedsDisplay(self, true);
            // SAFETY: with what it was called with.
            unsafe { msg_send![super(self), becomeFirstResponder] }
        }

        #[unsafe(method(resignFirstResponder))]
        fn loses_keyboard(&self) -> bool {
            NSView::setNeedsDisplay(self, true);
            // SAFETY: with what it was called with.
            unsafe { msg_send![super(self), resignFirstResponder] }
        }

        /// Where a row has a button, only that is pressed.
        #[unsafe(method(mouseDown:))]
        fn goes_down(&self, event: &NSEvent) {
            if self.is_on_what_one_presses(event) {
                // SAFETY: with what it was called with.
                let () = unsafe { msg_send![super(self), mouseDown: event] };
            }
        }

        /// The click that brings the window to the front counts too.
        #[unsafe(method(acceptsFirstMouse:))]
        fn takes_the_first_click(&self, _: Option<&NSEvent>) -> bool {
            true
        }
    }
);

impl Button {
    pub fn new(face: Face, target: &Target, mtm: MainThreadMarker) -> Retained<Button> {
        let button = Button::alloc(mtm).set_ivars(Ivars {
            face,
            on: RefCell::default(),
            is_near: Cell::new(false),
            tells: target.retain(),
        });
        // SAFETY: `init` of an NSButton.
        let button: Retained<Button> = unsafe { msg_send![super(button), init] };
        // What it does, and what VoiceOver says it is.
        button.setButtonType(match face {
            Face::Switch => NSButtonType::Switch,
            _ if face.is_one_of_several() => NSButtonType::Radio,
            _ => NSButtonType::MomentaryPushIn,
        });
        if face == Face::Switch {
            // SAFETY: a constant of AppKit.
            button.setAccessibilitySubrole(Some(unsafe { NSAccessibilitySwitchSubrole }));
        }
        if face == Face::Primary {
            button.setKeyEquivalent(ns_string!("\r"));
        }
        if face.is_row() || matches!(face, Face::Page(_) | Face::Phrase) {
            // What it lies on then says it.
            button.setFocusRingType(NSFocusRingType::None);
        }
        button.setBordered(false);
        button.setTitle(ns_string!(""));
        // SAFETY: the target has that method, and is there for as long as the
        // button.
        unsafe {
            button.setTarget(Some(&button.ivars().tells));
            button.setAction(Some(sel!(act:)));
        }
        watch(&button);
        button
    }

    pub fn show(&self, on: On) {
        self.ivars().on.replace(on);
        self.invalidateIntrinsicContentSize();
        NSView::setNeedsDisplay(self, true);
    }

    pub fn turn(&self, is_on: bool) {
        let state = match is_on {
            true => NSControlStateValueOn,
            false => NSControlStateValueOff,
        };
        if self.state() != state {
            self.setState(state);
        }
    }

    /// There is nothing to press in it: it is a text. Of a button VoiceOver finds the
    /// cell, which is always one to press, so here it finds the view.
    pub fn is_only_read(&self) {
        self.setEnabled(false);
        if let Some(cell) = self.cell() {
            cell.setAccessibilityElement(false);
        }
        self.setAccessibilityElement(true);
        self.setAccessibilityEnabled(true);
        // SAFETY: a constant of AppKit.
        self.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
    }

    /// It is all of a row, as in a menu.
    fn is_row(&self) -> bool {
        self.ivars().face.is_row()
    }

    fn is_lit(&self) -> bool {
        let is_near = self.ivars().is_near.get();
        match self.menu() {
            Some(_) => has_keyboard(self),
            None if self.ivars().face == Face::Phrase => is_near || has_keyboard(self),
            None => is_near,
        }
    }

    fn is_on_what_one_presses(&self, event: &NSEvent) -> bool {
        let on = self.ivars().on.borrow();
        let Some(phrase) = &on.phrase else { return true };
        let place = self.convertPoint_fromView(event.locationInWindow(), None);
        let whole = self.bounds();
        phrase::button(phrase, whole)
            .is_some_and(|(_, button)| self.mouse_inRect(place, seen(self, whole.size.width, button)))
    }

    /// The keyboard goes on from the row under the pointer, so that no other
    /// one is lit. Then it is back where it was at first: at the page in the list that
    /// they look at, or nowhere.
    fn is_near(&self, is_near: bool) {
        self.ivars().is_near.set(is_near);
        NSView::setNeedsDisplay(self, true);
        if let Some(window) = self.menu() {
            let first = window.initialFirstResponder();
            let next: Option<&NSView> = if is_near { Some(self) } else { first.as_deref() };
            window.makeFirstResponder(next.map(|view| &**view));
        }
    }

    /// The window that it is a row of, unless somebody writes in a field there:
    /// then the keyboard is theirs.
    fn menu(&self) -> Option<Retained<NSWindow>> {
        let window = self.window().filter(|_| self.is_row())?;
        let writer = window.firstResponder();
        let is_writing = writer.is_some_and(|writer| writer.downcast_ref::<NSTextView>().is_some());
        (!is_writing).then_some(window)
    }
}

pub fn has_keyboard(view: &NSView) -> bool {
    let writer = view.window().and_then(|window| window.firstResponder());
    writer.is_some_and(|writer| ptr::eq(&raw const *writer, (&raw const *view).cast()))
}

type Tells = NSTrackingAreaOptions;

/// It hears when the pointer comes and goes.
pub fn watch(view: &NSView) {
    track(view, Tells::MouseEnteredAndExited | Tells::ActiveInActiveApp);
}

/// And each time that it moves meanwhile.
pub fn watch_closely(view: &NSView) {
    track(
        view,
        Tells::MouseEnteredAndExited | Tells::ActiveInActiveApp | Tells::MouseMoved,
    );
}
