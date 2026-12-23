//! A light along the edge of the glass that runs out, back to the companion.

use std::time::Instant;

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CALayer, CAShapeLayer};

use super::burning::Burning;
use super::canvas::{Canvas, cut, shade};
use super::outline::Outline;
use super::place::rect;
use crate::geometry::{Size, moved};
use crate::mood::Mood;
use crate::theme::{Glow, WHITE};
use crate::wait::Wait;

/// How wide it is, and how far it lies inside of the edge.
const LIGHT: f64 = 1.75;
const INSET: f64 = 0.75;
pub(crate) struct Fuse {
    /// It shines beyond the glass.
    pub layer: Retained<CALayer>,
    ring: Retained<CAGradientLayer>,
    /// The part of it that is lit.
    lit: Retained<CAShapeLayer>,
    /// The companion is at its left, and there it ends.
    is_right: bool,
    burning: Burning,
}

impl Fuse {
    /// In the light of a mood.
    pub fn new(canvas: Canvas, mood: Mood, is_right: bool) -> Fuse {
        let colours = canvas.look.light(mood);
        let ring = canvas.gradient(Rect::default(), &colours[1..], (0.0, 0.5), (1.0, 0.5));
        let lit = canvas.stroke(Outline::new().path(), WHITE, LIGHT);
        cut(&ring, &lit);
        let layer = canvas.group();
        shade(&layer, Glow::new(colours[2], 6.0, 0.0));
        layer.addSublayer(&ring);
        Fuse {
            layer,
            ring,
            lit,
            is_right,
            burning: Burning::new(canvas),
        }
    }

    pub fn fit(&self, size: Size, round: f64) {
        let area = size.at(0.0, 0.0);
        self.ring.setFrame(rect(area.grown(LIGHT)));
        let way = moved(area.grown(-INSET), LIGHT, LIGHT);
        let way = Outline::new().around(way, round - INSET, self.is_right);
        self.lit.setPath(Some(way.path()));
    }

    /// It burns by itself until somebody holds it.
    pub fn show(&mut self, wait: &Wait, now: Instant) {
        if let Some(burn) = self.burning.next(wait, now) {
            burn.moves(&self.lit, "strokeStart", |lit| 0.5 - lit / 2.0);
            burn.moves(&self.lit, "strokeEnd", |lit| 0.5 + lit / 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::theme::Look;

    #[test]
    fn it_burns_from_both_ends_to_the_side_of_the_companion() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 2.0,
            still_at: None,
        };
        let start = Instant::now();
        let mut fuse = Fuse::new(canvas, Mood::Asking, true);
        let mut wait = Wait::new(Duration::from_secs(4), start);
        fuse.show(&wait, start);
        let rests = |fuse: &Fuse| (fuse.lit.strokeStart(), fuse.lit.strokeEnd());
        assert_eq!(rests(&fuse), (0.5, 0.5), "nothing is lit after it");
        let half = start + Duration::from_secs(2);
        wait.hold(true, half);
        fuse.show(&wait, half);
        assert_eq!(rests(&fuse), (0.25, 0.75));
    }
}
