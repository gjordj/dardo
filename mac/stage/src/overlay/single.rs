//! One line of a list, on the glass that the cards are made of: what is small in a
//! corner while its card is not there. A click on it opens that.

use std::rc::Rc;
use std::time::Instant;

use dardo_language::Texts;
use dardo_system::Point;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSAccessibility;
use objc2_foundation::NSString;
use objc2_quartz_core::CALayer;

use super::button::Button;
use super::buttons::Buttons;
#[cfg(any(test, feature = "testing"))]
use super::pictured::{pictured, windowed};
use super::plate::Plate;
use crate::announcer::said;
use crate::geometry::{Size, side};
use crate::lettering::BODY;
use crate::life::Presence;
use crate::paint::{Canvas, Entry, Style, Words, is_from_right, rect, row};
use crate::sheet::Sheet;
use crate::small::Small;
use crate::theme::Look;
use crate::touch::Touch;

/// Over the line, and under it.
const ABOVE: f64 = 6.0;
const HIGH: f64 = BODY.pitch + 2.0 * ABOVE;
/// Before the sign, and after what is paler.
const BEFORE: f64 = 10.5;
const AFTER: f64 = 16.0;
/// From the words to what is paler.
const BETWEEN: f64 = 9.0;
/// After words that are alone: there the button has its place.
const ALONE: f64 = 30.0;
/// The sign and the words are never wider.
const WIDEST: f64 = 240.0;
/// The button that hides it. It has the same middle as the round end.
const CROSS: f64 = 18.0;

pub(crate) struct Single {
    pub plate: Plate,
    entry: Entry,
    /// What is paler. The button takes its place.
    count: Option<Retained<Sheet>>,
    buttons: Buttons,
}

impl Single {
    /// `words`: for what its buttons do. `tell` hears what the user does with it.
    pub fn new(
        main: MainThreadMarker,
        canvas: Canvas,
        small: &Small,
        words: &Texts,
        tell: Rc<dyn Fn(Touch)>,
    ) -> Single {
        let Texts {
            list: words,
            spoken,
            writing,
            ..
        } = words;
        let large = canvas.zoomed();
        let is_from_right = is_from_right(small.says);
        let mut entry = Entry::new(large, small.says, WIDEST, 1, is_from_right);
        entry.narrow(entry.narrowest().ceil());
        let count = small.count.as_deref().map(|count| {
            let pale = Words::new(count, Style::Body, large.look.pale());
            row(large, &pale, pale.line(WIDEST).w, is_from_right)
        });
        let after = count.as_ref().map_or(ALONE, |(_, size)| BETWEEN + size.w + AFTER);
        let size = Size::new((BEFORE + entry.size.w + after).ceil(), HIGH);
        let on = Sheet::new(main, size);
        let put = |layer: &CALayer, its: Size, x: f64| {
            let sheet = Sheet::new(main, its);
            let area = side(its.at(x, ABOVE), size.w, is_from_right);
            sheet.setFrame(rect(large.sharp(area)));
            sheet.show(layer);
            on.addSubview(&sheet);
            sheet
        };
        put(&entry.layer, entry.size, BEFORE);
        let count = count.map(|(layer, its)| put(&layer, its, size.w - AFTER - its.w));

        // All of it is one button, with the one that hides it on that.
        let (opens, hides) = (small.opens.clone(), tell.clone());
        let open = Button::unseen(main, large, size, words.open, move |_| tell(opens.clone()));
        let says = [Some(said(small.part, small.says, spoken)), small.count.clone()];
        let says: Vec<String> = says.into_iter().flatten().collect();
        open.setAccessibilityLabel(Some(&NSString::from_str(&writing.commas(&says))));
        open.setFrame(rect(size.at(0.0, 0.0)));
        on.addSubview(&open);
        let hide = Button::new(main, large, CROSS, words.hide, move |_| hides(Touch::HideSmall));
        hide.show("xmark");
        let cross = Size::new(CROSS, CROSS).around(Point::new(size.w - HIGH / 2.0, HIGH / 2.0));
        hide.setFrame(rect(large.sharp(side(cross, size.w, is_from_right))));
        on.addSubview(&hide);

        let plate = Plate::new(main, canvas, &on, HIGH / 2.0);
        plate.say(words.title);
        Single {
            plate,
            entry,
            count,
            buttons: Buttons::new(vec![hide]),
        }
    }

    /// How far it is.
    pub fn show(&mut self, small: &Small, now: Instant) {
        self.entry.show(small.part, None, now);
        self.entry.run(small.is_going_on);
    }

    /// `is_on`: the user has the pointer on it. `there`: how its button was, also on
    /// the one before this one. Returns when it looks different the next time by
    /// itself.
    pub fn follow(&self, is_on: bool, there: &mut Presence, look: Look, now: Instant) -> Option<Instant> {
        let changes = self.buttons.follow(is_on, there, look, now);
        self.cover(there.opacity(now));
        changes
    }

    /// So much of the button is in the place of what is paler.
    fn cover(&self, share: f64) {
        if let Some(count) = &self.count {
            count.setAlphaValue(1.0 - share);
        }
    }

    /// For a picture: as when the pointer is on it.
    #[cfg(any(test, feature = "testing"))]
    pub fn point(&self) {
        self.buttons.show(1.0);
        self.cover(1.0);
    }

    /// For a picture: a layer that shows it.
    #[cfg(any(test, feature = "testing"))]
    pub fn picture(&self, main: MainThreadMarker, canvas: Canvas) -> Retained<CALayer> {
        let _window = windowed(main, &self.plate.view, self.plate.size);
        pictured(&self.plate.view, canvas)
    }
}
