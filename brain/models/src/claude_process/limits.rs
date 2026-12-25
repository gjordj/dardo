//! What Claude Code says of the user's plan: how much of each limit is used, and when
//! it begins anew.
//!
//! It says that in its stream, after an answer, when something of it has changed, and
//! when somebody asks. The form can be another one with any version, so what nobody
//! knows here is as if it had not been said.

use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use dardo_kernel::{Limit, Limits};
use regex::Regex;
use serde_json::Value;

const FIVE_HOURS: u32 = 5;
const WEEK: u32 = 7 * 24;

/// Those that hold for every model, by the names that they have in the list of all.
const OF_ALL: [(&str, u32); 2] = [("five_hour", FIVE_HOURS), ("seven_day", WEEK)];
/// Some models have a week of their own. The stream names it only to who asked one of
/// them.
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

/// What it answers when it is asked, where all of them have a name. `models`: those that
/// somebody uses here, since some have a week of their own.
pub fn asked(answer: &Value, models: &[&str], now: f64) -> Option<Limits> {
    let every = &answer["rate_limits"];
    let is_used = |model: &str| !model.is_empty() && models.iter().any(|name| name.contains(model));
    let of_all = OF_ALL.map(|(name, hours)| (hours, &every[name]));
    let of_one = OF_THIS_ONE
        .iter()
        .filter(|name| is_used(name.trim_start_matches("seven_day_")));
    let others = every["model_scoped"].as_array().into_iter().flatten();
    let of_others = others.filter(|one| is_used(&one["display_name"].as_str().unwrap_or_default().to_lowercase()));
    let weeks = of_one.map(|name| &every[*name]).chain(of_others).map(|one| (WEEK, one));
    let all = of_all.into_iter().chain(weeks).filter_map(|(hours, one)| {
        // Here it is in percent, and not a part of one.
        let used = one["utilization"].as_f64().map(|percent| percent / 100.0);
        limit(hours, used, one["resets_at"].as_str().and_then(moment), now)
    });
    let all: Vec<Limit> = all.collect();
    // With a plan it can be, too, that nobody may know them.
    let has_no_plan = answer["rate_limits_available"] == false && answer["subscription_type"].is_null();
    (has_no_plan || !all.is_empty()).then_some(Limits { at: now, all })
}

/// `2026-12-28T06:00:00.25+01:00`, or with a `Z`, in seconds since 1970.
fn moment(text: &str) -> Option<f64> {
    static MOMENT: LazyLock<Regex> = LazyLock::new(|| {
        let (date, time) = (
            "([0-9]{4})-([0-9]{2})-([0-9]{2})",
            r"([0-9]{2}):([0-9]{2}):([0-9]{2})(?:\.[0-9]+)?",
        );
        let zone = "(?:Z|([+-])([0-9]{2}):([0-9]{2}))";
        Regex::new(&format!("^{date}T{time}{zone}$")).expect("a constant")
    });
    let parts = MOMENT.captures(text)?;
    let number = |at| {
        parts
            .get(at)
            .map_or(0, |part| part.as_str().parse::<i64>().expect("digits"))
    };
    let minutes = |hours, minutes| number(hours) * 60 + number(minutes);
    let is_behind = parts.get(7).is_some_and(|sign| sign.as_str() == "-");
    let ahead = if is_behind { -minutes(8, 9) } else { minutes(8, 9) };
    let since = days(number(1), number(2), number(3)) * 24 * 60 + minutes(4, 5) - ahead;
    Some((since * 60 + number(6)) as f64)
}

