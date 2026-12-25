//! Days, times, and how long something was.

#[derive(Debug)]
pub struct Texts {
    pub today: &'static str,
    pub yesterday: &'static str,
    /// `month`: from 0. In a few letters: "22 Dec".
    pub date: fn(day: i64, month: usize) -> String,
    /// For who reads 15:04 as "3:04 PM". `hour`: from 0 to 23.
    pub twelve_hours: fn(hour: u32, minute: u32) -> String,
    /// `day`: of the week, from 0, which is Monday. `None`: today. `time`: as the user's
    /// Mac writes it.
    pub until: fn(day: Option<usize>, time: &str) -> String,

    // How long.
    pub tenths: fn(seconds: f64) -> String,
    pub seconds: fn(f64) -> String,
    pub minutes: fn(f64) -> String,
    pub hours: fn(f64) -> String,
}

#[cfg(test)]
mod tests {
    use crate::{Language, WRITTEN, texts};

    #[test]
    fn each_day_of_the_week_has_its_name() {
        for (language, texts) in WRITTEN {
            let until = texts.clock.until;
            let days: Vec<_> = (0..7).map(|day| until(Some(day), "7:00")).collect();
            for (place, day) in days.iter().enumerate() {
                assert!(
                    day.ends_with(" 7:00") && !days[..place].contains(day),
                    "{language:?}: {day}"
                );
            }
            assert!(until(None, "7:00").len() < days[0].len(), "{language:?}: it is today");
        }
    }

    #[test]
    fn one_o_clock_is_a_single_hour_in_spanish() {
        let until = texts(Some(Language::Spanish)).clock.until;
        assert_eq!(until(None, "1:00"), "hasta la 1:00");
        assert_eq!(until(Some(6), "1:30 p. m."), "hasta el domingo a la 1:30 p. m.");
        assert_eq!(until(None, "10:00"), "hasta las 10:00");
    }
}
