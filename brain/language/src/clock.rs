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
