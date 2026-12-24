//! Whether the screen is still the one of before. A text cursor may blink, and
//! what never rested may go on: the sign of a program that works, its clock, its
//! counter.

use dardo_picture::{Gray, Squares, VISIBLY};

/// Of the height. Its clock runs, and an icon there shows that somebody talks.
const MENU_BAR: f64 = 0.04;
/// A text cursor, in pixels. A switch that flips is not much larger.
pub const A_CURSOR: usize = 60;
/// Of the screen. Where more changes a list scrolls or a film plays, and that
/// is another screen each time.
const A_LITTLE: f64 = 0.005;
/// In seconds. What changes and changes again after so long does not rest.
/// Where somebody writes, a place changes a few times in a row, and that is it.
const APART: f64 = 0.9;

/// The screen as it was `at` this time, in seconds.
pub struct Seen {
    pub at: f64,
    pub gray: Gray,
}

/// `before`: the screen then, and after it what it was until then, the newest
/// first. `but_for`: so many pixels may be others.
pub fn is_same(mut before: impl Iterator<Item = Seen>, now: &Gray, but_for: usize) -> bool {
    let Some(mut newer) = before.next() else {
        return false;
    };
    let Some(news) = a_little(&newer.gray, now) else {
        return false;
    };
    let mut squares = vec![Square::default(); news.changed.len()];
    loop {
        let rests = |square: &usize| !news.around(*square).any(|near| squares[near].is_restless);
        let left: usize = (0..squares.len())
            .filter(rests)
            .map(|square| news.changed[square])
            .sum();
        if left <= but_for {
            return true;
        }
        let Some(older) = before.next() else {
            return false;
        };
        let Some(moves) = a_little(&older.gray, &newer.gray) else {
            return false;
        };
        for (square, _) in squares.iter_mut().zip(moves.changed).filter(|(_, pixels)| *pixels > 0) {
            square.changes(newer.at);
        }
        newer = older;
    }
}

#[derive(Default, Clone)]
struct Square {
    /// When it changed last.
    last: Option<f64>,
    is_restless: bool,
}

impl Square {
    /// It changed also `at` this time, before what is known of it.
    fn changes(&mut self, at: f64) {
        let last = *self.last.get_or_insert(at);
        self.is_restless |= last - at >= APART;
    }
}

/// Where the two differ, below the menu bar. `None`: in much of the screen.
fn a_little(before: &Gray, after: &Gray) -> Option<Squares> {
    if (before.width, before.height) != (after.width, after.height) {
        return None;
    }
    let squares = before.squares(after, (after.height as f64 * MENU_BAR) as usize, VISIBLY);
    let share = squares.total() as f64 / (after.width * after.height) as f64;
    (share <= A_LITTLE).then_some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{marked, view};
    use dardo_lines::Area;

    fn gray(marks: &[Area]) -> Gray {
        Gray::from_jpeg(&marked(0.0, marks).jpeg).unwrap()
    }

    fn area(x: i64, y: i64, w: i64, h: i64) -> Area {
        Area { x, y, w, h }
    }

    /// The sign of a program that works, the `n`th time. It is larger than a
    /// cursor.
    fn sign(n: i64) -> Area {
        area(100 + 5 * (n % 3), 200, 10, 10)
    }

    /// The screen after these pictures of it, one each `pace` seconds, and `now`.
    fn stays(before: &[&[Area]], pace: f64, now: &[Area]) -> bool {
        let seen = before.iter().enumerate().map(|(n, marks)| Seen {
            at: n as f64 * pace,
            gray: gray(marks),
        });
        is_same(seen.rev(), &gray(now), A_CURSOR)
    }

    #[test]
    fn a_cursor_blinks_and_a_switch_flips() {
        assert!(stays(&[&[]], 0.25, &[area(200, 100, 2, 16)]));
        assert!(stays(&[&[]], 0.25, &[area(200, 0, 60, 8)]), "the menu bar");
        assert!(!stays(&[&[]], 0.25, &[area(200, 100, 13, 13)]));
        assert!(!is_same(std::iter::empty(), &gray(&[]), A_CURSOR), "there was none");
        let larger = Gray::from_jpeg(&view(0.0, 400, 240, 90).jpeg).unwrap();
        let one = Seen {
            at: 0.0,
            gray: gray(&[]),
        };
        assert!(!is_same([one].into_iter(), &larger, A_CURSOR));
    }

    #[test]
    fn what_never_rested_goes_on() {
        let works = [0, 1, 2, 3, 4, 5].map(|n| [sign(n)]);
        let before = works.each_ref().map(|marks| &marks[..]);
        let stays = |before: &[&[Area]], now: &[Area]| stays(before, 0.25, now);
        assert!(stays(&before, &[sign(6)]));
        // Its counter gets one more digit.
        assert!(stays(&before, &[sign(6), area(120, 200, 6, 10)]));
        assert!(!stays(&before[2..], &[sign(6)]), "that was less than a second");
        assert!(!stays(&before, &[sign(6), area(200, 100, 13, 13)]), "a switch flips");
        assert!(!stays(&before, &[sign(6), area(40, 60, 80, 40)]), "something opens");
        // Another window was there before: what moved in it says nothing.
        let other = [area(0, 40, 320, 160)];
        assert!(!stays(
            &[before[0], before[1], &other, before[3], before[4]],
            &[sign(6)]
        ));
    }

    #[test]
    fn what_somebody_wrote_and_takes_away_is_news() {
        // Letter by letter, and each stays.
        let written = [1, 2, 3, 4, 5, 6, 7, 8].map(|letters| [area(60, 120, 10 * letters, 12)]);
        let before = written.each_ref().map(|marks| &marks[..]);
        assert!(!stays(&before, 0.25, &[]));
    }
}
