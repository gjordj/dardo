//! What is small in a corner, in a window of its own. It is in the way of nothing:
//! it goes while something else of Dardo is there, and does not come up under the
//! pointer. The clicks of the user end there, and those of the agent are for what
//! lies under it.

use std::rc::Rc;
use std::time::Instant;

use dardo_language::texts;
use dardo_system::{Display, Point, Rect};
use objc2_foundation::NSPoint;

use super::list::ROOM;
use super::panel::{Level, Setting, Window};
use super::single::Single;
use super::watching::hear_moves;
use crate::geometry::{Size, display_of};
use crate::layout::{corner, is_free};
use crate::life::Presence;
use crate::paint::point;
use crate::sheet::Sheet;
use crate::small::{Sight, Small};
use crate::touch::Touch;

/// What only the Mac knows of a display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Around {
    pub display: Display,
    /// The part of it without the Dock.
    pub free: Rect,
    pub sight: Sight,
}

/// All that it has to know of where it comes up.
pub(super) struct Place<'a> {
    pub setting: &'a Setting,
    pub touch: &'a Rc<dyn Fn(Touch)>,
    pub around: Around,
    /// Where the user has it. `None`: Dardo took it somewhere.
    pub pointer: Option<Point>,
    /// Where something else of Dardo is.
    pub taken: &'a [Rect],
}

#[derive(Default)]
pub(super) struct OnSmall {
    shown: Option<Shown>,
    is_there: bool,
    seen: Presence,
    /// Of the button on it, also when another line comes in its place.
    button: Presence,
    /// The pointer was where it is, also while one did not see it.
    is_pointed: bool,
}

struct Shown {
    says: String,
    count: Option<String>,
    opens: Touch,
    single: Single,
    window: Window,
    home: Display,
    /// Where one sees it.
    area: Rect,
}

impl OnSmall {
    /// `small`: what there is in the scene. Returns when it looks different the next
    /// time by itself.
    pub fn show(&mut self, small: Option<&Small>, place: &Place, now: Instant) -> Option<Instant> {
        let Around { display, free, .. } = place.around;
        let (shown, _before) = match (self.shown.take(), small) {
            // That one goes when the new one is there.
            (before, Some(small)) if !before.as_ref().is_some_and(|shown| shown.is_of(small, display, free)) => {
                if before.as_ref().is_none_or(|before| before.home != display) {
                    *self = OnSmall::default();
                }
                (Shown::new(place, small), before)
            }
            (Some(shown), _) => (shown, None),
            (None, _) => return None,
        };
        let shown = self.shown.insert(shown);
        if let Some(small) = small {
            shown.single.show(small, now);
        }
        self.is_pointed = place.pointer.is_some_and(|pointer| shown.area.contains(pointer));
        let has_room = is_free(shown.area, place.taken) && (self.is_there || !self.is_pointed);
        self.is_there = small.is_some() && has_room;
        self.seen.be_for(place.setting.look, self.is_there, now);
        shown.window.fade(self.seen.opacity(now));
        shown.window.show();
        let changes = self.seen.changes(now);
        if small.is_none() && changes.is_none() {
            self.clear();
        }
        changes
    }

    pub fn clear(&mut self) {
        *self = OnSmall::default();
    }

    /// The display that it is on, also while one does not see it because something
    /// else is there.
    pub fn home(&self) -> Option<Display> {
        self.shown.as_ref().map(|shown| shown.home)
    }

    pub fn is_at(&self, place: Point) -> bool {
        self.is_there && self.shown.as_ref().is_some_and(|shown| shown.area.contains(place))
    }

    /// Whether it is another now that the pointer is there: that has come to it, or
    /// gone from it, or is on another display.
    pub fn feels(&self, pointer: Point, displays: &[Display]) -> bool {
        self.shown.as_ref().is_some_and(|shown| {
            let is_pointed = shown.area.contains(pointer);
            is_pointed != self.is_pointed || display_of(pointer, displays) != Some(shown.home)
        })
    }

    /// `pointer`: where the user has it. `None`: Dardo took it there, and its clicks
    /// are for the apps. Returns when it looks different the next time by itself.
    pub fn hover(&mut self, pointer: Option<Point>, setting: &Setting, now: Instant) -> Option<Instant> {
        let is_on = pointer.is_some_and(|place| self.is_at(place));
        let shown = self.shown.as_ref()?;
        shown.window.take_clicks(is_on);
        shown.single.follow(is_on, &mut self.button, setting.look, now)
    }
}

impl Shown {
    fn new(place: &Place, small: &Small) -> Shown {
        let (setting, Around { display, free, .. }) = (place.setting, place.around);
        let canvas = setting.canvas(display);
        let words = &texts(setting.shown_in).list;
        let single = Single::new(setting.marker, canvas, small, words, place.touch.clone());
        let plate = &single.plate;
        if setting.look.is_glass() {
            plate.blur(setting.marker);
        }
        hear_moves(&plate.view);
        let area = corner(plate.size, free);
        let window = area.grown(ROOM);
        let sheet = Sheet::new(setting.marker, Size::new(window.w, window.h));
        let around = plate.around(canvas);
        around.layer.setPosition(point(Point::new(ROOM, ROOM)));
        sheet.show(&around.layer);
        plate.view.setFrameOrigin(NSPoint::new(ROOM, ROOM));
        sheet.addSubview(&plate.view);
        Shown {
            says: small.says.to_owned(),
            count: small.count.clone(),
            opens: small.opens.clone(),
            // Every card lies over it.
            window: Window::new(setting, Level::Drawings, &sheet, window, None),
            single,
            home: display,
            area,
        }
    }

    fn is_of(&self, small: &Small, display: Display, free: Rect) -> bool {
        let same = (&*self.says, &self.count, &self.opens) == (small.says, &small.count, &small.opens);
        same && self.home == display && self.area == corner(self.single.plate.size, free)
    }
}
