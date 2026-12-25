//! A few ways side by side in one well. The keyboard goes from one to the next with the
//! arrows.

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityRadioGroupRole, NSEvent, NSView};
use objc2_foundation::{NSRect, NSSize, NSString};

use super::arrows::{Arrow, arrow};
use super::button::{Button, has_keyboard};
use super::faces::{Face, On};
use super::look::{Theme, WELL};
use super::plates::edged;
use super::shapes::{area, capsule, fill};
use super::target::Target;
use crate::page::Sign;

/// Of the well, and the room over it and under it.
const HEIGHT: f64 = 34.0;
const LIFT: f64 = 3.0;

define_class!(
    // SAFETY: a view that draws itself under the buttons in it, and leaves to the
    // original the keys that it does not know.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = f64]
    pub struct Ways;

    impl Ways {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            let well = area(0.0, LIFT, *self.ivars(), HEIGHT);
            fill(&capsule(well), WELL);
            if Theme::of(self).is_strong {
                edged(well, capsule);
            }
        }

        #[unsafe(method(intrinsicContentSize))]
        fn size(&self) -> NSSize {
            NSSize::new(*self.ivars(), HEIGHT + 2.0 * LIFT)
        }

        /// One of the buttons has the keyboard, and does not know the key.
        #[unsafe(method(keyDown:))]
        fn key_goes_down(&self, event: &NSEvent) {
            match arrow(event) {
                Some(Arrow::Across(by) | Arrow::Down(by)) => self.step(by.into()),
                // SAFETY: with what it was called with.
                None => unsafe { msg_send![super(self), keyDown: event] },
            }
        }
    }
);

impl Ways {
    pub fn new(many: usize, width: f64, target: &Target, mtm: MainThreadMarker) -> Retained<Ways> {
        let ways = Ways::alloc(mtm).set_ivars(width);
        // SAFETY: `init` of an NSView.
        let ways: Retained<Ways> = unsafe { msg_send![super(ways), init] };
        ways.setAccessibilityElement(true);
        // SAFETY: a constant of AppKit.
        ways.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioGroupRole }));
        let each = width / many as f64;
        for place in 0..many {
            let way = Button::new(Face::Way, target, mtm);
            way.setTag(place as isize);
            way.setFrame(area(place as f64 * each, 0.0, each, HEIGHT + 2.0 * LIFT));
            ways.addSubview(&way);
        }
        ways
    }

    pub fn show(&self, ways: &[(Sign, String)], chosen: Option<usize>) {
        for (place, (way, (sign, words))) in self.all().iter().zip(ways).enumerate() {
            way.show(On {
                words: words.clone(),
                sign: Some(*sign),
                ..On::default()
            });
            way.setAccessibilityLabel(Some(&NSString::from_str(words)));
            way.turn(chosen == Some(place));
        }
    }

    fn all(&self) -> Vec<Retained<Button>> {
        let inside = self.subviews();
        inside.iter().filter_map(|view| view.downcast().ok()).collect()
    }

    /// The one that the keyboard goes to holds from then on.
    fn step(&self, by: isize) {
        let all = self.all();
        let now = all.iter().position(|way| has_keyboard(way));
        let next = now.and_then(|now| now.checked_add_signed(by));
        if let (Some(next), Some(window)) = (next.and_then(|next| all.get(next)), self.window()) {
            window.makeFirstResponder(Some(next));
            // SAFETY: a button asks nothing of who presses it.
            unsafe { next.performClick(None) };
        }
    }
}
