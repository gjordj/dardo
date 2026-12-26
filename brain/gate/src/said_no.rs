//! How the reason of a line ends that they said no to, or that nobody let go.

use dardo_language::orders::Why;

pub const NOT_CONFIRMED: &str = " (not confirmed)";
pub const STOPPED: &str = " (stopped by the user)";
pub(crate) const NOBODY_ANSWERED: &str = " (nobody answered)";

/// For the user, as it stands behind a colon: "you said no". `None`: the gate said it by itself, or
/// they said something else than a no.
pub fn who_said_no(reason: &str, says: &Why) -> Option<&'static str> {
    let ends = [
        (NOT_CONFIRMED, says.you_said_no),
        (STOPPED, says.you_stopped_it),
        (NOBODY_ANSWERED, says.you_did_not_answer),
    ];
    ends.into_iter()
        .find(|(end, _)| reason.ends_with(end))
        .map(|(_, who)| who)
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;

    use super::*;

    #[test]
    fn the_end_of_the_reason_says_it() {
        for (reason, who) in [
            ("risk 0.80 >= 0.6 (not confirmed)", Some("you said no")),
            (
                "sends: \"Send\" (the user said no to that) (not confirmed)",
                Some("you said no"),
            ),
            ("sends: \"Send\" (stopped by the user)", Some("you stopped it")),
            (
                "sends: \"Send\" (nobody answered)",
                Some("you were asked, and did not answer"),
            ),
            // A model reads what they said.
            ("sends: \"Send\" (the user said something else)", None),
            // Nobody was asked.
            ("dangerous shell text", None),
            ("sends: \"Plan (not confirmed)\"", None),
            ("", None),
        ] {
            assert_eq!(who_said_no(reason, &ENGLISH.orders.why), who, "{reason}");
        }
    }
}
