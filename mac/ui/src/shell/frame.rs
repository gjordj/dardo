//! A window that is there until the app ends, and only closes meanwhile.

use std::cell::{Cell, OnceCell};
use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityStandardWindowSubrole, NSBackingStoreType, NSColor, NSTextView, NSToolbar, NSView,
    NSWindow, NSWindowButton, NSWindowDelegate, NSWindowStyleMask, NSWindowTitleVisibility, NSWindowToolbarStyle,
};
use objc2_foundation::{NSNotification, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};

use super::Moved;
use crate::draw::{Glass, editor, is_from_right, pane};

pub struct Ivars {
    is_open: Cell<bool>,
    closed: Cell<Option<Instant>>,
    /// It is gone as soon as the user is elsewhere.
    is_fleeting: bool,
    /// How far in the middle of the button is that closes it, from the side where one begins
    /// to read and from the top. `None`: where macOS has it.
    button: Cell<Option<f64>>,
    moved: Moved,
    editor: OnceCell<Retained<NSTextView>>,
}

define_class!(
    /// Knows whether a window is open, and who writes in it.
    // SAFETY: NSObject asks nothing of its subclasses.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Watcher;

    unsafe impl NSObjectProtocol for Watcher {}

    unsafe impl NSWindowDelegate for Watcher {
        #[unsafe(method(windowWillClose:))]
        fn window_closes(&self, _: &NSNotification) {
            self.closes();
        }

        /// macOS puts its button back each time.
        #[unsafe(method(windowDidResize:))]
        fn has_another_size(&self, news: &NSNotification) {
            let window = news.object().and_then(|window| window.downcast::<NSWindow>().ok());
            if let Some(window) = window {
                self.place_the_button(&window);
            }
        }

        #[unsafe(method(windowDidResignKey:))]
        fn is_left(&self, news: &NSNotification) {
            let window = news.object().and_then(|window| window.downcast::<NSWindow>().ok());
            if let (true, Some(window)) = (self.ivars().is_fleeting, window) {
                window.close();
                self.closes();
            }
        }

        #[unsafe(method_id(windowWillReturnFieldEditor:toObject:))]
        fn writes(&self, _: &NSWindow, _: Option<&AnyObject>) -> Option<Retained<AnyObject>> {
            let editor = self.ivars().editor.get_or_init(|| editor(self.mtm())).clone();
            Some(editor.into_super().into_super().into_super().into_super().into())
        }
    }
);

impl Watcher {
    pub fn new(is_fleeting: bool, moved: Moved, mtm: MainThreadMarker) -> Retained<Watcher> {
        let watcher = Watcher::alloc(mtm).set_ivars(Ivars {
            is_open: Cell::new(false),
            closed: Cell::new(None),
            is_fleeting,
            button: Cell::new(None),
            moved,
            editor: OnceCell::new(),
        });
        // SAFETY: `init` of an NSObject.
        unsafe { msg_send![super(watcher), init] }
    }

    pub fn is_open(&self) -> bool {
        self.ivars().is_open.get()
    }

    pub fn opens(&self) {
        self.ivars().is_open.set(true);
    }

    /// AppKit says it only of a window that was on the screen.
    pub fn closes(&self) {
        if self.ivars().is_open.replace(false) {
            self.ivars().closed.set(Some(Instant::now()));
            (self.ivars().moved)();
        }
    }

    /// The last time. `None`: it never was open.
    pub fn closed(&self) -> Option<Instant> {
        self.ivars().closed.get()
    }

    fn place_the_button(&self, window: &NSWindow) {
        let Some(middle) = self.ivars().button.get() else {
            return;
        };
        let Some(button) = window.standardWindowButton(NSWindowButton::CloseButton) else {
            return;
        };
        // SAFETY: nobody takes it away while this looks at it.
        let Some(bar) = (unsafe { button.superview() }) else {
            return;
        };
        let NSSize { width, height } = window.frame().size;
        let left = match window.contentView().is_some_and(|all| is_from_right(&all)) {
            true => width - middle,
            false => middle,
        };
        let there = NSPoint::new(left, height - middle);
        let (there, size) = (bar.convertPoint_fromView(there, None), button.frame().size);
        button.setFrameOrigin(NSPoint::new(there.x - size.width / 2.0, there.y - size.height / 2.0));
    }
}

/// AppKit takes a window that cannot be made small for a dialog, and whoever
/// hears what is in it would hear each of its buttons as an answer.
pub fn asks_nothing(window: &NSWindow) {
    // SAFETY: a constant of AppKit.
    window.setAccessibilitySubrole(Some(unsafe { NSAccessibilityStandardWindowSubrole }));
}

pub struct Frame {
    pub window: Retained<NSWindow>,
    watcher: Retained<Watcher>,
}

impl Frame {
    /// In the middle of the screen, as large as what is in it.
    pub fn new(title: &str, content: &NSView, moved: Moved, mtm: MainThreadMarker) -> Frame {
        // SAFETY: an ordinary window, which `Retained` releases, and not the
        // one who closes it.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::ZERO, content.frame().size),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                true,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        // Its page says what it is about.
        window.setTitle(&NSString::from_str(title));
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        window.setTitlebarAppearsTransparent(true);
        // With a bar there, be it empty, its button is as far from the corner
        // as in the windows of the system, and that is as round.
        window.setToolbar(Some(&NSToolbar::new(mtm)));
        window.setToolbarStyle(NSWindowToolbarStyle::Unified);
        for useless in [NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton] {
            if let Some(button) = window.standardWindowButton(useless) {
                button.setHidden(true);
            }
        }
        window.setMovableByWindowBackground(true);
        window.setOpaque(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setContentView(Some(&pane(Glass::Window, content, mtm)));
        asks_nothing(&window);
        window.center();
        let watcher = Watcher::new(false, moved, mtm);
        window.setDelegate(Some(ProtocolObject::from_ref(&*watcher)));
        Frame { window, watcher }
    }

    /// What is in it now. One hears it, and sees it where macOS lists the windows.
    pub fn name(&self, title: &str) {
        if self.window.title().to_string() != title {
            self.window.setTitle(&NSString::from_str(title));
        }
        // A title puts it back, and another language can have it at the other side.
        self.watcher.place_the_button(&self.window);
    }

    /// The middle of the button that closes it is so far from where one begins to read, and
    /// from the top.
    pub fn put_the_button(&self, middle: f64) {
        self.watcher.ivars().button.set(Some(middle));
        self.watcher.place_the_button(&self.window);
    }

    /// They can make it higher than this, and no wider: every row has its width.
    pub fn grows_from(&self, size: NSSize) {
        let window = &self.window;
        window.setStyleMask(window.styleMask() | NSWindowStyleMask::Resizable);
        window.setContentMinSize(size);
        window.setContentMaxSize(NSSize::new(size.width, f64::MAX));
    }

    pub fn is_open(&self) -> bool {
        self.watcher.is_open()
    }

    /// Somebody puts it to the front now.
    pub fn opens(&self) {
        self.watcher.opens();
    }

    pub fn close(&self) {
        self.window.close();
        self.watcher.closes();
    }
}
