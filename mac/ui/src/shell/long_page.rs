//! A page that can be very long, on one plate that is as high as the window lets it be,
//! and what stays in sight under it.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::one_page::FLOOR;
use crate::draw::{Act, Floor, List, ROUND, Sheet, plate_of};
use crate::page::Page;

/// The plate is drawn so far inside of its view, for its edge.
const RIM: f64 = 2.0;
/// Over the first row of the plate, and under the last one.
const EDGE: f64 = 6.0;
/// Under the plate, and what is there when nothing stays in sight under it.
const NEAR: f64 = 4.0;
const FREE: f64 = 20.0;
const LAST: f64 = 8.0;
/// Its words are under those on the plate.
const UNDER: Floor = Floor {
    width: 0.0,
    top: 4.0,
    bottom: 4.0,
    edge: 0.0,
    ..FLOOR
};

define_class!(
    /// All of the page. Its places are counted from its top.
    // SAFETY: nothing else of what NSView does is changed.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    struct Ground;

    impl Ground {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

pub struct LongPage {
    ground: Retained<Ground>,
    plate: Retained<NSView>,
    list: List,
    under: Sheet,
    place: [f64; 3],
}

impl LongPage {
    /// `place`: how far its plate is from the left and from the top, and how wide.
    pub fn new(place: [f64; 3], act: &Act, mtm: MainThreadMarker) -> LongPage {
        let width = place[2];
        // SAFETY: `init` of an NSView.
        let ground: Retained<Ground> = unsafe { msg_send![Ground::alloc(mtm), init] };
        let list = List::new(FLOOR.pad, act, mtm);
        let plate = plate_of(RIM, ROUND, mtm);
        // Whatever it is now, the list keeps its distance to all sides of the plate.
        plate.setFrameSize(NSSize::new(width + 2.0 * RIM, 100.0));
        let inside = NSSize::new(width, 100.0 - 2.0 * (RIM + EDGE));
        list.view().setFrame(NSRect::new(NSPoint::new(RIM, RIM + EDGE), inside));
        list.view()
            .setAutoresizingMask(NSAutoresizingMaskOptions::ViewHeightSizable);
        plate.addSubview(list.view());
        plate.setAutoresizingMask(NSAutoresizingMaskOptions::ViewHeightSizable);
        let under = Sheet::new(Floor { width, ..UNDER }, act, mtm);
        // It stays at the lower edge.
        under
            .view()
            .setAutoresizingMask(NSAutoresizingMaskOptions::ViewMinYMargin);
        ground.addSubview(&plate);
        ground.addSubview(under.view());
        LongPage {
            ground,
            plate,
            list,
            under,
            place,
        }
    }

    pub fn view(&self) -> &NSView {
        &self.ground
    }

    /// `name`: what VoiceOver calls the long part.
    pub fn show(&self, name: &str, rows: Page, under: Page, is_news: bool) {
        let is_alone = under.0.is_empty();
        self.under.show(under, is_news);
        let high = if is_alone { 0.0 } else { self.under.height() };
        let free = if is_alone { FREE } else { NEAR + high + LAST };
        let all = self.ground.bounds().size.height;
        let [left, top, width] = self.place;
        let plate = NSRect::new(
            NSPoint::new(left - RIM, top - RIM),
            NSSize::new(width + 2.0 * RIM, all - top - free + 2.0 * RIM),
        );
        self.plate.setFrame(plate);
        let there = NSPoint::new(left, all - LAST - high);
        self.under.view().setFrame(NSRect::new(there, NSSize::new(width, high)));
        self.list.show(name, rows);
    }

    /// The keyboard goes from row to row. Whether one of them had it.
    pub fn step(&self, by: isize) -> bool {
        self.list.step(by)
    }
}
