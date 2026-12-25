//! How much of the user's plan with Claude is used, in one number.

use dardo_protocol::brain::{Limit, Limits};

/// So long what was said of it holds, in seconds. They use the same plan wherever they
/// use Claude, and Dardo hears nothing of that.
const HOLDS: f64 = 3600.0;

/// How much of their plan with Claude is used.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Used {
    /// Nobody has said it, or not lately. Or they do not want to see it.
    #[default]
    Unknown,
    /// There is no such plan: somebody else thinks, or a key pays.
    NoPlan,
    /// Of the limit that stops them first.
    So(Limit),
}

impl Used {
    /// `now`: in seconds since 1970.
    pub fn of(limits: &Limits, now: f64) -> Used {
        if limits.all.is_empty() {
            return Used::NoPlan;
        }
        let holds = (now - limits.at).abs() < HOLDS;
        let left = limits.all.iter().filter(|limit| holds && now < limit.until);
        // Of two that are as near to their end, the longer one stops them for longer.
        let first = left.max_by(|a, b| a.percent.cmp(&b.percent).then(a.until.total_cmp(&b.until)));
        first.map_or(Used::Unknown, |limit| Used::So(*limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_790_000_000.0;
    const HOUR: f64 = 3600.0;

    fn limit(hours: u32, percent: u32, until: f64) -> Limit {
        Limit { hours, percent, until }
    }

    /// Hours and percent of the one that is shown.
    fn shown(at: f64, all: &[Limit]) -> Option<(u32, u32)> {
        let all = all.to_vec();
        match Used::of(&Limits { at, all }, NOW) {
            Used::So(limit) => Some((limit.hours, limit.percent)),
            Used::NoPlan => panic!("there is one"),
            Used::Unknown => None,
        }
    }

    #[test]
    fn it_is_the_one_that_stops_them_first() {
        let week = |percent| limit(168, percent, NOW + 50.0 * HOUR);
        let hours = |percent| limit(5, percent, NOW + 2.0 * HOUR);
        assert_eq!(shown(NOW, &[week(94)]), Some((168, 94)));
        assert_eq!(shown(NOW, &[hours(61), week(30)]), Some((5, 61)));
        assert_eq!(shown(NOW, &[hours(30), week(61)]), Some((168, 61)));
        for all in [[hours(100), week(100)], [week(100), hours(100)]] {
            assert_eq!(shown(NOW, &all), Some((168, 100)), "it is the one that lasts");
        }
    }

    #[test]
    fn none_is_shown_after_the_hour_at_which_it_begins_anew() {
        let over = limit(5, 94, NOW);
        assert_eq!(shown(NOW, &[over]), None);
        assert_eq!(shown(NOW, &[over, limit(168, 12, NOW + 1.0)]), Some((168, 12)));
    }

    #[test]
    fn an_old_number_is_none() {
        let week = [limit(168, 94, NOW + 50.0 * HOUR)];
        assert_eq!(shown(NOW - HOUR + 1.0, &week), Some((168, 94)));
        assert_eq!(shown(NOW - HOUR, &week), None);
        // A clock that was put right since then.
        assert_eq!(shown(NOW + 2.0 * HOUR, &week), None);
    }

    #[test]
    fn whoever_has_no_plan_is_told_so() {
        let none = |at| Used::of(&Limits { at, all: vec![] }, NOW);
        assert_eq!((none(NOW), none(NOW - 9.0 * HOUR)), (Used::NoPlan, Used::NoPlan));
        assert_eq!(Used::default(), Used::Unknown);
    }
}
