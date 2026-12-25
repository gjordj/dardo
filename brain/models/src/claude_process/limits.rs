//! What Claude Code says of the user's plan: how much of each limit is used, and when
//! it begins anew.
//!
//! It says that in its stream, after an answer, when something of it has changed. The
//! form can be another one with any version, so what nobody knows here is as if it had
//! not been said.

use std::time::{SystemTime, UNIX_EPOCH};

use dardo_kernel::{Limit, Limits};
use serde_json::Value;

const FIVE_HOURS: u32 = 5;
const WEEK: u32 = 7 * 24;

/// Those that hold for every model, by the names that they have in the list of all.
const OF_ALL: [(&str, u32); 2] = [("five_hour", FIVE_HOURS), ("seven_day", WEEK)];
/// Some models have a week of their own. It is only named to who asked one of them.
const OF_THIS_ONE: [&str; 3] = ["seven_day_opus", "seven_day_sonnet", "seven_day_overage_included"];

/// So much later than it can be a limit may begin anew, in seconds: clocks differ.
const SLACK: f64 = 3600.0;

/// What one Claude Code has said of the plan last.
#[derive(Default)]
pub struct Told(Vec<Limit>);

impl Told {
    /// What is known since this line. An answer that says nothing of the plan says that
    /// it is as before.
    pub fn hears(&mut self, line: &Value, now: f64) -> Option<Limits> {
        match line["type"].as_str()? {
            "rate_limit_event" => self.0 = in_the_stream(&line["rate_limit_info"], now),
            "result" if line["is_error"] == false => {}
            _ => return None,
        }
        let all = self.0.clone();
        (!all.is_empty()).then_some(Limits { at: now, all })
    }
}

fn in_the_stream(info: &Value, now: f64) -> Vec<Limit> {
    let every = &info["unifiedWindows"];
    let of_all = OF_ALL.map(|(name, hours)| {
        let one = &every[name];
        limit(hours, one["utilization"].as_f64(), one["resetsAt"].as_f64(), now)
    });
    // Older versions name only the one that counts now, and how much of it is used once
    // that is a lot.
    let name = info["rateLimitType"].as_str().unwrap_or_default();
    let known = OF_ALL.into_iter().chain(OF_THIS_ONE.map(|name| (name, WEEK)));
    let used = match info["status"].as_str() {
        Some("rejected") => Some(1.0),
        _ => info["utilization"].as_f64(),
    };
    let named = known
        .into_iter()
        .find(|(known, _)| *known == name)
        .and_then(|(_, hours)| limit(hours, used, info["resetsAt"].as_f64(), now));
    let mut all: Vec<Limit> = of_all.into_iter().chain([named]).flatten().collect();
    all.dedup();
    all
}

/// `used`: as a part of one. `None`: that cannot be, or is over.
fn limit(hours: u32, used: Option<f64>, until: Option<f64>, now: f64) -> Option<Limit> {
    let (used, until) = used.zip(until)?;
    let longest = f64::from(hours) * 3600.0 + SLACK;
    let is_one = (0.0..=2.0).contains(&used) && until > now && until - now <= longest;
    is_one.then(|| Limit {
        hours,
        percent: percent(used),
        until,
    })
}

/// 100 only where nothing is left. 0.29 is a little less than that in a computer.
fn percent(used: f64) -> u32 {
    ((used * 100.0 + 1e-6) as u32).min(100)
}

