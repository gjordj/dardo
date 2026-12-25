//! How bright a picture is, to tell what changed between two.

use zune_jpeg::zune_core::colorspace::ColorSpace;

use crate::jpeg::decode;
use crate::scale::{shrink, smaller};
use crate::{Area, BadPicture};

/// By more levels than a JPEG changes a pixel on its own.
pub const VISIBLY: u8 = 24;

/// So bright is black at most, by and large. The darkest pages have more light than that.
const BLACK: usize = 6;

/// Pixels to each side. What changes in one leaves the others of a JPEG as they
/// were.
const SQUARE: usize = 16;

/// How bright each pixel is, rows from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gray {
    pub width: usize,
    pub height: usize,
    levels: Vec<u8>,
}

/// Two pictures of one size, square by square from the left top corner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Squares {
    across: usize,
    /// How many pixels of each differ.
    pub changed: Vec<usize>,
}

impl Squares {
    /// Of all of them.
    pub fn total(&self) -> usize {
        self.changed.iter().sum()
    }

    /// Where the square and the ones that touch it are in `changed`.
    pub fn around(&self, square: usize) -> impl Iterator<Item = usize> + use<> {
        let across = self.across;
        let near = |at: usize, most: usize| at.saturating_sub(1)..(at + 2).min(most);
        let (columns, rows) = (
            near(square % across, across),
            near(square / across, self.changed.len() / across),
        );
        rows.flat_map(move |row| columns.clone().map(move |column| row * across + column))
    }
}

impl Gray {
    pub fn from_jpeg(jpeg: &[u8]) -> Result<Gray, BadPicture> {
        let (width, height, levels) = decode(jpeg, ColorSpace::Luma)?;
        Ok(Gray { width, height, levels })
    }

    pub fn whole(&self) -> Area {
        Area {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        }
    }

    /// The share of the area where a picture of the same size differs by more
    /// than `by` levels, 0 to 1.
    pub fn changed(&self, other: &Gray, area: Area, by: u8) -> f64 {
        let row = |gray: &Gray, y: usize| {
            let start = y * gray.width;
            start + area.left..start + area.right
        };
        let changed: usize = (area.top..area.bottom)
            .map(|y| {
                let (ours, theirs) = (&self.levels[row(self, y)], &other.levels[row(other, y)]);
                ours.iter().zip(theirs).filter(|(a, b)| a.abs_diff(**b) > by).count()
            })
            .sum();
        changed as f64 / (area.width() * area.height()) as f64
    }

    /// Where a picture of the same size differs by more than `by` levels, from
    /// the row `top` on.
    pub fn squares(&self, other: &Gray, top: usize, by: u8) -> Squares {
        let across = self.width.div_ceil(SQUARE);
        let mut changed = vec![0; across * self.height.div_ceil(SQUARE)];
        let rows = self
            .levels
            .chunks_exact(self.width)
            .zip(other.levels.chunks_exact(self.width));
        for (y, (ours, theirs)) in rows.enumerate().skip(top) {
            let squares = &mut changed[y / SQUARE * across..];
            for (pixels, (ours, theirs)) in squares.iter_mut().zip(ours.chunks(SQUARE).zip(theirs.chunks(SQUARE))) {
                *pixels += ours.iter().zip(theirs).filter(|(a, b)| a.abs_diff(**b) > by).count();
            }
        }
        Squares { across, changed }
    }

    /// Whether something can be told apart in the area: two of its pixels
    /// differ by more than `by` levels.
    pub fn has_marks(&self, area: Area, by: u8) -> bool {
        let rows = (area.top..area.bottom).map(|y| y * self.width);
        let levels = rows.flat_map(|row| &self.levels[row + area.left..row + area.right]);
        let (darkest, brightest) = levels.fold((u8::MAX, 0), |(low, high), level| (low.min(*level), high.max(*level)));
        brightest.saturating_sub(darkest) > by
    }

    /// Whether the area was painted black: nothing in it is any brighter than what a JPEG makes of that, and most is not
    /// bright at all. A dark page is no such area.
    pub fn is_black(&self, area: Area) -> bool {
        let rows = (area.top..area.bottom).map(|y| y * self.width);
        let levels = rows.flat_map(|row| &self.levels[row + area.left..row + area.right]);
        let (brightest, all) = levels.fold((0, 0), |(most, all), level| {
            (most.max(*level), all + usize::from(*level))
        });
        brightest <= VISIBLY && all <= BLACK * area.width() * area.height()
    }

