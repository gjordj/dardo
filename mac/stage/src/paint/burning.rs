//! What goes with the time that runs out, such as a light that gets shorter.

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSNumber, NSObjectNSKeyValueCoding, NSString};
use objc2_quartz_core::{CAKeyframeAnimation, CALayer, CAMediaTiming, kCAAnimationDiscrete};

use super::canvas::Canvas;
use crate::wait::Wait;

/// Without motion it goes in steps, and stands still between them.
const STEP: Duration = Duration::from_secs(1);

/// Knows when it has to be told anew. The system moves the rest by itself.
pub(crate) struct Burning {
    canvas: Canvas,
    /// Whether its time stood still when it was last told.
    is_held: Option<bool>,
}

/// From now until its end.
pub(crate) struct Burn {
    /// How much is lit when: shares of the time that is left, and of all of it.
    steps: Vec<(f64, f64)>,
    left: Duration,
    is_still: bool,
    in_steps: bool,
}

impl Burning {
    pub fn new(canvas: Canvas) -> Burning {
        Burning { canvas, is_held: None }
    }

    /// `None`: it goes on as it does.
    pub fn next(&mut self, wait: &Wait, now: Instant) -> Option<Burn> {
        let is_held = wait.is_held();
        let is_new = self.is_held.replace(is_held) != Some(is_held);
        is_new.then(|| {
            let in_steps = self.canvas.look.is_still;
            // One without an end stays whole.
            let (left, lasts) = wait.left(now).zip(wait.lasts).unwrap_or((STEP, STEP));
            Burn {
                steps: steps(left, lasts, in_steps),
                left,
                is_still: wait.lasts.is_none() || is_held || self.canvas.still_at.is_some(),
                in_steps,
            }
        })
    }
}

impl Burn {
    /// `what`: a number of the layer, by its path. It is `of` how much is lit.
    pub fn moves(&self, layer: &CALayer, what: &str, of: impl Fn(f64) -> f64) {
        let what = NSString::from_str(what);
        layer.removeAnimationForKey(&what);
        // What it is like when nothing moves it any more.
        let rests = if self.is_still {
            self.steps.first()
        } else {
            self.steps.last()
        };
        let rests = NSNumber::new_f64(of(rests.map_or(0.0, |(_, lit)| *lit)));
        // SAFETY: a number is what is there.
        unsafe { layer.setValue_forKeyPath(Some(&rests), &what) };
        if self.is_still {
            return;
        }
        let runs = CAKeyframeAnimation::animationWithKeyPath(Some(&what));
        let mut values: Vec<Retained<AnyObject>> = self.steps.iter().map(|(_, lit)| number(of(*lit)).into()).collect();
        if self.in_steps {
            // SAFETY: a constant of Core Animation.
            runs.setCalculationMode(unsafe { kCAAnimationDiscrete });
            // Each lasts until the next one, and the last is its end.
            values.pop();
        }
        // SAFETY: all of them are numbers, as what they move is.
        unsafe { runs.setValues(Some(&NSArray::from_retained_slice(&values))) };
        let times: Vec<Retained<NSNumber>> = self.steps.iter().map(|(when, _)| number(*when)).collect();
        runs.setKeyTimes(Some(&NSArray::from_retained_slice(&times)));
        runs.setDuration(self.left.as_secs_f64());
        // The system would take it away whenever it likes.
        runs.setRemovedOnCompletion(false);
        layer.addAnimation_forKey(&runs, Some(&what));
    }
}

fn number(of: f64) -> Retained<NSNumber> {
    NSNumber::new_f64(of)
}

fn steps(left: Duration, lasts: Duration, in_steps: bool) -> Vec<(f64, f64)> {
    let lit = |left: Duration| left.as_secs_f64() / lasts.as_secs_f64();
    let begins = (0.0, lit(left));
    let whole = left.as_secs_f64() / STEP.as_secs_f64();
    let steps = if in_steps { whole.ceil() as u32 } else { 0 };
    let step = |to_go: u32| {
        let still = STEP * to_go;
        (1.0 - still.as_secs_f64() / left.as_secs_f64(), lit(still))
    };
    let between = (1..steps).rev().map(step);
    [begins].into_iter().chain(between).chain([(1.0, 0.0)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Look;

    #[test]
    fn it_burns_evenly_or_a_step_each_second() {
        let steps = |left: u64, in_steps: bool| -> Vec<(i64, i64)> {
            let all = super::steps(Duration::from_millis(left), Duration::from_secs(4), in_steps);
            let percent = |share: f64| (share * 100.0).round() as i64;
            all.into_iter()
                .map(|(when, lit)| (percent(when), percent(lit)))
                .collect()
        };
        assert_eq!(steps(4000, false), [(0, 100), (100, 0)]);
        assert_eq!(steps(1000, false), [(0, 25), (100, 0)], "after it was held");
        assert_eq!(steps(4000, true), [(0, 100), (25, 75), (50, 50), (75, 25), (100, 0)]);
        assert_eq!(steps(2500, true), [(0, 63), (20, 50), (60, 25), (100, 0)]);
        assert_eq!(steps(0, true), [(0, 0), (100, 0)], "it is over");
    }

    #[test]
    fn it_ends_dark_and_stands_still_when_it_is_held() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        for is_still in [false, true] {
            let look = Look {
                is_still,
                ..Look::default()
            };
            let canvas = Canvas {
                look,
                scale: 2.0,
                still_at: None,
            };
            let layer = canvas.group();
            let mut burning = Burning::new(canvas);
            let mut wait = Wait::new(Duration::from_secs(4), start);
            // How wide it is when nothing moves it, and whether something does.
            let mut show = |wait: &Wait, ms: u64| {
                let burn = burning.next(wait, at(ms));
                if let Some(burn) = &burn {
                    burn.moves(&layer, "bounds.size.width", |lit| 200.0 * lit);
                }
                let runs = layer.animationKeys().map_or(0, |keys| keys.count());
                (burn.is_some(), layer.bounds().size.width, runs)
            };
            assert_eq!(show(&wait, 0), (true, 0.0, 1), "nothing is lit after it");
            assert_eq!(show(&wait, 1000), (false, 0.0, 1), "it goes on by itself");
            wait.hold(true, at(2000));
            assert_eq!(show(&wait, 2000), (true, 100.0, 0));
            wait.hold(false, at(9000));
            assert_eq!(show(&wait, 9000), (true, 0.0, 1), "it goes on");
        }
    }

    /// Nothing tells of an end that there is not, also when they talk meanwhile.
    #[test]
    fn it_stays_whole_when_there_is_no_end() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        for is_still in [false, true] {
            let look = Look {
                is_still,
                ..Look::default()
            };
            let canvas = Canvas {
                look,
                scale: 2.0,
                still_at: None,
            };
            let layer = canvas.group();
            let mut burning = Burning::new(canvas);
            let mut wait = Wait::new(None::<Duration>, start);
            for (holds, s) in [(false, 0), (true, 3600), (false, 7200)] {
                wait.hold(holds, at(s));
                let burn = burning.next(&wait, at(s)).expect("it is told anew");
                burn.moves(&layer, "bounds.size.width", |lit| 200.0 * lit);
                let runs = layer.animationKeys().map_or(0, |keys| keys.count());
                assert_eq!((layer.bounds().size.width, runs), (200.0, 0), "after {s} s");
            }
        }
    }
}
