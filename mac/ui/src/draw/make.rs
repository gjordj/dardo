//! A view for each kind of control, before it shows anything.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::NSSize;

use super::button::Button;
use super::drawn::Drawn;
use super::faces::{Face, HEIGHT};
use super::look::PALE;
use super::menu::Menu;
use super::stepper::Stepper;
use super::target::Target;
use super::ways::Ways;
use super::well::{Ground, Well};
use super::{field, signs};
use crate::page::{Kind, Look, Sign};

/// The dart where the user meets it.
pub const DART: f64 = 56.0;
/// Over and under it.
const LIFT: f64 = 6.0;
/// Of a field with words before it, and of whatever else could have the line.
const FIELD: f64 = 240.0;
/// Of one to look for something, how large the sign in it is, and where its words
/// begin after that.
const SEARCH: f64 = 150.0;
const FIND: f64 = 15.0;
const FOUND: f64 = 31.0;

/// `room`: what there is of the line, when nothing else is on it.
pub fn make(kind: &Kind, room: Option<f64>, target: &Retained<Target>, mtm: MainThreadMarker) -> Retained<NSView> {
    let button = |face: Face| Button::new(face, target, mtm).into_super().into_super().into_super();
    match kind {
        Kind::Button { look, .. } => button(match look {
            Look::Plain => Face::Plain,
            Look::Primary => Face::Primary,
        }),
        Kind::Switch { .. } => button(Face::Switch),
        Kind::Field { finds: true, .. } => {
            let field = field::make(ProtocolObject::from_ref(&**target), mtm);
            let find = Drawn::new(NSSize::new(FIND, FIND), 0.0, mtm);
            find.show(Box::new(|area| signs::draw(Sign::Find, area, FIND, PALE)));
            // The name of the field says it.
            find.setAccessibilityElement(false);
            let well = Well::new(Ground::Button, mtm);
            well.hold(&field, [FOUND, 10.0], HEIGHT);
            well.begin_with(&find, 10.0);
            well.widthAnchor().constraintEqualToConstant(SEARCH).setActive(true);
            well.into_super()
        }
        Kind::Field { .. } => {
            let field = field::make(ProtocolObject::from_ref(&**target), mtm);
            let well = Well::new(Ground::Well, mtm);
            well.hold(&field, [14.0, 14.0], HEIGHT + 2.0);
            if room.is_none() {
                well.widthAnchor().constraintEqualToConstant(FIELD).setActive(true);
            }
            well.into_super()
        }
        Kind::Choice { .. } => {
            let menu = Menu::new(target, mtm);
            menu.into_super().into_super().into_super().into_super()
        }
        Kind::Ways { ways, .. } => Ways::new(ways.len(), room.unwrap_or(FIELD), target, mtm).into_super(),
        Kind::Seconds { seconds, .. } => Stepper::new(*seconds, target, mtm).into_super().into_super(),
        Kind::Dart => dart(NSSize::new(DART, DART + 2.0 * LIFT), mtm).into_super(),
        Kind::Phrase(phrase) => {
            let made = Button::new(Face::Phrase, target, mtm);
            if phrase.is_only_read() {
                made.is_only_read();
            }
            made.into_super().into_super().into_super()
        }
    }
}

/// With room for its light around it.
pub fn dart(size: NSSize, mtm: MainThreadMarker) -> Retained<Drawn> {
    Drawn::new(size, 0.4 * size.width, mtm)
}
