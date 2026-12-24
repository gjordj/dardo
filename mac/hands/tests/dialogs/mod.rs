//! A program that asks something, in a window that nobody sees.

use std::io::Write;
use std::ptr::{NonNull, null_mut};
use std::thread;
use std::time::Duration;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchTime};
use freefall_system::testing::app_behind;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, class, extern_class, extern_methods, msg_send};
use objc2_app_kit::{
    NSBackingStoreType, NSButton, NSEvent, NSEventMask, NSTextField, NSTextView, NSView, NSWindow,
    NSWindowAnimationBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSSize, NSString, NSURL, ns_string};

pub const ARGUMENT: &str = "--dialog";

/// Nobody would see it there, even if it showed.
const NOWHERE: NSPoint = NSPoint::new(-30_000.0, -30_000.0);
const SIZE: NSSize = NSSize::new(600.0, 300.0);
/// On the screen, for what is clicked.
const SOMEWHERE: NSPoint = NSPoint::new(200.0, 300.0);
/// Nobody sees it, and the Mac draws it all the same. In what it does not draw there
/// is no button to save.
const FAINT: f64 = 0.02;
/// Until all that moves stands still.
const SETTLES: Duration = Duration::from_millis(1200);

extern_class!(
    // SAFETY: that is what it is made of, and it is for the main thread.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct NSAlert;
);

impl NSAlert {
    extern_methods!(
        // SAFETY: these are its methods.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        fn new(main: MainThreadMarker) -> Retained<Self>;

        #[unsafe(method(setMessageText:))]
        #[unsafe(method_family = none)]
        fn asks(&self, text: &NSString);

        #[unsafe(method(addButtonWithTitle:))]
        #[unsafe(method_family = none)]
        fn button(&self, title: &NSString) -> Retained<NSButton>;

        #[unsafe(method(setAccessoryView:))]
        #[unsafe(method_family = none)]
        fn holds(&self, view: Option<&NSView>);

        #[unsafe(method(window))]
        #[unsafe(method_family = none)]
        fn window(&self) -> Retained<NSWindow>;

        #[unsafe(method(runModal))]
        #[unsafe(method_family = none)]
        fn run(&self) -> isize;
    );
}

pub fn show(scene: &str) {
    let main = MainThreadMarker::new().unwrap();
    let app = app_behind(main);
    let window = window(scene, main);
    let on = window.clone();
    // It takes every key, so that none of them makes a sound.
    let keys = RcBlock::new(move |event: NonNull<NSEvent>| {
        // SAFETY: it is there for as long as this.
        match unsafe { event.as_ref() }.keyCode() {
            48 => say("tab"),
            53 => {
                say("escape");
                let sheet = on.attachedSheet();
                sheet.into_iter().for_each(|sheet| on.endSheet(&sheet));
            }
            other => say(&format!("key {other}")),
        }
        null_mut()
    });
    // SAFETY: the block gives back no event.
    let _monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &keys) };
    let picks = matches!(scene, "open" | "open on a window" | "save");
    let _panel = picks.then(|| pick(scene, &window));
    let alert = (!picks && !matches!(scene, "window" | "like a dialog")).then(|| alert(scene, main));
    match alert.clone() {
        // Its own loop keeps the main queue waiting.
        Some(alert) if scene == "alert" => {
            later(move || say(&format!("answered {}", alert.run())));
            thread::spawn(|| {
                thread::sleep(2 * SETTLES);
                say("there");
            });
        }
        alert => {
            let alert = alert.as_deref();
            alert.into_iter().for_each(|alert| hang(alert, &window));
            later(|| say("there"));
        }
    }
    app.run();
}

fn window(scene: &str, main: MainThreadMarker) -> Retained<NSWindow> {
    // SAFETY: an ordinary window, released once by `Retained`.
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main),
            NSRect::new(NOWHERE, SIZE),
            NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
            NSBackingStoreType::Buffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    if scene == "like a dialog" {
        // SAFETY: it takes a text.
        let _: () = unsafe { msg_send![&window, setAccessibilitySubrole: ns_string!("AXDialog")] };
    }
    let text = NSTextView::initWithFrame(NSTextView::alloc(main), NSRect::new(NSPoint::new(0.0, 0.0), SIZE));
    window.contentView().unwrap().addSubview(&text);
    hide(&window);
    window.orderBack(None);
    // That brings it back to a screen.
    hide(&window);
    window
}

/// The buttons of an alert answer 1000, 1001 and so on.
fn alert(scene: &str, main: MainThreadMarker) -> Retained<NSAlert> {
    let alert = NSAlert::new(main);
    alert.asks(ns_string!("Do you want to close this tab?"));
    alert.button(ns_string!("Terminate"));
    if scene != "no button" {
        let cancel = alert.button(ns_string!("Cancel"));
        if scene == "no key" {
            cancel.setKeyEquivalent(ns_string!(""));
        }
    }
    if scene == "field" {
        let field = NSTextField::textFieldWithString(ns_string!("a name"), main);
        field.setFrameSize(NSSize::new(200.0, 24.0));
        alert.holds(Some(&field));
    }
    hide(&alert.window());
    alert
}

fn hang(alert: &NSAlert, on: &NSWindow) {
    // One that an Escape ended has no answer of a button.
    let answered = RcBlock::new(|answer: isize| {
        if answer >= 1000 {
            say(&format!("answered {answer}"));
        }
    });
    // SAFETY: the block takes what the answer is, a number.
    let _: () = unsafe { msg_send![alert, beginSheetModalForWindow: on, completionHandler: &*answered] };
    hide(&alert.window());
}

/// The user would pick a file in it.
fn pick(scene: &str, window: &NSWindow) -> Retained<NSWindow> {
    window.setFrameOrigin(SOMEWHERE);
    let folder = NSString::from_str(std::env::current_dir().unwrap().to_str().unwrap());
    let folder = NSURL::fileURLWithPath_isDirectory(&folder, true);
    let answered = RcBlock::new(|answer: isize| say(&format!("answered {answer}")));
    // SAFETY: it is a window, these are its methods, and the block takes what the
    // answer is, a number.
    unsafe {
        let panel: Retained<NSWindow> = match scene {
            "save" => msg_send![class!(NSSavePanel), savePanel],
            _ => msg_send![class!(NSOpenPanel), openPanel],
        };
        let _: () = msg_send![&panel, setDirectoryURL: &*folder];
        hide_there(&panel);
        let _: () = match scene {
            "open on a window" => {
                msg_send![&panel, beginSheetModalForWindow: window, completionHandler: &*answered]
            }
            _ => msg_send![&panel, beginWithCompletionHandler: &*answered],
        };
        hide_there(&panel);
        panel.setAlphaValue(FAINT);
        panel
    }
}

fn hide(window: &NSWindow) {
    hide_there(window);
    window.setFrameOrigin(NOWHERE);
}

fn hide_there(window: &NSWindow) {
    window.setAlphaValue(0.0);
    window.setIgnoresMouseEvents(true);
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
}

fn later(then: impl FnOnce() + 'static) {
    struct OnMain<F>(F);
    // SAFETY: it is made and run on the main thread.
    unsafe impl<F> Send for OnMain<F> {}
    let then = OnMain(then);
    let settled = DispatchTime::try_from(SETTLES).unwrap();
    let _ = DispatchQueue::main().after(settled, move || {
        let OnMain(then) = { then };
        then();
    });
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}
