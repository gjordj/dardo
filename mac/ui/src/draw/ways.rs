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
use super::mirror::{right, seen};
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
                Some(Arrow::Down(by)) => self.step(by.into()),
                Some(Arrow::Across(by)) => self.step((by * right(self)).into()),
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
        for place in 0..many {
            let way = Button::new(Face::Way, target, mtm);
            way.setTag(place as isize);
            ways.addSubview(&way);
        }
        ways
    }

    pub fn show(&self, ways: &[(Sign, String)], chosen: Option<usize>) {
        let all = self.all();
        for (place, (way, (sign, words))) in all.iter().zip(ways).enumerate() {
            way.show(On {
                words: words.clone(),
                sign: Some(*sign),
                ..On::default()
            });
            way.setAccessibilityLabel(Some(&NSString::from_str(words)));
            way.turn(chosen == Some(place));
        }
        self.place();
    }

    /// The first one stands where one begins to read.
    pub fn place(&self) {
        let (width, all) = (*self.ivars(), self.all());
        let needs: Vec<f64> = all.iter().map(|way| way.intrinsicContentSize().width).collect();
        for (way, [from, wide]) in all.iter().zip(shared(width, &needs)) {
            way.setFrame(seen(self, width, area(from, 0.0, wide, HEIGHT + 2.0 * LIFT)));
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

/// Where each begins, and how wide it is. All are as wide, unless one needs more than that:
/// then each has what it needs, and as much of the rest as the others.
fn shared(width: f64, needs: &[f64]) -> Vec<[f64; 2]> {
    let many = needs.len() as f64;
    let each = width / many;
    let rest = (width - needs.iter().sum::<f64>()) / many;
    let is_even = needs.iter().all(|needs| *needs <= each);
    let wide = |needs: &f64| if is_even { each } else { needs + rest };
    let ends = needs.iter().scan(0.0, |end, needs| {
        *end += wide(needs);
        Some(*end)
    });
    ends.zip(needs)
        .map(|(end, needs)| [end - wide(needs), wide(needs)])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_with_long_words_has_more_room_than_the_others() {
        assert_eq!(
            shared(300.0, &[80.0, 100.0, 60.0]),
            [[0.0, 100.0], [100.0, 100.0], [200.0, 100.0]]
        );
        assert_eq!(
            shared(300.0, &[150.0, 70.0, 50.0]),
            [[0.0, 160.0], [160.0, 80.0], [240.0, 60.0]]
        );
    }
}
