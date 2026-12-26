//! How much of the user's plan with Claude is used, in words.

use dardo_app::{Used, View};
use dardo_language::limits::Texts;
use dardo_language::texts;
use dardo_protocol::brain::Limit;

use crate::clock::Clock;
use crate::own::Own;
use crate::page::{Row, line};

/// Of the week.
const WEEK: u32 = 7 * 24;

/// What stands beside the icon, and what that means. `clock`: asked only when there is
/// something.
pub fn beside_the_icon(view: &View, clock: impl FnOnce() -> Clock) -> Option<(String, String)> {
    let Used::So(limit) = view.used else { return None };
    let texts = &texts(view.shown_in).limits;
    let percent = texts.percent(&limit.percent.to_string());
    Some((percent, in_words(&limit, texts, &clock())))
}

/// In the panel. All of the words have no room there: the pointer has them.
pub fn used_now(view: &View, own: &Own) -> Option<Row> {
    let Used::So(limit) = view.used else { return None };
    let texts = &texts(view.shown_in).limits;
    let used = texts.used(&limit.percent.to_string(), &own.clock.until(limit.until));
    Some(line("Claude").noted(used).hinted(in_words(&limit, texts, &own.clock)))
}

/// "Claude usage: 94% of this week, until Monday 07:00".
fn in_words(limit: &Limit, texts: &Texts, clock: &Clock) -> String {
    let (percent, until) = (limit.percent.to_string(), clock.until(limit.until));
    match limit.hours {
        WEEK => texts.of_the_week(&percent, &until),
        hours => texts.of_hours(hours.into(), &percent, &until),
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;

    use super::*;
    use crate::testing::samples::{NOW, own, ready, used_up};

    /// Beside the icon and for the pointer there, and in the panel and for the pointer
    /// there.
    fn shown(view: &View) -> [String; 4] {
        let mut own = own();
        own.clock.language = view.shown_in;
        let (beside, words) = beside_the_icon(view, || own.clock).unwrap();
        let row = used_now(view, &own).unwrap();
        assert_eq!(row.words, "Claude");
        [beside, words, row.note, row.tip]
    }

    #[test]
    fn it_says_which_limit_it_is_and_when_that_begins_anew() {
        // It is Tuesday, 15:04.
        let words = "Claude usage: 94% of this week, until Monday 07:00";
        assert_eq!(
            shown(&used_up(94)),
            ["94%", words, "94% used, until Monday 07:00", words]
        );
        let limit = Limit {
            hours: 5,
            percent: 61,
            until: NOW + 7200.0,
        };
        let hours = View {
            used: Used::So(limit),
            ..ready()
        };
        let words = "Claude usage: 61% of these 5 hours, until 17:04";
        assert_eq!(shown(&hours), ["61%", words, "61% used, until 17:04", words]);
    }

    #[test]
    fn it_is_in_the_language_of_the_windows() {
        let view = View {
            shown_in: Written::of("es"),
            ..used_up(94)
        };
        let words = "Uso de Claude: 94 % de esta semana, hasta el lunes a las 7:00";
        let used = "94 % usado, hasta el lunes a las 7:00";
        assert_eq!(shown(&view), ["94 %", words, used, words]);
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
