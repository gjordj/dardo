//! How much of the user's plan with Claude is used.

#[derive(Debug)]
pub struct Texts {
    /// Beside the icon in the menu bar.
    pub percent: fn(percent: u32) -> String,
    /// In the panel, beside the name of Claude. `until`: as
    /// [`clock`](crate::clock::Texts::until) says it.
    pub used: fn(percent: u32, until: &str) -> String,
    /// All of it, for whoever rests the pointer on the number, or hears it.
    pub of_the_week: fn(percent: u32, until: &str) -> String,
    pub of_hours: fn(percent: u32, hours: u32, until: &str) -> String,

    /// The switch in the settings.
    pub shows: &'static str,
    /// Why there is no number.
    pub no_plan: &'static str,
}

#[cfg(test)]
mod tests {
    use crate::WRITTEN;

    #[test]
    fn they_say_of_what_it_is_and_until_when() {
        for (language, texts) in WRITTEN {
            let limits = &texts.limits;
            let percent = (limits.percent)(94);
            assert!(
                percent.starts_with("94") && percent.ends_with('%'),
                "{language:?}: {percent}"
            );
            let (week, hours) = ((limits.of_the_week)(94, "UNTIL"), (limits.of_hours)(94, 5, "UNTIL"));
            for all in [&(limits.used)(94, "UNTIL"), &week, &hours] {
                assert!(all.contains(&percent) && all.ends_with(" UNTIL"), "{language:?}: {all}");
            }
            assert!(week.contains("Claude") && !week.contains('5'), "{language:?}: {week}");
            assert!(
                hours.contains("Claude") && hours.contains(" 5 "),
                "{language:?}: {hours}"
            );
        }
    }
}
