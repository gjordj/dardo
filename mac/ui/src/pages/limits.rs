//! How much of the user's plan with Claude is used, in words.

use dardo_app::{Used, View};
use dardo_language::texts;

use crate::clock::Clock;
use crate::own::Own;
use crate::page::{Row, line};

/// Of the week.
const WEEK: u32 = 7 * 24;

/// What stands beside the icon, and what that means. `clock`: asked only when there is
/// something.
pub fn beside_the_icon(view: &View, clock: impl FnOnce() -> Clock) -> Option<(String, String)> {
    let Used::So(limit) = view.used else { return None };
    let percent = (texts(view.shown_in).limits.percent)(limit.percent);
    Some((percent, used(view, &clock())?))
}

/// In the panel.
pub fn used_now(view: &View, own: &Own) -> Option<Row> {
    Some(line("Claude").noted(used(view, &own.clock)?))
}

/// "94% of this week, until Monday 7:00".
fn used(view: &View, clock: &Clock) -> Option<String> {
    let Used::So(limit) = view.used else { return None };
    let (texts, until) = (&texts(view.shown_in).limits, clock.until(limit.until));
    Some(match limit.hours {
        WEEK => (texts.of_the_week)(limit.percent, &until),
        hours => (texts.of_hours)(limit.percent, hours, &until),
    })
}

#[cfg(test)]
mod tests {
    use dardo_language::Language;
    use dardo_protocol::brain::Limit;

    use super::*;
    use crate::testing::samples::{NOW, own, ready, used_up};

    #[test]
    fn it_says_which_limit_it_is_and_when_that_begins_anew() {
        // It is Tuesday, 15:04.
        let (week, own) = (used_up(94), own());
        let says = "94% of this week, until Monday 7:00";
        let beside = beside_the_icon(&week, || own.clock);
        assert_eq!(beside, Some(("94%".into(), says.into())));
        let row = used_now(&week, &own).unwrap();
        assert_eq!((&*row.words, &*row.note), ("Claude", says));
        let limit = Limit {
            hours: 5,
            percent: 61,
            until: NOW + 7200.0,
        };
        let hours = View {
            used: Used::So(limit),
            ..ready()
        };
        let note = used_now(&hours, &own).unwrap().note;
        assert_eq!(note, "61% of these 5 hours, until 17:04");
    }

    #[test]
    fn it_is_in_the_language_of_the_windows() {
        let view = View {
            shown_in: Some(Language::Spanish),
            ..used_up(94)
        };
        let clock = Clock {
            language: view.shown_in,
            ..own().clock
        };
        let says = "94 % de esta semana, hasta el lunes a las 7:00";
        assert_eq!(beside_the_icon(&view, || clock), Some(("94 %".into(), says.into())));
    }

    #[test]
    fn nothing_is_said_of_what_nobody_knows() {
        for used in [Used::Unknown, Used::NoPlan] {
            let view = View { used, ..ready() };
            let beside = beside_the_icon(&view, || panic!("nobody has to know what time it is"));
            assert!(beside.is_none() && used_now(&view, &own()).is_none());
        }
    }
}
