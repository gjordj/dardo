//! How the card lies at a moment.

use objc2_quartz_core::CATransform3D;

use crate::pace::{GOES, MOVES, mix, part, spring};
use crate::payment::Beat;

/// So far one looks at it from. What is nearer is that much larger.
const AWAY: f64 = 1000.0;

/// How stiff the spring is and what slows it, when it comes, when it lifts to pay, and when it
/// turns over.
const COMES: (f64, f64) = (190.0, 20.4);
const LIFTS: (f64, f64) = (120.0, 17.5);
const TURNS_OVER: (f64, f64) = (62.0, 9.8);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pose {
    /// How much of it one sees.
    pub seen: f64,
    /// How far it is below its place.
    pub down: f64,
    pub size: f64,
    /// In degrees: its upper edge away from them, and its right one.
    pub tips: f64,
    pub turns: f64,
    pub shadow: Shadow,
    /// How far the light on it is aside.
    pub gleam: f64,
    /// Of its other side, for who wants no motion: it fades in.
    pub back: f64,
}

/// It lies on the screen behind the card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shadow {
    pub down: f64,
    pub wide: f64,
    pub high: f64,
}

/// `leans`: to where the pointer is, from -1 to 1, to the right and up.
pub(super) fn pose(beat: &Beat, leans: (f64, f64)) -> Pose {
    let on = |(stiff, slows): (f64, f64), since: Option<f64>| since.map_or(0.0, |passed| spring(stiff, slows, passed));
    let comes = on(COMES, Some(beat.up));
    let goes = beat.goes.map_or(0.0, |goes| GOES.at(part(goes, 0.0, 0.32)));
    let over = on(TURNS_OVER, beat.paid);
    // It lies flat again when nothing comes of it.
    let ends = beat.off.map_or(0.0, |off| MOVES.at(part(off, 0.0, 0.5)));
    let lifts = on(LIFTS, beat.pays) * (1.0 - ends);
    let pays = beat.pays.unwrap_or_default();
    let up = lifts * mix(10.0, 0.0, over.clamp(0.0, 1.0));
    let rocks = lifts * (1.0 - over);
    let tips = mix(-16.0, 0.0, comes) + 7.0 * leans.1 + rocks * (9.0 + 2.2 * (5.0 * pays).sin());
    let turns = 9.0 * leans.0 - rocks * (15.0 - 3.0 * (5.0 * pays).cos()) + 180.0 * over;
    let size = mix(0.93, 1.0, comes) * (1.0 + 0.035 * rocks.clamp(0.0, 1.0)) * mix(1.0, 0.97, goes);
    let came = mix(26.0, 0.0, comes);
    Pose {
        seen: part(beat.up, 0.0, 0.22) * (1.0 - goes),
        down: came - up - 16.0 * goes,
        size,
        tips,
        turns,
        shadow: Shadow {
            down: came + 0.8 * up,
            // Seen from its side it is thin.
            wide: turns.to_radians().cos().abs().max(0.04) * size * (1.0 - 0.03 * lifts),
            high: size,
        },
        gleam: 170.0 * leans.0 - 30.0 - 6.0 * turns,
        back: 0.0,
    }
}

/// The same for who wants no motion: one side fades into the other.
pub(super) fn still(beat: &Beat) -> Pose {
    const FADES: f64 = 0.15;
    let faded = |since: Option<f64>| since.map_or(0.0, |passed| part(passed, 0.0, FADES));
    Pose {
        seen: faded(Some(beat.up)) * (1.0 - faded(beat.goes)),
        down: 0.0,
        size: 1.0,
        tips: 0.0,
        turns: 0.0,
        shadow: Shadow {
            down: 0.0,
            wide: 1.0,
            high: 1.0,
        },
        gleam: -30.0,
        back: faded(beat.paid),
    }
}

/// Everything on the card, seen from in front of its middle.
pub(super) fn seen_from_afar() -> CATransform3D {
    CATransform3D {
        m34: -1.0 / AWAY,
        ..FLAT
    }
}

/// Turned around its middle: first to its side, and then over its upper edge.
pub(super) fn turned(tips: f64, turns: f64) -> CATransform3D {
    let (sin, cos) = turns.to_radians().sin_cos();
    let (tip, flat) = tips.to_radians().sin_cos();
    CATransform3D {
        m11: cos,
        m12: tip * sin,
        m13: -flat * sin,
        m22: flat,
        m23: tip,
        m31: sin,
        m32: -tip * cos,
        m33: flat * cos,
        ..FLAT
    }
}

/// So much nearer.
pub(super) fn lifted(by: f64) -> CATransform3D {
    CATransform3D { m43: by, ..FLAT }
}

/// The side that one sees when all of it has turned over.
pub(super) fn turned_over(by: f64) -> CATransform3D {
    CATransform3D {
        m43: -by,
        ..turned(0.0, 180.0)
    }
}

