//! How far something is that moves on a spring, or along a curve as Core
//! Animation counts them. All of them go from 0 to 1.

/// Its two places are the ones that `CAMediaTimingFunction` takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Curve([f64; 4]);

/// Away at once, and softly there.
pub(crate) const COMES: Curve = Curve([0.2, 0.8, 0.2, 1.0]);
/// Slowly away, and gone fast.
pub(crate) const GOES: Curve = Curve([0.5, 0.0, 0.9, 0.4]);
/// Softly away and softly there.
pub(crate) const MOVES: Curve = Curve([0.4, 0.0, 0.1, 1.0]);

impl Curve {
    /// `share`: of its time.
    pub fn at(self, share: f64) -> f64 {
        if share <= 0.0 || share >= 1.0 {
            return share.clamp(0.0, 1.0);
        }
        let Curve([x1, y1, x2, y2]) = self;
        let place = |by: f64, then: f64, way: f64| {
            let back = 1.0 - way;
            3.0 * by * way * back * back + 3.0 * then * way * way * back + way.powi(3)
        };
        // It only ever goes on, so its half tells on which side the place is.
        let (mut from, mut to) = (0.0, 1.0);
        for _ in 0..24 {
            let half = (from + to) / 2.0;
            if place(x1, x2, half) < share {
                from = half;
            } else {
                to = half;
            }
        }
        place(y1, y2, from)
    }
}

/// So many seconds after it was let go, with a mass of 1. It swings beyond 1
/// when `damping` is below twice the root of `stiffness`, as all of ours are.
pub(crate) fn spring(stiffness: f64, damping: f64, passed: f64) -> f64 {
    if passed <= 0.0 {
        return 0.0;
    }
    let slows = damping / 2.0;
    let swings = (stiffness - slows * slows).max(1e-9).sqrt();
    let (sin, cos) = (swings * passed).sin_cos();
    1.0 - (-slows * passed).exp() * (cos + slows / swings * sin)
}

/// How far it is that begins after `from` seconds and lasts so many.
pub(crate) fn part(passed: f64, from: f64, lasts: f64) -> f64 {
    ((passed - from) / lasts).clamp(0.0, 1.0)
}

/// So far on the way from one to the other.
pub(crate) fn mix(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_goes_from_one_end_to_the_other_and_never_back() {
        for curve in [COMES, GOES, MOVES] {
            assert_eq!([-1.0, 0.0, 1.0, 2.0].map(|share| curve.at(share)), [0.0, 0.0, 1.0, 1.0]);
            let way: Vec<f64> = (0..=100).map(|n| curve.at(f64::from(n) / 100.0)).collect();
            assert!(way.is_sorted(), "{curve:?}");
        }
        assert!(COMES.at(0.3) > 0.7 && GOES.at(0.3) < 0.1, "fast at first, and slowly");
    }

    #[test]
    fn a_spring_swings_a_little_and_rests() {
        assert_eq!((spring(62.0, 9.8, -1.0), spring(62.0, 9.8, 0.0)), (0.0, 0.0));
        let most = (0..200)
            .map(|n| spring(62.0, 9.8, f64::from(n) / 100.0))
            .fold(0.0, f64::max);
        assert!((1.02..1.12).contains(&most), "{most}");
        assert!((spring(62.0, 9.8, 4.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_part_begins_later_and_ends() {
        assert_eq!(
            [0.0, 0.5, 1.0, 1.5, 9.0].map(|passed| part(passed, 0.5, 1.0)),
            [0.0, 0.0, 0.5, 1.0, 1.0]
        );
        assert_eq!(mix(10.0, 20.0, 0.25), 12.5);
    }
}
