//! Dardo's own arrow, engraved in the card: amber while it asks, blue while it pays, and grey
//! when nothing comes of it.

use dardo_system::Point;
use objc2::rc::Retained;
use objc2_quartz_core::{CALayer, CAShapeLayer};

use super::{ARROW, inks};
use crate::brand::{DEEP, LIGHT, OFF, WAITS};
use crate::colour::Colour;
use crate::dart::{self, MIDDLE, SIDE, dart, needle};
use crate::geometry::Size;
use crate::paint::canvas::{Canvas, cut};
use crate::paint::outline::Outline;
use crate::paint::place::{grown, laid, point, rect};
use crate::theme::WHITE;

/// How large its square is.
const LARGE: f64 = 60.0;
/// The light goes from here to there, in shares of that.
const FROM: f64 = 2.8 / SIDE;
const TO: f64 = 23.8 / SIDE;
/// The blue grows out of its tip, until it reaches so far beyond its tail.
const TIP: f64 = 0.04;
const REACH: f64 = 1.18;

/// Places all along it, as it lies on the card.
pub(super) fn places() -> Vec<Point> {
    let place = |at: Point| {
        let [x, y] = [at.x - MIDDLE.x, at.y - MIDDLE.y].map(|by| by * LARGE / SIDE);
        ARROW.moved(x, y)
    };
    dart::places().into_iter().map(place).collect()
}

pub(super) struct Arrow {
    pub layer: Retained<CALayer>,
    cold: Retained<CALayer>,
    /// As far as the blue has grown.
    grows: Retained<CAShapeLayer>,
    off: Retained<CALayer>,
}

impl Arrow {
    pub fn new(canvas: Canvas) -> Arrow {
        let area = Size::new(LARGE, LARGE).at(0.0, 0.0);
        let shape = laid(&dart(), MIDDLE, area.center(), 0.0, LARGE / SIDE);
        let lit = |colours: [u32; 5]| {
            let light = canvas.gradient(area, &colours.map(Colour::hex), (FROM, FROM), (TO, TO));
            cut(&light, &canvas.fill(&shape, WHITE));
            light.into_super()
        };
        let [warm, light, off] = match canvas.look.is_dark {
            true => [WAITS, LIGHT, OFF],
            false => [inks::WAITS_ON_LIGHT, DEEP, inks::OFF_ON_LIGHT],
        }
        .map(lit);
        let cold = canvas.group();
        cold.setFrame(rect(area));
        cold.addSublayer(&light);
        let reach = Size::new(2.0 * REACH * LARGE, 2.0 * REACH * LARGE);
        let circle = Outline::new().oval(reach.around(Default::default()));
        let grows = canvas.fill(circle.path(), WHITE);
        grows.setPosition(point(area.center().moved((TIP - 0.5) * LARGE, (TIP - 0.5) * LARGE)));
        cut(&cold, &grows);

        let layer = canvas.group();
        layer.setFrame(rect(Size::new(LARGE, LARGE).around(ARROW)));
        let needle = laid(&needle(), MIDDLE, area.center(), 0.0, LARGE / SIDE);
        for part in [&warm, &cold, &off] {
            layer.addSublayer(part);
        }
        layer.addSublayer(&canvas.fill(&needle, WHITE));
        Arrow {
            layer,
            cold,
            grows,
            off,
        }
    }

    /// `blue`, `grey`: how far it is that. `sways`: so far from its place, along its own way.
    pub fn show(&self, blue: f64, grey: f64, sways: f64) {
        // No colour is between the two: half way it would be a muddy green.
        self.cold.setHidden(blue == 0.0);
        self.grows.setAffineTransform(grown(blue));
        self.off.setOpacity(grey as f32);
        self.layer.setPosition(point(ARROW.moved(sways, sways)));
    }
}
