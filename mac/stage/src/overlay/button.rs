//! A button on a card: round with a sign on it, or as wide as its word.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSAccessibility, NSButton, NSCursor, NSEvent, NSTrackingArea, NSTrackingAreaOptions};
use objc2_foundation::NSString;
use objc2_quartz_core::CALayer;

use crate::geometry::Size;
use crate::layout::WIDEST;
use crate::paint::{Canvas, Style, Words, colour};

pub(super) const HEIGHT: f64 = 26.0;
/// Of its sign, for each point of that.
const SIGN: f64 = 11.0 / HEIGHT;
/// Before a word and after it.
const SIDE: f64 = 13.0;

pub(super) struct State {
    canvas: Canvas,
    size: Size,
    press: Box<dyn Fn(&Button)>,
}

define_class!(
    // SAFETY: a button may have subclasses, and this one is not dropped in a
    // way of its own.
    #[unsafe(super(NSButton))]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    pub(super) struct Button;

    impl Button {
        #[unsafe(method(press:))]
        fn press(&self, _from: Option<&AnyObject>) {
            (self.ivars().press)(self);
        }

        /// Its window is seldom the one with the keyboard.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _event: &NSEvent) {
            self.shade(0.18);
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.shade(0.09);
        }

        /// It may lie on a text, over which the pointer is another one.
        #[unsafe(method(cursorUpdate:))]
        fn cursor_update(&self, _event: &NSEvent) {
            NSCursor::arrowCursor().set();
        }
    }
);

impl Button {
    /// `says`: to who hears it, and to who wonders what it does.
    pub fn new(
        main: MainThreadMarker,
        canvas: Canvas,
        wide: f64,
        says: &str,
        press: impl Fn(&Button) + 'static,
    ) -> Retained<Button> {
        Button::of(main, canvas, Size::new(wide, wide), says, press)
    }

    /// `does`: to who wonders what comes of it.
    pub fn with_word(
        main: MainThreadMarker,
        canvas: Canvas,
        word: &str,
        does: &str,
        press: impl Fn(&Button) + 'static,
    ) -> Retained<Button> {
        let words = Words::new(word, Style::Strong, canvas.look.ink());
        let line = words.line(WIDEST);
        let size = Size::new(canvas.whole(line.w) + 2.0 * SIDE, HEIGHT);
        let button = Button::of(main, canvas, size, does, press);
        button.setAccessibilityLabel(Some(&NSString::from_str(word)));
        button.put(&canvas.line(&words, line.around(size.at(0.0, 0.0).center())));
        button
    }

    fn of(
        main: MainThreadMarker,
        canvas: Canvas,
        size: Size,
        says: &str,
        press: impl Fn(&Button) + 'static,
    ) -> Retained<Button> {
        let state = State {
            canvas,
            size,
            press: Box::new(press),
        };
        let button = Button::alloc(main).set_ivars(state);
        // SAFETY: a button is made without anything.
        let button: Retained<Button> = unsafe { msg_send![super(button), init] };
        button.setTitle(&NSString::new());
        button.setBordered(false);
        button.setWantsLayer(true);
        if let Some(layer) = button.layer() {
            layer.setCornerRadius(size.h / 2.0);
        }
        let says = NSString::from_str(says);
        button.setToolTip(Some(&says));
        button.setAccessibilityLabel(Some(&says));
        // SAFETY: the button has this method, and it holds itself weakly.
        unsafe {
            button.setTarget(Some(&button));
            button.setAction(Some(sel!(press:)));
        }
        type Tells = NSTrackingAreaOptions;
        // Only a window with the keyboard asks which pointer it is.
        for options in [
            Tells::MouseEnteredAndExited | Tells::ActiveAlways,
            Tells::CursorUpdate | Tells::ActiveInKeyWindow,
        ] {
            // SAFETY: the owner takes these events, and it lives as long as its
            // area. Nothing goes with them.
            let area = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(
                    NSTrackingArea::alloc(),
                    button.bounds(),
                    options | Tells::InVisibleRect,
                    Some(&button),
                    None,
                )
            };
            button.addTrackingArea(&area);
        }
        button.shade(0.09);
        button
    }

    pub fn size(&self) -> Size {
        self.ivars().size
    }

    /// `sign`: by its name in the system.
    pub fn show(&self, sign: &str) {
        let State { canvas, size, .. } = *self.ivars();
        let sign = canvas.symbol(sign, canvas.look.ink(), SIGN * size.h, size.at(0.0, 0.0));
        if let Some(layer) = self.layer() {
            // SAFETY: only the main thread changes these layers.
            let old = unsafe { layer.sublayers() };
            for old in old.iter().flatten() {
                old.removeFromSuperlayer();
            }
        }
        sign.iter().for_each(|sign| self.put(sign));
    }

    fn put(&self, on: &CALayer) {
        if let Some(layer) = self.layer() {
            layer.addSublayer(on);
        }
    }

    fn shade(&self, ink: f64) {
        if let Some(layer) = self.layer() {
            layer.setBackgroundColor(Some(&colour(self.ivars().canvas.look.ink().faded(ink))));
        }
    }
}