const FLAT: CATransform3D = CATransform3D {
    m11: 1.0,
    m12: 0.0,
    m13: 0.0,
    m14: 0.0,
    m21: 0.0,
    m22: 1.0,
    m23: 0.0,
    m24: 0.0,
    m31: 0.0,
    m32: 0.0,
    m33: 1.0,
    m34: 0.0,
    m41: 0.0,
    m42: 0.0,
    m43: 0.0,
    m44: 1.0,
};

#[cfg(test)]
mod tests {
    use super::*;

    const RESTS: Beat = Beat {
        up: 9.0,
        yes: None,
        no: None,
        pays: None,
        paid: None,
        off: None,
        goes: None,
        nods: None,
        rests: None,
    };

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn it_comes_from_below_and_lies_flat() {
        let first = pose(&Beat { up: 0.0, ..RESTS }, (0.0, 0.0));
        assert!(first.seen == 0.0 && first.down == 26.0 && first.tips == -16.0);
        let rests = pose(&RESTS, (0.0, 0.0));
        assert!(rests.seen == 1.0 && near(rests.down, 0.0) && near(rests.tips, 0.0) && near(rests.size, 1.0));
        assert_eq!(rests.turns, 0.0);
    }

    #[test]
    fn it_leans_to_the_pointer() {
        let to = pose(&RESTS, (1.0, -0.5));
        assert!(near(to.turns, 9.0) && near(to.tips, -3.5), "{to:?}");
    }

    #[test]
    fn it_turns_over_only_when_it_is_paid() {
        let pays = |pays: f64, paid| {
            pose(
                &Beat {
                    pays: Some(pays),
                    paid,
                    ..RESTS
                },
                (0.0, 0.0),
            )
        };
        for n in 0..600 {
            let turns = pays(f64::from(n) / 10.0, None).turns;
            assert!((-20.0..=1.0).contains(&turns), "after {n}: {turns}");
        }
        let paid = pays(4.0, Some(2.0));
        assert!((paid.turns - 180.0).abs() < 0.1 && paid.down.abs() < 0.1, "{paid:?}");
        let narrow = (0..60).map(|n| pays(3.0, Some(f64::from(n) / 60.0)).shadow.wide);
        assert!(narrow.fold(1.0, f64::min) < 0.2, "one sees its side on the way");
    }

    #[test]
    fn it_lies_flat_when_nothing_comes_of_it() {
        let failed = pose(
            &Beat {
                pays: Some(3.0),
                off: Some(0.6),
                ..RESTS
            },
            (0.0, 0.0),
        );
        assert!(
            near(failed.turns, 0.0) && near(failed.tips, 0.0) && near(failed.down, 0.0),
            "{failed:?}"
        );
    }

    #[test]
    fn without_motion_it_only_fades() {
        for (beat, seen, back) in [
            (Beat { up: 0.0, ..RESTS }, 0.0, 0.0),
            (
                Beat {
                    pays: Some(0.3),
                    ..RESTS
                },
                1.0,
                0.0,
            ),
            (
                Beat {
                    paid: Some(0.075),
                    ..RESTS
                },
                1.0,
                0.5,
            ),
            (
                Beat {
                    paid: Some(3.0),
                    goes: Some(0.2),
                    ..RESTS
                },
                0.0,
                1.0,
            ),
        ] {
            let still = still(&beat);
            assert!(near(still.seen, seen) && near(still.back, back), "{still:?}");
            assert_eq!((still.down, still.size, still.tips, still.turns), (0.0, 1.0, 0.0, 0.0));
        }
    }

    /// Where a place of the card is seen, from its middle.
    fn seen(turn: CATransform3D, x: f64, y: f64) -> (f64, f64) {
        let depth = turn.m13 * x + turn.m23 * y;
        let nearer = AWAY / (AWAY - depth);
        (
            (turn.m11 * x + turn.m21 * y) * nearer,
            (turn.m12 * x + turn.m22 * y) * nearer,
        )
    }

    #[test]
    fn what_is_nearer_is_larger() {
        let tipped = turned(9.0, 0.0);
        let [above, below] = [-107.0, 107.0].map(|y| seen(tipped, 170.0, y).0);
        assert!(
            above < 170.0 && below > 170.0,
            "its upper edge is farther away: {above} {below}"
        );
        let aside = turned(0.0, 9.0);
        let [left, right] = [-170.0, 170.0].map(|x| seen(aside, x, 107.0).1);
        assert!(left > 107.0 && right < 107.0, "and here its right side: {left} {right}");
        let (x, y) = seen(turned(0.0, 180.0), 82.0, -7.0);
        assert!(near(x, -82.0) && near(y, -7.0), "over there it is the other way round");
    }
}