    /// The smallest area with every pixel that differs by more than `by`
    /// levels from the one in a picture of the same size.
    pub fn difference(&self, other: &Gray, by: u8) -> Option<Area> {
        let mut area: Option<Area> = None;
        let rows = self
            .levels
            .chunks_exact(self.width)
            .zip(other.levels.chunks_exact(self.width));
        for (y, (ours, theirs)) in rows.enumerate() {
            let differs = |x: &usize| ours[*x].abs_diff(theirs[*x]) > by;
            let Some(left) = (0..self.width).find(differs) else {
                continue;
            };
            let right = (left..self.width).rfind(differs).unwrap_or(left) + 1;
            let above = area.unwrap_or(Area {
                left,
                top: y,
                right,
                bottom: y,
            });
            area = Some(Area {
                left: above.left.min(left),
                top: above.top,
                right: above.right.max(right),
                bottom: y + 1,
            });
        }
        area
    }

    /// Smaller, if need be, so that the longest side has at most so many pixels.
    pub fn shrunk(self, longest: usize) -> Gray {
        let Some((width, height)) = smaller(self.width, self.height, longest) else {
            return self;
        };
        let levels = shrink::<1>(&self.levels, (self.width, self.height), (width, height));
        Gray { width, height, levels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Picture;
    use crate::testing::picture;

    #[test]
    fn says_how_much_of_an_area_changed() {
        let spot = Area::within(16, 8, 32, 32, 64, 48).unwrap();
        let gray = |area| Gray::from_jpeg(&picture(64, 48, area).to_jpeg(95)).unwrap();
        let (before, after) = (gray(None), gray(Some(spot)));
        let share = |area| before.changed(&after, area, 24);
        assert_eq!((before.width, before.height), (64, 48));
        assert_eq!(share(spot), 1.0);
        assert_eq!(share(Area::within(0, 0, 16, 48, 64, 48).unwrap()), 0.0);
        assert!(
            (share(before.whole()) - 1.0 / 3.0).abs() < 0.01,
            "{}",
            share(before.whole())
        );
        assert_eq!(before.changed(&before, before.whole(), 0), 0.0);
        assert!(Gray::from_jpeg(b"not a jpeg").is_err());
    }

    #[test]
    fn says_in_which_squares_they_differ() {
        // The last column is only 8 pixels wide.
        let gray = |area| Gray::from_jpeg(&picture(72, 48, area).to_jpeg(95)).unwrap();
        let (before, after) = (gray(None), gray(Area::within(56, 8, 16, 16, 72, 48)));
        let squares = before.squares(&after, 0, 24);
        let changed = [[0, 0, 0, 64, 64], [0, 0, 0, 64, 64], [0; 5]].concat();
        assert_eq!((&squares.changed, squares.total()), (&changed, 256));
        assert_eq!(before.squares(&after, 20, 24).total(), 64, "the rest is above");
        let around = |square| squares.around(square).collect::<Vec<_>>();
        assert_eq!(around(0), [0, 1, 5, 6]);
        assert_eq!(around(9), [3, 4, 8, 9, 13, 14]);
        assert_eq!(around(6), [0, 1, 2, 5, 6, 7, 10, 11, 12]);
    }

    #[test]
    fn says_whether_an_area_is_plain() {
        let gray = Gray::from_jpeg(&picture(64, 48, Area::within(16, 8, 32, 32, 64, 48)).to_jpeg(95)).unwrap();
        for (x, w, has_marks) in [(0, 8, false), (24, 8, false), (8, 16, true)] {
            let area = Area::within(x, 16, w, 8, 64, 48).unwrap();
            assert_eq!(gray.has_marks(area, 24), has_marks, "{x}");
        }
    }

    #[test]
    fn a_dark_page_is_not_black() {
        for (rgb, is_black) in [
            ([0, 0, 0], true),
            // Of GitHub, and of many others.
            ([13, 17, 23], false),
            ([18, 18, 18], false),
            ([10, 10, 10], false),
            ([255, 255, 255], false),
        ] {
            let page = Picture {
                width: 64,
                height: 48,
                rgb: rgb.repeat(64 * 48),
            };
            let gray = Gray::from_jpeg(&page.to_jpeg(80)).unwrap();
            assert_eq!(gray.is_black(gray.whole()), is_black, "{rgb:?}");
        }
    }

    #[test]
    fn says_where_two_pictures_differ() {
        let gray = |area| Gray::from_jpeg(&picture(64, 48, area).to_jpeg(95)).unwrap();
        let spot = Area::within(16, 8, 24, 32, 64, 48);
        assert_eq!(gray(None).difference(&gray(spot), 24), spot);
        assert_eq!(gray(spot).difference(&gray(None), 24), spot);
        assert_eq!(gray(spot).difference(&gray(spot), 0), None);
        let small = |area| gray(area).shrunk(8);
        assert_eq!((small(None).width, small(None).height), (8, 6));
        assert_eq!(small(None).difference(&small(spot), 24), Area::within(2, 1, 3, 4, 8, 6));
    }
}
