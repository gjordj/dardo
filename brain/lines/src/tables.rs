//! The tables of elements that an app told the brain of. A line names an element by its table and its number.

use std::collections::VecDeque;

use dardo_protocol::ElementRef;
use dardo_protocol::brain::{AxElement, AxElements};

/// `Row`: an element, with what its app needs to act on it.
pub struct Tables<Row> {
    letter: char,
    most: usize,
    told: fn(&Row) -> &AxElement,
    count: u32,
    kept: VecDeque<Kept<Row>>,
}

struct Kept<Row> {
    name: String,
    size: [u32; 2],
    rows: Vec<Row>,
}

impl<Row> Tables<Row> {
    /// With the letter `e` they are called `e1`, `e2` and so on. The last `most` of them are kept: more than come while
    /// a model writes its lines, for each is about the one that the model saw. `told`: what the brain is told of a row.
    pub fn new(letter: char, most: usize, told: fn(&Row) -> &AxElement) -> Tables<Row> {
        Tables {
            letter,
            most,
            told,
            count: 0,
            kept: VecDeque::new(),
        }
    }

    /// Read for the picture with this number and size. What the brain is told of it, which has the same rows only once.
    pub fn add(&mut self, rows: Vec<Row>, is_cut: bool, number: u32, size: [u32; 2]) -> AxElements {
        let told = self.told;
        let mut news = AxElements {
            table: String::new(),
            frame_seq: number.into(),
            frame: size,
            elements: None,
            truncated: None,
            unchanged: None,
        };
        let looks_same = |last: &Kept<Row>| last.size == size && last.rows.iter().map(told).eq(rows.iter().map(told));
        if let Some(last) = self.kept.back_mut().filter(|last| looks_same(last)) {
            news.table.clone_from(&last.name);
            news.unchanged = Some(true);
            // An app may have made the same elements anew.
            last.rows = rows;
            return news;
        }
        self.count += 1;
        news.table = format!("{}{}", self.letter, self.count);
        news.elements = Some(rows.iter().map(told).cloned().collect());
        news.truncated = is_cut.then_some(true);
        let name = news.table.clone();
        self.kept.push_back(Kept { name, size, rows });
        if self.kept.len() > self.most {
            self.kept.pop_front();
        }
        news
    }

    pub fn find(&self, element: &ElementRef) -> Option<&Row> {
        let table = self.kept.iter().find(|table| table.name == element.table)?;
        table.rows.iter().find(|row| (self.told)(row).n == Some(element.n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [u32; 2] = [200, 100];

    /// An element, and the number of what the app has for it.
    type Row = (AxElement, u32);

    fn tables() -> Tables<Row> {
        Tables::new('e', 3, |(element, _)| element)
    }

    fn rows(titles: &[&str], own: u32) -> Vec<Row> {
        let row = |(n, title): (u32, &&str)| AxElement {
            n: Some(n),
            title: Some((*title).into()),
            ..AxElement::default()
        };
        (1..).zip(titles).map(|it| (row(it), own)).collect()
    }

    fn named(table: &str, n: u32) -> ElementRef {
        ElementRef { table: table.into(), n }
    }

    #[test]
    fn the_brain_gets_a_table_once() {
        let mut tables = tables();
        let news = tables.add(rows(&["Save", "Send"], 0), false, 4, SIZE);
        assert_eq!((&*news.table, news.frame_seq, news.frame), ("e1", 4, SIZE));
        assert_eq!(
            (news.elements.unwrap().len(), news.truncated, news.unchanged),
            (2, None, None)
        );
        let again = tables.add(rows(&["Save", "Send"], 0), false, 5, SIZE);
        assert_eq!((&*again.table, again.unchanged, again.frame_seq), ("e1", Some(true), 5));
        assert!(again.elements.is_none());
        // In another size its places are others.
        assert_eq!(tables.add(rows(&["Save", "Send"], 0), false, 6, [100, 100]).table, "e2");
        let cut = tables.add(rows(&["Save"], 0), true, 7, [100, 100]);
        assert_eq!((&*cut.table, cut.truncated), ("e3", Some(true)));
    }

    #[test]
    fn an_element_is_the_one_the_app_has_now() {
        let mut tables = tables();
        for own in [1, 2] {
            tables.add(rows(&["Save"], own), false, own, SIZE);
        }
        assert_eq!(tables.find(&named("e1", 1)).map(|(_, own)| *own), Some(2));
        assert!(tables.find(&named("e1", 2)).is_none() && tables.find(&named("e2", 1)).is_none());
    }

    #[test]
    fn the_oldest_tables_go() {
        let mut tables = tables();
        for title in ["One", "Two", "Three", "Four"] {
            tables.add(rows(&[title], 0), false, 1, SIZE);
        }
        let titles = ["e1", "e2", "e4"].map(|table| {
            let row = tables.find(&named(table, 1));
            row.and_then(|(element, _)| element.title.as_deref())
        });
        assert_eq!(titles, [None, Some("Two"), Some("Four")]);
    }
}
