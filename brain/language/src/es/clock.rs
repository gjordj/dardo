use super::number;
use crate::clock::Texts;

const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
];

const DAYS: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];

pub const TEXTS: Texts = Texts {
    today: "Hoy",
    yesterday: "Ayer",
    date: |day, month| format!("{day} {}", MONTHS[month % 12]),
    twelve_hours: |hour, minute| {
        let half = if hour < 12 { "a. m." } else { "p. m." };
        format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
    },
    until: |day, time| {
        // One o'clock is a single hour.
        let the = if time.starts_with("1:") { "la" } else { "las" };
        match day {
            Some(day) => format!("hasta el {} a {the} {time}", DAYS[day % 7]),
            None => format!("hasta {the} {time}"),
        }
    },

    tenths: |seconds| format!("{} s", number(seconds, 1)),
    seconds: |seconds| format!("{} s", number(seconds, 0)),
    minutes: |minutes| format!("{} min", number(minutes, 0)),
    hours: |hours| format!("{} h", number(hours, 0)),
};
