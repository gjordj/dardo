//! The echo of a shape: lines around it, each a step farther out, that light up one after the
//! other. They are engraved in the card.

use std::f64::consts::TAU;

use dardo_system::Point;
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CAShapeLayer};

use super::{AREA, GLEAMS};
use crate::colour::Colour;
use crate::pace::part;
use crate::paint::canvas::{Canvas, cut};
use crate::paint::outline::Outline;
use crate::paint::place::rect;
use crate::payment::Beat;
use crate::theme::WHITE;

/// How many lines there are, and how far it is from one to the next.
const LINES: u32 = 30;
const APART: f64 = 9.5;

/// So many places are on each of them.
const PLACES: u32 = 180;

pub(super) type Around = Vec<Outline>;

/// The lines around a shape: all of one is as far from it. `shape`: places all along it, close
/// together, and none of it lies between another part and its `middle`.
pub(super) fn around(shape: &[Point], middle: Point) -> Around {
    let ways: Vec<(f64, f64)> = (0..PLACES)
        .map(|n| (TAU * f64::from(n) / f64::from(PLACES)).sin_cos())
        .collect();
    let line = |n: u32| {
        let out = APART * f64::from(n);
        // On its way out from the middle one leaves the circles around them at the last of all.
        let last = |&(sin, cos): &(f64, f64)| {
            let leaves = shape.iter().filter_map(|place| {
                let (x, y) = (place.x - middle.x, place.y - middle.y);
                let aside = x * sin - y * cos;
                let half = (out * out - aside * aside).max(0.0).sqrt();
                (aside.abs() <= out).then_some(x * cos + y * sin + half)
            });
            let far = leaves.fold(0.0, f64::max);
            middle.moved(far * cos, far * sin)
        };
        let mut places = ways.iter().map(last);
        let start = Outline::new().start(places.next().unwrap_or(middle));
        places.fold(start, Outline::line).close()
    };
    (1..=LINES).map(line).collect()
}

/// In one light, across all of the card.
pub(super) struct Echo {
    pub layer: Retained<CAGradientLayer>,
    lines: Vec<Retained<CAShapeLayer>>,
}

impl Echo {
    pub fn new(canvas: Canvas, around: &Around, colours: &[Colour]) -> Echo {
        let layer = canvas.gradient(AREA, colours, GLEAMS, (1.0, 1.0));
        let shape = canvas.group();
        shape.setFrame(rect(AREA));
        let lines = around.iter().map(|way| {
            let line = canvas.stroke(way.path(), WHITE, 1.0);
            shape.addSublayer(&line);
            line
        });
        let lines = lines.collect();
        cut(&layer, &shape);
        Echo { layer, lines }
    }

    /// `lit`: how much of a line one sees, by its place from the middle.
    pub fn show(&self, lit: impl Fn(f64) -> f64) {
        for (line, place) in self.lines.iter().zip(0..LINES) {
            line.setOpacity(lit(f64::from(place)) as f32);
        }
    }
}

/// How far a wave has lit a line: `at` is the line that it has reached, and `long` how many it
/// leaves lit behind it.
fn wave(line: f64, at: f64, long: f64) -> f64 {
    if line <= at {
        ((line - at) / long).exp()
    } else {
        (-((line - at) / 0.8).powi(2)).exp()
    }
}

/// The farther out, the fainter.
fn far(line: f64) -> f64 {
    1.0 - 0.62 * line / f64::from(LINES)
}

/// How far a line has turned from amber to blue: one after the other.
fn turned(line: f64, blue: f64) -> f64 {
    part(blue, 0.55 * line / f64::from(LINES), 0.45)
}

/// While it waits for them: a wave goes out slowly, again and again. `blue`: how far all of it
/// has turned. `rests`: how far it has come to stand still.
pub(super) fn amber(line: f64, beat: &Beat, blue: f64, rests: f64) -> f64 {
    let on = 1.0 - beat.off.map_or(0.0, |off| part(off, 0.0, 0.35));
    let waves = wave(line, beat.up % 2.6 * 11.0, 5.5);
    let lit = waves + (0.5 - waves) * rests;
    (1.0 - turned(line, blue)) * far(line) * (0.2 * (0.5 + 0.5 * on) + 0.8 * on * lit)
}

/// While it counts down, and faster while it pays. Between the two all of it is lit.
pub(super) fn blue(line: f64, beat: &Beat, blue: f64, counts: bool, rests: f64) -> f64 {
    let turned = turned(line, blue);
    let on = 1.0 - beat.off.map_or(0.0, |off| part(off, 0.0, 0.35));
    let waves = match beat.pays {
        Some(pays) => wave(line, pays % 0.75 * 34.0, 7.0),
        None if counts => wave(line, beat.up % 1.0 * 24.0, 5.0),
        None => 0.7 * turned,
    };
    let lit = waves + (0.6 - waves) * rests;
    turned * far(line) * (0.16 + 0.84 * on * lit)
}

/// Around the tick: once, and then it rests.
pub(super) fn white(line: f64, paid: f64, is_still: bool) -> f64 {
    let lit = if is_still || paid < 0.4 {
        0.0
    } else {
        wave(line, (paid - 0.4) * 26.0, 5.0)
    };
    far(line) * (0.2 + 0.7 * lit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::holds;

    #[test]
    fn all_of_a_line_is_as_far_from_the_shape() {
        let corner = Point::new(0.0, 20.0);
        let shape: Vec<Point> = (0..=20)
            .flat_map(|n| [-1.0, 1.0].map(|side| corner.moved(side * f64::from(n), -f64::from(n))))
            .collect();
        let lines = around(&shape, corner);
        assert_eq!(lines.len(), 30);
        for (n, line) in lines.iter().enumerate() {
            let out = 9.5 * (n + 1) as f64;
            // Below its corner, beside its ends, and all around.
            for (x, y, to_x, to_y) in [(0.0, 20.0, 0.0, 1.0), (20.0, 0.0, 0.6, -0.8), (-20.0, 0.0, -1.0, 0.0)] {
                let at = |far: f64| Point::new(x + to_x * far, y + to_y * far);
                assert!(
                    holds(line.path(), at(out - 0.3)) && !holds(line.path(), at(out + 0.3)),
                    "{n}: {x},{y}"
                );
            }
        }
    }

    #[test]
    fn amber_goes_and_blue_comes_line_by_line() {
        let beat = Beat::default();
        for line in [0.0, 14.0, 29.0] {
            assert!(amber(line, &beat, 0.0, 1.0) > 0.0 && amber(line, &beat, 1.0, 1.0) == 0.0);
            assert!(blue(line, &beat, 0.0, false, 0.0) == 0.0 && blue(line, &beat, 1.0, false, 0.0) > 0.2);
        }
        let half = |line| blue(line, &beat, 0.45, false, 0.0);
        assert!(half(0.0) > 0.5 && half(29.0) == 0.0, "from the arrow outwards");
    }

    #[test]
    fn a_wave_goes_out() {
        let brightest = |up: f64| {
            let beat = Beat { up, ..Beat::default() };
            let lit = |line: &u32| amber(f64::from(*line), &beat, 0.0, 0.0);
            (0..LINES).max_by(|a, b| lit(a).total_cmp(&lit(b))).unwrap()
        };
        assert_eq!([0.2, 1.0, 1.6].map(brightest), [2, 11, 17]);
    }
}
