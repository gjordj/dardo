//! How much of the user's plan with Claude is used: beside the icon in the menu bar, and
//! in the panel.

#[derive(Debug)]
pub struct Texts {
    pub percent: fn(percent: u32) -> String,
    /// `until`: as [`clock`](crate::clock::Texts::until) says it.
    pub of_the_week: fn(percent: u32, until: &str) -> String,
    pub of_hours: fn(percent: u32, hours: u32, until: &str) -> String,

    /// The switch in the settings.
    pub shows: &'static str,
    /// Why there is no number.
    pub no_plan: &'static str,
}

#[cfg(test)]
mod tests {
    use crate::{Language, texts};

    #[test]
    fn they_say_of_what_it_is_and_until_when() {
        let [english, spanish] = [Language::English, Language::Spanish].map(|language| texts(Some(language)));
        assert_eq!((english.limits.percent)(94), "94%");
        assert_eq!((spanish.limits.percent)(94), "94 %");
        let monday = |texts: &crate::Texts, time| (texts.clock.until)(Some(0), time);
        assert_eq!(
            (english.limits.of_the_week)(94, &monday(english, "7:00")),
            "94% of this week, until Monday 7:00"
        );
        assert_eq!(
            (spanish.limits.of_the_week)(94, &monday(spanish, "7:00")),
            "94 % de esta semana, hasta el lunes a las 7:00"
        );
        assert_eq!(
            (english.limits.of_hours)(61, 5, &(english.clock.until)(None, "6:00 PM")),
            "61% of these 5 hours, until 6:00 PM"
        );
        assert_eq!(
            (spanish.limits.of_hours)(61, 5, &(spanish.clock.until)(None, "18:00")),
            "61 % de estas 5 horas, hasta las 18:00"
        );
    }

    #[test]
    fn one_is_a_single_hour_in_spanish() {
        let until = texts(Some(Language::Spanish)).clock.until;
        assert_eq!(until(None, "1:00"), "hasta la 1:00");
        assert_eq!(until(Some(6), "1:30 p. m."), "hasta el domingo a la 1:30 p. m.");
        assert_eq!(until(None, "10:00"), "hasta las 10:00");
    }
}
