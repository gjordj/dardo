//! For the tests that act on the Mac they run on.

use std::process::Child;
use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

use crate::is_locked;

/// Runs them when the user asked for it. `what`: they do to the Mac.
pub fn on_this_mac(what: &str, tests: impl FnOnce()) {
    if std::env::var_os("DARDO_MAC").is_none() {
        println!("left out: {what} (DARDO_MAC=1 runs it)");
    } else if is_locked() {
        println!("left out: the screen is locked, and no app shows or says what is in its windows");
    } else {
        tests();
    }
}

/// A program that a test has started. It ends with the test, whatever happens.
pub struct Closing(pub Child);

impl Drop for Closing {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The app of a test, which has yet to run. Any other that starts from a
/// terminal comes to the front as soon as it does, over what the user types in.
pub fn app_behind(main: MainThreadMarker) -> Retained<NSApplication> {
    let app = NSApplication::sharedApplication(main);
    app.setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    app.finishLaunching();
    later(main, Duration::from_millis(300), move || {
        NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    });
    app
}

/// Runs it on the main thread after that time, once an app runs there.
pub fn later(_: MainThreadMarker, after: Duration, then: impl FnOnce() + 'static) {
    struct OnMain<F>(F);
    // SAFETY: it is made and run on the main thread.
    unsafe impl<F> Send for OnMain<F> {}
    let then = OnMain(then);
    let due = DispatchTime::try_from(after).unwrap_or(DispatchTime::NOW);
    let _ = DispatchQueue::main().after(due, move || {
        let OnMain(then) = { then };
        then();
    });
}
