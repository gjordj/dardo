//! How rows lie below each other: which on a plate together, and how far each
//! is from the next.

use std::ops::Range;

use crate::page::{Gap, Ground, Row};

/// From the edge of a plate to its first row, and to its last one.
pub const EDGE: f64 = 8.0;

/// What of a row tells where it lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub ground: Ground,
    pub gap: Gap,
    /// Its words begin after a sign.
    pub is_in: bool,
}

/// Of a page.
#[derive(Debug, PartialEq, Default)]
pub struct Laid {
    /// The first row of each plate, and the one after its last.
    pub plates: Vec<Range<usize>>,
    /// The rows with a line between them and the next one, and whether the words of
    /// that one begin after a sign: the line begins with them.
    pub lined: Vec<(usize, bool)>,
    /// Between a row and the next one.
    pub gaps: Vec<f64>,
    /// Over the first row, and under the last one: a plate goes beyond them.
    pub ends: [f64; 2],
}

impl Place {
    pub fn of(row: &Row) -> Place {
        Place {
            ground: row.ground,
            gap: row.gap,
            is_in: row.sign.is_some() || row.is_under,
        }
    }

    fn is_on_a_plate(&self) -> bool {
        self.ground == Ground::Plate
    }
}

/// `between`: from what is over a plate to that.
pub fn lay(rows: &[Place], between: f64) -> Laid {
    let mut laid = Laid::default();
    for (place, row) in rows.iter().enumerate() {
        let before = place.checked_sub(1).map(|before| &rows[before]);
        let goes_on = before.is_some_and(Place::is_on_a_plate) && row.is_on_a_plate() && row.gap != Gap::Wide;
        if goes_on {
            laid.gaps.push(if row.gap == Gap::None { 0.0 } else { 2.0 * EDGE });
            if row.gap == Gap::Usual {
                laid.lined.push((place - 1, row.is_in));
            }
        } else if let Some(before) = before {
            laid.gaps.push(apart(before, row, between));
        }
        match laid.plates.last_mut() {
            Some(plate) if goes_on => plate.end = place + 1,
            _ if row.is_on_a_plate() => laid.plates.push(place..place + 1),
            _ => {}
        }
    }
    let beyond = |row: Option<&Place>| {
        if row.is_some_and(Place::is_on_a_plate) {
            EDGE
        } else {
            0.0
        }
    };
    laid.ends = [beyond(rows.first()), beyond(rows.last())];
    laid
}

fn apart(above: &Place, below: &Place, between: f64) -> f64 {
    let gap = match (above.ground, below.ground) {
        (Ground::Head, _) => 6.0,
        (_, Ground::Head) => 18.0,
        _ if below.gap == Gap::None => 2.0,
        (_, Ground::Plate) => between,
        (Ground::Window, Ground::Window) => 10.0,
        (Ground::Plate, Ground::Window) => 18.0,
    };
    let plates = [above, below].into_iter().filter(|place| place.is_on_a_plate());
    gap + EDGE * plates.count() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const BETWEEN: f64 = 14.0;

    const fn place(ground: Ground, gap: Gap) -> Place {
        let is_in = false;
        Place { ground, gap, is_in }
    }

    const TITLE: Place = place(Ground::Window, Gap::Usual);
    const HEAD: Place = place(Ground::Head, Gap::Usual);
    const ROW: Place = place(Ground::Plate, Gap::Usual);
    const CLOSE: Place = place(Ground::Plate, Gap::None);
    const APART: Place = place(Ground::Plate, Gap::Wide);

    #[test]
    fn rows_lie_on_one_plate_until_something_else_begins() {
        let rows = [TITLE, ROW, ROW, CLOSE, APART, TITLE, ROW, CLOSE, CLOSE];
        let laid = lay(&rows, BETWEEN);
        assert_eq!(laid.plates, [1..4, 4..5, 6..9]);
        assert_eq!(laid.lined, [(1, false)], "not over what is about the row above it");
        assert_eq!(laid.gaps.len(), rows.len() - 1);
        assert_eq!(laid.ends, [0.0, EDGE], "it ends with a plate");
    }

    #[test]
    fn what_is_about_the_row_above_is_close_to_it() {
        let about = place(Ground::Window, Gap::None);
        let laid = lay(&[TITLE, about, TITLE], BETWEEN);
        assert!(laid.plates.is_empty() && laid.lined.is_empty());
        let [close, usual] = laid.gaps[..] else {
            panic!("two gaps between three rows");
        };
        assert!(close < usual, "{:?}", laid.gaps);
        assert_eq!(lay(&[], BETWEEN), Laid::default());
    }

    #[test]
    fn a_line_begins_where_the_words_under_it_do() {
        let signed = Place { is_in: true, ..ROW };
        let laid = lay(&[ROW, signed, ROW], BETWEEN);
        assert_eq!(laid.lined, [(0, true), (1, false)]);
    }

    /// As it was drawn: from plate to plate 16, and with a name for the next one 18 to
    /// that and 22 from there, of which the name itself is 16.
    #[test]
    fn a_plate_is_near_its_name_and_far_from_the_one_before() {
        let laid = lay(&[ROW, APART, HEAD, ROW], 16.0);
        assert_eq!(laid.plates, [0..1, 1..2, 3..4]);
        assert_eq!(laid.gaps, [16.0 + 2.0 * EDGE, 18.0 + EDGE, 6.0 + EDGE]);
    }
}