/// In seconds since 1970.
pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const NOW: f64 = 1_790_000_000.0;
    const MONDAY: f64 = NOW + 3.0 * 86_400.0;
    const SOON: f64 = NOW + 9000.0;

    /// Each of them as hours, percent and when it begins anew.
    fn read(info: Value) -> Vec<(u32, u32, f64)> {
        let line = json!({"type": "rate_limit_event", "rate_limit_info": info});
        let limits = Told::default().hears(&line, NOW);
        let all = limits.map(|limits| {
            assert_eq!(limits.at, NOW);
            limits.all
        });
        let all = all.unwrap_or_default().into_iter();
        all.map(|one| (one.hours, one.percent, one.until)).collect()
    }

    /// As Claude Code 2.1.356 writes it for a plan with a week and no more.
    fn week(used: f64) -> Value {
        json!({
            "status": "allowed", "resetsAt": MONDAY, "rateLimitType": "seven_day", "overageStatus": "rejected",
            "overageDisabledReason": "org_level_disabled", "isUsingOverage": false,
            "unifiedWindows": {"seven_day": {"utilization": used, "resetsAt": MONDAY, "status": "allowed"}},
            "usageScopes": {"others": {"x1": {"utilization": 0.02, "resets_at": MONDAY, "at_limit": false}}},
        })
    }

    #[test]
    fn it_says_how_much_of_the_week_is_used() {
        for (used, percent) in [
            (0.0, 0),
            (0.05, 5),
            (0.29, 29),
            (0.94, 94),
            (0.999, 99),
            (1.0, 100),
            (1.04, 100),
        ] {
            assert_eq!(read(week(used)), [(168, percent, MONDAY)], "{used}");
        }
    }

    #[test]
    fn a_plan_can_have_five_hours_too() {
        let info = json!({
            "status": "allowed", "resetsAt": SOON, "rateLimitType": "five_hour",
            "unifiedWindows": {
                "five_hour": {"utilization": 0.61, "resetsAt": SOON},
                "seven_day": {"utilization": 0.3, "resetsAt": MONDAY},
                "nine_day": {"utilization": 0.99, "resetsAt": MONDAY},
            },
        });
        assert_eq!(read(info), [(5, 61, SOON), (168, 30, MONDAY)]);
    }

    /// They say so much only once a lot is used, or all.
    #[test]
    fn older_versions_name_only_the_one_that_counts() {
        let old = |status: &str, name: &str, used: Value| {
            let mut info = json!({"status": status, "resetsAt": SOON, "rateLimitType": name});
            if used != Value::Null {
                info["utilization"] = used;
            }
            read(info)
        };
        assert_eq!(old("allowed", "five_hour", Value::Null), []);
        assert_eq!(old("allowed_warning", "five_hour", json!(0.91)), [(5, 91, SOON)]);
        assert_eq!(old("rejected", "five_hour", Value::Null), [(5, 100, SOON)]);
        assert_eq!(old("allowed_warning", "seven_day_opus", json!(0.8)), [(168, 80, SOON)]);
        // Who has used up a plan can go on for money. That is no part of the plan.
        assert_eq!(old("allowed_warning", "overage", json!(0.8)), []);
    }

    #[test]
    fn a_form_that_nobody_knows_says_nothing() {
        let with = |used: Value, until: Value| {
            let mut info = week(0.5);
            info["unifiedWindows"]["seven_day"] = json!({"utilization": used, "resetsAt": until});
            read(info)
        };
        assert_eq!(with(json!(0.5), json!(MONDAY)), [(168, 50, MONDAY)]);
        for (used, until) in [
            (json!(94), json!(MONDAY)),
            (json!(-0.1), json!(MONDAY)),
            (json!("94%"), json!(MONDAY)),
            (Value::Null, json!(MONDAY)),
            (json!(0.5), Value::Null),
            (json!(0.5), json!("Monday")),
            (json!(0.5), json!(MONDAY * 1000.0)),
            // It has begun anew meanwhile.
            (json!(0.5), json!(NOW)),
        ] {
            assert_eq!(with(used.clone(), until.clone()), [], "{used}, {until}");
        }
        for info in [Value::Null, json!([]), json!("x"), json!({"unifiedWindows": [1]})] {
            assert_eq!(read(info.clone()), [], "{info}");
        }
    }

    #[test]
    fn an_answer_without_a_word_of_it_says_that_it_is_as_before() {
        let mut told = Told::default();
        let done = json!({"type": "result", "is_error": false});
        assert_eq!(told.hears(&done, NOW), None, "nobody has said anything yet");
        let event = json!({"type": "rate_limit_event", "rate_limit_info": week(0.94)});
        let all = told.hears(&event, NOW).unwrap().all;
        let later = NOW + 60.0;
        assert_eq!(told.hears(&done, later), Some(Limits { at: later, all }));
        for other in [
            json!({"type": "result", "is_error": true}),
            json!({"type": "user"}),
            json!({}),
        ] {
            assert_eq!(told.hears(&other, later), None, "{other}");
        }
        let unknown = json!({"type": "rate_limit_event", "rate_limit_info": {"status": "?"}});
        assert_eq!(told.hears(&unknown, later), None);
        assert_eq!(told.hears(&done, later), None, "nor does it say the last one it knew");
    }
}
