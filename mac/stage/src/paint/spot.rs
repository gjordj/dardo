//! What can be pressed by the companion, and where.

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::CAShapeLayer;

use super::canvas::Canvas;
use super::outline::Outline;
use crate::colour::Colour;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Button {
    Stop,
    Yes,
    No,
    /// What would happen by itself.
    Cancel,
}

/// A button on the glass.
pub(crate) struct Spot {
    pub button: Button,
    pub area: Rect,
    /// Over all of it while the pointer is there. It has the colour of the
    /// words, so they stay as they are.
    pub veil: Retained<CAShapeLayer>,
}

impl Spot {
    pub fn new(canvas: Canvas, button: Button, area: Rect, round: f64, words: Colour) -> Spot {
        let round = Outline::new().rounded(area, round);
        let veil = canvas.fill(round.path(), words.faded(0.12));
        veil.setHidden(true);
        Spot { button, area, veil }
    }

    /// `on`: what the pointer is on.
    pub fn hover(&self, on: Option<Button>) {
        self.veil.setHidden(on != Some(self.button));
    }
}
