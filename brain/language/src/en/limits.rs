use crate::limits::Texts;

pub const TEXTS: Texts = Texts {
    percent: |percent| format!("{percent}%"),
    used: |percent, until| format!("{percent}% used, {until}"),
    of_the_week: |percent, until| format!("Claude usage: {percent}% of this week, {until}"),
    of_hours: |percent, hours, until| format!("Claude usage: {percent}% of these {hours} hours, {until}"),

    shows: "Show my Claude usage in the menu bar",
    no_plan: "Only with a Claude plan",
};
