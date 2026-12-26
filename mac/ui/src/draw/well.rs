//! A capsule that one writes in, and the light around it for as long as one
//! does.

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSLayoutConstraint, NSView};
use objc2_foundation::{NSEdgeInsets, NSRect};

use super::drawn::around;
use super::look::{INK, LINE, PRESSED, Theme, WELL, lit};
use super::shapes::{capsule, fill, glowing, rim, within};

/// Around the capsule, for its light.
const GLOW: f64 = 6.0;

/// What one writes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    /// Deeper than what is around it, and with an edge.
    Well,
    /// As a button, among which it stands.
    Button,
}

pub struct Ivars {
    ground: Ground,
    is_lit: Cell<bool>,
}

define_class!(
    // SAFETY: a view that draws itself under what is in it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Well;

    impl Well {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            let area = within(self.bounds(), GLOW);
            let shape = capsule(area);
            let is_strong = Theme::of(self).is_strong;
            let Ivars { ground, is_lit } = self.ivars();
            let (shade, line) = match ground {
                _ if is_strong => (WELL, Some(INK)),
                Ground::Well => (WELL, Some(LINE)),
                Ground::Button => (PRESSED[0], None),
            };
            if is_lit.get() {
                glowing(lit()[1].faded(0.55), GLOW, 0.0, || rim(area, capsule, &lit(), 0.0, 1.5));
                return fill(&shape, shade);
            }
            fill(&shape, shade);
            if let Some(line) = line {
                rim(area, capsule, &[line, line], 0.0, 1.0);
            }
        }

        #[unsafe(method(alignmentRectInsets))]
        fn insets(&self) -> NSEdgeInsets {
            around(GLOW)
        }
    }
);

impl Well {
    pub fn new(ground: Ground, mtm: MainThreadMarker) -> Retained<Well> {
        let is_lit = Cell::new(false);
        let well = Well::alloc(mtm).set_ivars(Ivars { ground, is_lit });
        // SAFETY: `init` of an NSView.
        unsafe { msg_send![super(well), init] }
    }

    /// It holds this, so far from its ends and in the middle of its height.
    pub fn hold(&self, view: &NSView, [left, right]: [f64; 2], height: f64) {
        self.addSubview(view);
        view.setTranslatesAutoresizingMaskIntoConstraints(false);
        let constraints = [
            view.leadingAnchor()
                .constraintEqualToAnchor_constant(&self.leadingAnchor(), left),
            view.trailingAnchor()
                .constraintEqualToAnchor_constant(&self.trailingAnchor(), -right),
            view.centerYAnchor().constraintEqualToAnchor(&self.centerYAnchor()),
            self.heightAnchor().constraintEqualToConstant(height),
        ];
        constraints.iter().for_each(|constraint| constraint.setActive(true));
    }

    /// And this too, so far from its beginning.
    pub fn begin_with(&self, view: &NSView, left: f64) {
        self.addSubview(view);
        view.setTranslatesAutoresizingMaskIntoConstraints(false);
        let begins = view.leadingAnchor();
        let begins = begins.constraintEqualToAnchor_constant(&self.leadingAnchor(), left);
        begins.setActive(true);
        let middle = view.centerYAnchor();
        middle.constraintEqualToAnchor(&self.centerYAnchor()).setActive(true);
    }

    /// One reads what is in it from another side now. AppKit looks at that when a constraint
    /// begins to hold, and never again.
    pub fn place(&self) {
        let all = self.constraints();
        NSLayoutConstraint::deactivateConstraints(&all);
        NSLayoutConstraint::activateConstraints(&all);
    }

    pub fn light(&self, is_lit: bool) {
        self.ivars().is_lit.set(is_lit);
        self.setNeedsDisplay(true);
    }
}
