//! Until when: the hour, and before it the day, unless that is today.

use crate::Texts;
use crate::written::clock::Until;

/// From Monday on.
const DAYS: [fn(&Until, u64, &str) -> String; 7] = [
    Until::monday,
    Until::tuesday,
    Until::wednesday,
    Until::thursday,
    Until::friday,
    Until::saturday,
    Until::sunday,
];

impl Texts {
    /// "until Monday 7:00 AM". `day`: of the week, from 0, which is Monday. `None`: today.
    /// `hour`: from 0 to 23.
    pub fn until(&self, day: Option<usize>, [hour, minute]: [u32; 2], is_twelve_hours: bool) -> String {
        let time = self.writing.time(hour, minute, is_twelve_hours);
        // The number that they read has to go with the words around it: it is "hasta la 1:00"
        // and "hasta las 13:00".
        let hour = self.writing.hour(hour, is_twelve_hours).into();
        let until = &self.clock.until;
        match day {
            Some(day) => DAYS[day % 7](until, hour, &time),
            None => until.today(hour, &time),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Written;

    #[test]
    fn each_day_of_the_week_has_its_name() {
        for language in Written::all() {
            let (code, texts) = (language.code(), language.texts());
            let time = texts.writing.time(7, 0, false);
            let until = |day| texts.until(day, [7, 0], false);
            let days: Vec<_> = (0..7).map(|day| until(Some(day))).collect();
            for (place, day) in days.iter().enumerate() {
                assert!(day.contains(&time) && !days[..place].contains(day), "{code}: {day}");
                assert!(until(None).len() < day.len(), "{code}: today is only the hour");
            }
        }
    }

    #[test]
    fn one_o_clock_is_a_single_hour_in_spanish() {
        let texts = Written::of("es").unwrap().texts();
        for (day, time, is_twelve_hours, says) in [
            (None, [1, 0], false, "hasta la 1:00"),
            (None, [10, 0], false, "hasta las 10:00"),
            (None, [13, 0], false, "hasta las 13:00"),
            (Some(0), [7, 0], false, "hasta el lunes a las 7:00"),
            (Some(6), [13, 30], true, "hasta el domingo a la 1:30 p. m."),
        ] {
            assert_eq!(texts.until(day, time, is_twelve_hours), says);
        }
        assert_eq!(crate::ENGLISH.until(Some(2), [0, 5], true), "until Wednesday 12:05 AM");
    }
}
