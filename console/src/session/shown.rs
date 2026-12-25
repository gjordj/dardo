//! What the brain was shown: the lines it writes name pixels and elements of
//! that, not of what the screen shows by then.

use std::collections::VecDeque;

use dardo_lines::Tables;
use dardo_protocol::ElementRef;
use dardo_protocol::brain::{AxElement, AxElements};

use crate::plan::Mapping;

/// More than the brain can still write lines about.
const PICTURES: usize = 16;
const TABLES: usize = 8;

pub struct Shown {
    pictures: VecDeque<(u32, Mapping)>,
    tables: Tables<AxElement>,
}

impl Default for Shown {
    fn default() -> Shown {
        Shown {
            pictures: VecDeque::new(),
            tables: Tables::new('t', TABLES, |row| row),
        }
    }
}

impl Shown {
    /// The number of a new picture.
    pub fn picture(&mut self, mapping: Mapping) -> u32 {
        let number = self.pictures.back().map_or(1, |(last, _)| last + 1);
        self.pictures.push_back((number, mapping));
        if self.pictures.len() > PICTURES {
            self.pictures.pop_front();
        }
        number
    }

    pub fn last(&self) -> Option<Mapping> {
        self.pictures.back().map(|(_, mapping)| *mapping)
    }

    pub fn last_number(&self) -> Option<u32> {
        self.pictures.back().map(|(number, _)| *number)
    }

    pub fn find(&self, number: u32) -> Option<&Mapping> {
        let (_, mapping) = self.pictures.iter().find(|(known, _)| *known == number)?;
        Some(mapping)
    }

    /// What the brain is told of the elements in the last picture.
    pub fn table(&mut self, (rows, cut): (Vec<AxElement>, bool)) -> Option<AxElements> {
        let (number, Mapping { frame, .. }) = *self.pictures.back()?;
        Some(self.tables.add(rows, cut, number, frame))
    }

    pub fn row(&self, element: &ElementRef) -> Option<&AxElement> {
        self.tables.find(element)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32) -> Mapping {
        Mapping {
            region: [0.0, 0.0, 640.0, 400.0],
            frame: [width, 800],
        }
    }

    #[test]
    fn a_line_finds_the_picture_it_was_written_for() {
        let mut shown = Shown::default();
        assert_eq!((shown.last(), shown.last_number(), shown.find(1)), (None, None, None));
        assert_eq!([shown.picture(picture(1)), shown.picture(picture(2))], [1, 2]);
        assert_eq!(shown.last_number(), Some(2));
        assert_eq!(shown.find(1), Some(&picture(1)));
        assert_eq!(shown.last(), Some(picture(2)));
        for width in 3..=17 {
            shown.picture(picture(width));
        }
        assert_eq!((shown.find(1), shown.find(2)), (None, Some(&picture(2))));
    }

    #[test]
    fn elements_are_told_for_the_last_picture() {
        let mut shown = Shown::default();
        let save = AxElement {
            n: Some(1),
            title: Some("Save".into()),
            ..AxElement::default()
        };
        assert_eq!(shown.table((vec![save.clone()], false)), None, "elements of no picture");
        shown.picture(picture(8));
        shown.picture(picture(9));
        let news = shown.table((vec![save.clone()], false)).unwrap();
        assert_eq!((&*news.table, news.frame_seq, news.frame), ("t1", 2, [9, 800]));
        let element = ElementRef {
            table: news.table,
            n: 1,
        };
        assert_eq!(shown.row(&element), Some(&save));
    }
}
