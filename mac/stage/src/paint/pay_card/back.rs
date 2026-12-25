//! Its other side: all of Dardo's light, the tick, and the word that it is paid. One sees it
//! only once the page says so.

use dardo_protocol::Payment;
use dardo_system::Point;
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CALayer, CAShapeLayer};

use super::echo::{self, Echo};
use super::front::{aside, edge, faint, rim, side};
use super::{AREA, ARROW, inks, written};
use crate::curve::along;
use crate::pace::{MOVES, mix, part};
use crate::paint::canvas::Canvas;
use crate::paint::outline::Outline;
use crate::paint::place::rect;
use crate::payment::Beat;
use crate::theme::WHITE;

/// From its short end over its corner to its long one, around where the arrow is on the front.
const TICK: [(f64, f64); 3] = [(-20.0, 1.5), (-6.5, 15.0), (20.5, -15.0)];
const WIDE: f64 = 9.5;
/// So many places on it are enough for its echo.
const PARTS: u32 = 48;

pub(super) struct Back {
    pub layer: Retained<CALayer>,
    echo: Echo,
    tick: Retained<CAShapeLayer>,
    gleam: Retained<CAGradientLayer>,
}

impl Back {
    pub fn new(canvas: Canvas, payment: &Payment, paid: &str) -> Back {
        let [short, corner, long] = TICK.map(|(x, y)| ARROW.moved(x, y));
        let way = Outline::new().start(short).line(corner).line(long);
        let places: Vec<Point> = (0..=PARTS)
            .filter_map(|part| along(&[short, corner, long], f64::from(part) / f64::from(PARTS)))
            .collect();
        let echo = Echo::new(canvas, &echo::around(&places, corner), &[WHITE; 2]);
        let tick = canvas.stroke(way.path(), WHITE, WIDE);
        let gleam = inks::gleam(canvas, true);
        let face = side(canvas);
        for light in inks::back(canvas) {
            face.addSublayer(&light);
        }
        face.addSublayer(&faint(canvas, [&echo]));
        face.addSublayer(&tick);
        face.addSublayer(&gleam);
        for words in written::back(canvas, payment, paid) {
            face.addSublayer(&words);
        }
        face.addSublayer(&rim(canvas, inks::back_rim()));
        let layer = canvas.group();
        layer.setFrame(rect(AREA));
        layer.addSublayer(&face);
        layer.addSublayer(&edge(canvas));
        Back {
            layer,
            echo,
            tick,
            gleam,
        }
    }

    pub fn show(&self, beat: &Beat, is_still: bool) {
        let paid = beat.paid.unwrap_or_default();
        // It is drawn when one sees where it goes.
        let drawn = if is_still {
            1.0
        } else {
            MOVES.at(part(paid, 0.34, 0.36))
        };
        self.tick.setHidden(drawn == 0.0);
        self.tick.setStrokeEnd(drawn);
        self.echo.show(|line| echo::white(line, paid, is_still));
        let crosses = MOVES.at(part(paid, 0.18, 1.1));
        self.gleam.setHidden(is_still);
        self.gleam.setPosition(aside(&self.gleam, mix(-420.0, 480.0, crosses)));
    }
}
