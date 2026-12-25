use crate::limits::Texts;

pub const TEXTS: Texts = Texts {
    percent: |percent| format!("{percent}%"),
    of_the_week: |percent, until| format!("{percent}% of this week, {until}"),
    of_hours: |percent, hours, until| format!("{percent}% of these {hours} hours, {until}"),

    shows: "Show my Claude usage in the menu bar",
    no_plan: "Only with a Claude plan",
};
