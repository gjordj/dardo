use crate::clock::Texts;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub const TEXTS: Texts = Texts {
    today: "Today",
    yesterday: "Yesterday",
    date: |day, month| format!("{day} {}", MONTHS[month % 12]),
    twelve_hours: |hour, minute| {
        let half = if hour < 12 { "AM" } else { "PM" };
        format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
    },

    tenths: |seconds| format!("{seconds:.1} s"),
    seconds: |seconds| format!("{seconds:.0} s"),
    minutes: |minutes| format!("{minutes:.0} min"),
    hours: |hours| format!("{hours:.0} h"),
};
