//! Hears of what the scene does not tell: the pointer moves, and the Mac
//! looks different.

use std::ptr::{NonNull, null_mut};
use std::rc::Rc;

use block2::RcBlock;
use dardo_system::{Display, Rect};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSApplicationDidChangeScreenParametersNotification,
    NSEvent, NSEventMask, NSScreen, NSTrackingArea, NSTrackingAreaOptions, NSView, NSWorkspace,
    NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification, NSWorkspaceActiveSpaceDidChangeNotification,
    NSWorkspaceScreensDidWakeNotification,
};
use objc2_foundation::{
    NSArray, NSDistributedNotificationCenter, NSKeyValueObservingOptions, NSNotificationCenter,
    NSNotificationSuspensionBehavior, NSObjectNSKeyValueObserverRegistration, NSString, ns_string,
};

use super::call::Call;
use super::clock::id;
use super::panel::is_posted;
use crate::geometry::turned_over;
use crate::theme::Look;

/// As the user has it now.
pub(super) fn look(marker: MainThreadMarker) -> Look {
    // SAFETY: both are constants of AppKit.
    let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let appearance = NSApplication::sharedApplication(marker).effectiveAppearance();
    let best = appearance.bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[light, dark]));
    let workspace = NSWorkspace::sharedWorkspace();
    Look {
        is_dark: best.is_some_and(|best| &*best == dark),
        is_strong: workspace.accessibilityDisplayShouldIncreaseContrast(),
        is_still: workspace.accessibilityDisplayShouldReduceMotion(),
        is_opaque: workspace.accessibilityDisplayShouldReduceTransparency(),
        // The size of the text is a setting of the app.
        ..Look::default()
    }
}

/// The part of a display without the Dock and the menu bar. All of it when nobody
/// knows that one.
pub(super) fn free(marker: MainThreadMarker, display: &Display) -> Rect {
    let screens = NSScreen::screens(marker);
    let screen = screens.iter().find(|screen| id(screen) == Some(display.id));
    // AppKit counts from the bottom of the first one.
    let (Some(first), Some(screen)) = (screens.iter().next(), screen) else {
        return display.area;
    };
    let [main, free] = [first.frame(), screen.visibleFrame()]
        .map(|area| Rect::new(area.origin.x, area.origin.y, area.size.width, area.size.height));
    turned_over(free, main)
}

/// Tells when the displays change or wake up, or how the user wants things to
/// look, and when an app takes a whole display or the screen is locked.
pub(super) struct LookWatch {
    marker: MainThreadMarker,
    call: Retained<Call>,
}

impl LookWatch {
    pub fn new(marker: MainThreadMarker, tell: impl Fn() + 'static) -> LookWatch {
        let call = Call::new(marker, tell);
        // SAFETY: the observer has this method, or the one that all observers
        // of a value have, and it is taken away before it goes. The names are
        // constants.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &call,
                Call::method(),
                Some(NSApplicationDidChangeScreenParametersNotification),
                None,
            );
            let of_the_mac = NSWorkspace::sharedWorkspace().notificationCenter();
            for name in [
                NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
                NSWorkspaceActiveSpaceDidChangeNotification,
                NSWorkspaceScreensDidWakeNotification,
            ] {
                of_the_mac.addObserver_selector_name_object(&call, Call::method(), Some(name), None);
            }
            for name in locks() {
                // An app that is not in front would hear of it later.
                NSDistributedNotificationCenter::defaultCenter().addObserver_selector_name_object_suspensionBehavior(
                    &call,
                    Call::method(),
                    Some(name),
                    None,
                    NSNotificationSuspensionBehavior::DeliverImmediately,
                );
            }
            for value in values() {
                NSApplication::sharedApplication(marker).addObserver_forKeyPath_options_context(
                    &call,
                    value,
                    NSKeyValueObservingOptions::empty(),
                    null_mut(),
                );
            }
        }
        LookWatch { marker, call }
    }
}

impl Drop for LookWatch {
    fn drop(&mut self) {
        // SAFETY: it has been observing since it was made.
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver(&self.call);
            NSWorkspace::sharedWorkspace()
                .notificationCenter()
                .removeObserver(&self.call);
            NSDistributedNotificationCenter::defaultCenter().removeObserver(&self.call);
            for value in values() {
                NSApplication::sharedApplication(self.marker).removeObserver_forKeyPath(&self.call, value);
            }
        }
    }
}

/// Whether it is dark, and whether the app in front hides the Dock and the menu
/// bar.
fn values() -> [&'static NSString; 2] {
    [
        ns_string!("effectiveAppearance"),
        ns_string!("currentSystemPresentationOptions"),
    ]
}

/// What macOS tells of the lock.
fn locks() -> [&'static NSString; 2] {
    [
        ns_string!("com.apple.screenIsLocked"),
        ns_string!("com.apple.screenIsUnlocked"),
    ]
}

/// The view hears this of the pointer, on all that one sees of it.
pub fn track(view: &NSView, what: NSTrackingAreaOptions) {
    // SAFETY: a view takes these events, and it lives as long as its area.
    // Nothing goes with them.
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            view.bounds(),
            what | NSTrackingAreaOptions::InVisibleRect,
            Some(view),
            None,
        )
    };
    view.addTrackingArea(&area);
}

/// A [`PointerWatch`] hears the movements over this one too: an app gets none
/// over its windows that nobody asked for.
pub(super) fn hear_moves(view: &NSView) {
    type Tells = NSTrackingAreaOptions;
    track(
        view,
        Tells::MouseMoved | Tells::MouseEnteredAndExited | Tells::ActiveAlways,
    );
}

/// Hears each movement of the pointer, over any app.
pub(super) struct PointerWatch(Vec<Retained<AnyObject>>);

impl PointerWatch {
    /// `tell` hears whether Dardo itself moved it.
    pub fn new(tell: impl Fn(bool) + 'static) -> PointerWatch {
        let tell = Rc::new(move |event: &NSEvent| tell(is_posted(event.CGEvent().as_deref())));
        let moves = NSEventMask::MouseMoved
            | NSEventMask::LeftMouseDragged
            | NSEventMask::RightMouseDragged
            | NSEventMask::OtherMouseDragged;
        let of_others = {
            let tell = tell.clone();
            // SAFETY: AppKit gives an event that lives as long as the call.
            RcBlock::new(move |event: NonNull<NSEvent>| tell(unsafe { event.as_ref() }))
        };
        let of_ours = RcBlock::new(move |event: NonNull<NSEvent>| {
            // SAFETY: AppKit gives an event that lives as long as the call.
            tell(unsafe { event.as_ref() });
            event.as_ptr()
        });
        // The pointer goes out of a window of ours as fast as it wants.
        let here = moves | NSEventMask::MouseEntered | NSEventMask::MouseExited;
        let monitors = [
            NSEvent::addGlobalMonitorForEventsMatchingMask_handler(moves, &of_others),
            // SAFETY: the block gives the event back.
            unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(here, &of_ours) },
        ];
        PointerWatch(monitors.into_iter().flatten().collect())
    }
}

impl Drop for PointerWatch {
    fn drop(&mut self) {
        for monitor in &self.0 {
            // SAFETY: it is what AppKit gave for one.
            unsafe { NSEvent::removeMonitor(monitor) };
        }
    }
}
