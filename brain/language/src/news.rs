//! What each version of Dardo brought.
//!
//! A new version of Dardo is one table more in `texts/en.toml`, above the others: with its
//! number, its day, what is new and what is better, each line in few words of the user.

use crate::learn::Thing;
use crate::writing::Writing;
pub use crate::written::news::Texts;

#[derive(Debug)]
pub struct Version {
    pub number: &'static str,
    pub date: Date,
    /// What one can do since then.
    pub new: &'static [Thing],
    /// What works since then as it should.
    pub better: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i64,
    pub month: u8,
    pub day: u8,
}

/// A day, as one speaks of it today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Today,
    Yesterday,
    ThisYear(Date),
    YearsAgo(Date),
}

pub(crate) const fn on(year: i64, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

impl Texts {
    /// Over what a version brought: its number, and when it came.
    pub fn head(&self, writing: &Writing, number: &str, when: When) -> String {
        let dated = |Date { year, month, day }, is_ago: bool| {
            let date = writing.date(day, month, is_ago.then_some(year));
            self.dated(&date, number)
        };
        match when {
            When::Today => self.today(number),
            When::Yesterday => self.yesterday(number),
            When::ThisYear(date) => dated(date, false),
            When::YearsAgo(date) => dated(date, true),
        }
    }
}

impl Date {
    /// `today`: in days since 1970, where the user is.
    pub fn seen_from(self, today: i64) -> When {
        let new_year = on(self.year + 1, 1, 1);
        match today - self.days() {
            // A clock can be wrong.
            ..=0 => When::Today,
            1 => When::Yesterday,
            _ if today < new_year.days() => When::ThisYear(self),
            _ => When::YearsAgo(self),
        }
    }

    /// Since 1970. Counted in years that begin in March, so the leap day is the last
    /// one.
    fn days(self) -> i64 {
        const BEFORE_1970: i64 = 719_468;
        let (year, month) = match self.month {
            1 | 2 => (self.year - 1, self.month + 9),
            month => (self.year, month - 3),
        };
        let leap_days = year / 4 - year / 100 + year / 400;
        let of_the_year = (153 * i64::from(month) + 2) / 5 + i64::from(self.day) - 1;
        365 * year + leap_days + of_the_year - BEFORE_1970
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ENGLISH, Written};

    /// Christmas Eve of 2026.
    const EVE: Date = on(2026, 12, 24);

    #[test]
    fn a_day_is_counted_from_1970() {
        for (date, days) in [
            (on(1970, 1, 1), 0),
            (on(2000, 2, 29), 11_016),
            (on(2000, 3, 1), 11_017),
            (EVE, 20_811),
            (on(2027, 1, 1), 20_819),
        ] {
            assert_eq!(date.days(), days, "{date:?}");
        }
    }

    #[test]
    fn a_version_says_when_it_came_as_one_speaks_of_it() {
        let heads = |days: i64| {
            ["en", "es"].map(|code| {
                let texts = Written::of(code).unwrap().texts();
                let when = EVE.seen_from(EVE.days() + days);
                texts.news.head(&texts.writing, "0.4.76", when)
            })
        };
        assert_eq!(heads(0), ["0.4.76, today", "0.4.76, hoy"]);
        assert_eq!(heads(-1), heads(0), "their clock is wrong");
        assert_eq!(heads(1), ["0.4.76, yesterday", "0.4.76, ayer"]);
        for days in [2, 7] {
            assert_eq!(heads(days), ["0.4.76, December 24", "0.4.76, 24 de diciembre"]);
        }
        let next_year = ["0.4.76, December 24, 2026", "0.4.76, 24 de diciembre de 2026"];
        assert_eq!(heads(8), next_year);
    }

    #[test]
    fn the_newest_version_is_the_first_and_each_brought_something() {
        let number = |version: &Version| -> Vec<u32> {
            let parts = version.number.split('.');
            parts.map(|part| part.parse().expect("a number")).collect()
        };
        let versions = ENGLISH.news.versions;
        for pair in versions.windows(2) {
            let (newer, older) = (&pair[0], &pair[1]);
            assert!(
                number(newer) > number(older),
                "{} before {}",
                newer.number,
                older.number
            );
            assert!(newer.date >= older.date, "{} before {}", newer.number, older.number);
        }
        for version in versions {
            assert!(
                !version.new.is_empty() || !version.better.is_empty(),
                "{}",
                version.number
            );
        }
    }

    /// As in [`crate::learn`]: a row has room for so many letters after its sign.
    #[test]
    fn what_is_better_fits_into_its_row() {
        let two = ["en", "es"].map(|code| Written::of(code).unwrap().texts());
        for version in two.into_iter().flat_map(|texts| texts.news.versions) {
            for line in version.better {
                let long = line.chars().count();
                assert!(
                    (1..=62).contains(&long),
                    "{}: {long} letters in {line:?}",
                    version.number
                );
            }
        }
    }
}
