//! The time that is left until it pays by itself: a light along the edge of the card that runs
//! out, back to its upper left corner.

use std::f64::consts::FRAC_PI_2;
use std::time::Instant;

use dardo_system::Point;
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CALayer, CAShapeLayer};

use super::{AREA, SIZE, inks};
use crate::geometry::{Size, moved};
use crate::layout::ROUND;
use crate::paint::burning::Burning;
use crate::paint::canvas::{Canvas, cut};
use crate::paint::outline::Outline;
use crate::theme::WHITE;
use crate::wait::Wait;

const WIDE: f64 = 2.5;
/// Its light begins and ends so far from the upper left corner of the card: along the edge it is
/// violet and then pink, and the arrow keeps the blue.
const LIGHT: [(f64, f64); 2] = [(-142.0, -100.0), (88.0, 114.0)];

pub(super) struct Burns {
    pub layer: Retained<CALayer>,
    /// The part of it that is lit.
    lit: Retained<CAShapeLayer>,
    burning: Burning,
}

impl Burns {
    pub fn new(canvas: Canvas) -> Burns {
        let around = AREA.grown(WIDE);
        let [from, to] = LIGHT.map(|(x, y)| ((WIDE + x) / around.w, (WIDE + y) / around.h));
        let light: Retained<CAGradientLayer> = canvas.gradient(around, &inks::cold(canvas.look), from, to);
        let lit = canvas.stroke(once_around().path(), WHITE, WIDE);
        cut(&light, &lit);
        let layer = light.into_super();
        layer.setHidden(true);
        Burns {
            layer,
            lit,
            burning: Burning::new(canvas),
        }
    }

    /// `None`: there is no time that runs. `seen`: how much of it one sees.
    pub fn show(&mut self, wait: Option<&Wait>, seen: f64, now: Instant) {
        self.layer.setHidden(wait.is_none());
        self.layer.setOpacity(seen as f32);
        if let Some(burn) = wait.and_then(|wait| self.burning.next(wait, now)) {
            burn.moves(&self.lit, "strokeEnd", |lit| lit);
        }
    }
}

/// Along the edge of the card: from its upper left corner to the right, and all the way back.
fn once_around() -> Outline {
    let area = moved(Size::new(SIZE.w, SIZE.h).at(0.0, 0.0), WIDE, WIDE);
    let inner = area.grown(-ROUND);
    let corners = [
        (inner.right(), inner.y),
        (inner.right(), inner.bottom()),
        (inner.x, inner.bottom()),
        (inner.x, inner.y),
    ];
    let start = Outline::new().start(Point::new(inner.x, area.y));
    let turns = corners.into_iter().zip([3.0, 0.0, 1.0, 2.0]);
    turns.fold(start, |line, ((x, y), quarter)| {
        line.arc(Point::new(x, y), ROUND, quarter * FRAC_PI_2, FRAC_PI_2)
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::paint::coloured;
    use crate::theme::Look;

    #[test]
    fn it_runs_out_towards_the_upper_left_corner() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: Some(Duration::ZERO),
        };
        let start = Instant::now();
        let wait = Wait::new(Duration::from_secs(3), start);
        // In the middle of its upper, right, lower and left edge.
        for (ms, lit) in [(0, [true; 4]), (1500, [true, true, false, false]), (3000, [false; 4])] {
            let mut burns = Burns::new(canvas);
            burns.show(Some(&wait), 1.0, start + Duration::from_millis(ms));
            let sheet = canvas.group();
            sheet.addSublayer(&burns.layer);
            let (pixels, wide) = coloured(&sheet, SIZE, 1.0);
            let at = |x: usize, y: usize| pixels[y * wide + x][3] > 60;
            assert_eq!([at(170, 0), at(339, 107), at(170, 213), at(0, 107)], lit, "after {ms}");
        }
    }

    #[test]
    fn there_is_none_when_it_waits_for_them() {
        let canvas = Canvas {
            look: Look::default(),
            scale: 1.0,
            still_at: None,
        };
        let mut burns = Burns::new(canvas);
        burns.show(None, 1.0, Instant::now());
        assert!(burns.layer.isHidden());
    }
}