/// Since 1970. Counted in years that begin in March, so the leap day is the last one.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 719_469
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

    /// Of what it answers, for whoever uses `model`: hours, percent and when it begins
    /// anew.
    fn answered(limits: Value, model: &str) -> Vec<(u32, u32, f64)> {
        let answer = json!({"subscription_type": "max", "rate_limits_available": true, "rate_limits": limits});
        let limits = asked(&answer, &[model], NOW).map(|limits| {
            assert_eq!(limits.at, NOW);
            limits.all
        });
        let all = limits.unwrap_or_default().into_iter();
        all.map(|one| (one.hours, one.percent, one.until)).collect()
    }

    // 1,790,000,000 seconds after 1970, two and a half hours later, and three days.
    const NOW_THERE: &str = "2026-09-21T14:13:20Z";
    const SOON_THERE: &str = "2026-09-21T16:43:20.123456+00:00";
    const MONDAY_THERE: &str = "2026-09-24T16:13:20.000+02:00";

    #[test]
    fn it_says_all_of_them_when_it_is_asked() {
        let one =
            |used: Value, until: &str| json!({"utilization": used, "utilization_precise": 7.5, "resets_at": until});
        let all = json!({
            "five_hour": one(json!(61), SOON_THERE),
            "seven_day": one(json!(94.0), MONDAY_THERE),
            "seven_day_oauth_apps": one(json!(99), MONDAY_THERE),
            "seven_day_opus": one(json!(12), MONDAY_THERE),
            "seven_day_sonnet": null,
            "model_scoped": [
                {"display_name": "Fable", "utilization": 88, "resets_at": MONDAY_THERE},
                {"display_name": "", "utilization": 77, "resets_at": MONDAY_THERE},
            ],
            "extra_usage": {"is_enabled": true, "monthly_limit": null, "used_credits": 3, "utilization": 100},
        });
        let of_all: [(u32, u32, f64); 2] = [(5, 61, SOON), (168, 94, MONDAY)];
        assert_eq!(answered(all.clone(), "claude-sonnet-5-6"), of_all);
        for (model, percent) in [("claude-opus-5-6", 12), ("claude-fable-5-2", 88)] {
            let [hours, week] = of_all;
            assert_eq!(
                answered(all.clone(), model),
                [hours, week, (168, percent, MONDAY)],
                "{model}"
            );
        }
        for unknown in [
            Value::Null,
            json!({"seven_day": {"utilization": null, "resets_at": MONDAY_THERE}}),
            json!({"seven_day": {"utilization": 94, "resets_at": null}}),
            json!({"seven_day": {"utilization": 94, "resets_at": "Monday"}}),
            json!({"seven_day": {"utilization": 94, "resets_at": NOW_THERE}}),
            json!({"seven_day": 94, "model_scoped": 5}),
        ] {
            assert_eq!(answered(unknown.clone(), "claude-sonnet-5-6"), [], "{unknown}");
        }
    }

    #[test]
    fn with_a_key_there_is_no_plan() {
        let said = |plan: Value, is_there: Value| {
            let answer = json!({"subscription_type": plan, "rate_limits_available": is_there, "rate_limits": null});
            asked(&answer, &["claude-sonnet-5-6"], NOW)
        };
        let none = Limits { at: NOW, all: vec![] };
        assert_eq!(said(Value::Null, json!(false)), Some(none));
        assert_eq!(
            said(json!("max"), json!(false)),
            None,
            "there is one, and nobody may know"
        );
        assert_eq!(said(Value::Null, Value::Null), None);
        assert_eq!(asked(&Value::Null, &[], NOW), None);
    }

    #[test]
    fn a_moment_is_the_same_wherever_it_is_written() {
        for (text, seconds) in [
            (NOW_THERE, NOW),
            ("2026-09-21T09:43:20-04:30", NOW),
            ("2024-02-29T00:00:00+00:00", 1_709_164_800.0),
            ("2027-01-01T00:00:00Z", 1_798_761_600.0),
            ("1970-01-01T00:00:01Z", 1.0),
        ] {
            assert_eq!(moment(text), Some(seconds), "{text}");
        }
        for text in [
            "",
            "Monday",
            "2026-09-21",
            "2026-09-21T14:13:20",
            "x2026-09-21T14:13:20Z",
            "2026-09-21T14:13:20Zz",
        ] {
            assert_eq!(moment(text), None, "{text}");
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
