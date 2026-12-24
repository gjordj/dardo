//! One order, as the record has it: what the user said, or another program, what
//! was done for it, and how it ended.

use std::fmt;

use dardo_kernel::Look;
use dardo_lines::verb_of;
use dardo_planner::line_on;
use dardo_protocol::brain::{By, End, Order, OrderBegan, OrderLine};
use serde::{Deserialize, Serialize};

use crate::{Moment, kept};

/// Lines that do something in an app begin so.
const ACTS: [&str; 12] = [
    "cancel", "click", "double", "drag", "focus", "hold", "open", "press", "release", "scroll", "tab", "type",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// When it was said, to the last sound of it, or typed.
    pub at: Moment,
    /// In their words, as they were understood. Empty: they said none.
    pub said: String,
    pub by: By,
    /// See [`Order::who`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    /// The app in front then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    pub did: Vec<Did>,
    pub ended: End,
    /// Why it ended so, when somebody said it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    pub ms: Times,
    /// So long it was from when they began to talk until a model got their
    /// words, in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk_ms: Option<i64>,
    /// So much of what that model saw had changed since they began, in
    /// millionths of the screen. `None`: nobody can say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
}

/// In milliseconds after [`Entry::at`]. `None`: it did not come to that.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Times {
    /// Their words were understood.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<i64>,
    /// A model was asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<i64>,
    /// Its first letters came.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letters: Option<i64>,
    /// The first line that does something was done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<i64>,
    /// So long of that they were asked whether it may.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waited: Option<i64>,
    /// It was over.
    pub end: i64,
}

/// A line of the model, and what came of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Did {
    line: String,
    /// As the model wrote it, when it named by its words what was found at these
    /// pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wrote: Option<String>,
    /// What it acted on, as its app calls it.
    #[serde(skip_serializing_if = "Option::is_none")]
    on: Option<String>,
    how: String,
    /// When that was known, in milliseconds after [`Entry::at`].
    ms: i64,
    /// See [`OrderLine::seen`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seen: Option<String>,
    /// How the screen took it, each time that somebody waited for that.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    looks: Vec<Look>,
}

impl Entry {
    /// Without what nobody may read later. The lines are so from the start.
    pub(crate) fn tidied(self) -> Entry {
        let said = kept::words(&self.said);
        // Whoever tells why may repeat what they said.
        let tidied = match kept::is_count(&said) {
            true => |why: &str, _: &str| kept::counted(why),
            false => kept::why,
        };
        Entry {
            why: self.why.map(|why| tidied(&why, &said)),
            said,
            app: self.app.map(|app| kept::on(&app)),
            ..self
        }
    }
}

/// What the app hears while it goes on. `at`, `said` and `who`: as in its
/// [`Entry`].
pub fn began(at: &Moment, said: &str, who: Option<&str>) -> OrderBegan {
    OrderBegan {
        at: at.since_1970(),
        said: kept::words(said),
        who: who.map(String::from),
    }
}

/// As the app hears of it, whether it is kept or not: without what only the
/// record is for.
impl From<Entry> for Order {
    fn from(entry: Entry) -> Order {
        let entry = entry.tidied();
        let line = |did: Did| OrderLine {
            line: did.line,
            wrote: did.wrote,
            on: did.on,
            how: did.how,
            after_ms: did.ms,
            seen: did.seen,
        };
        Order {
            at: entry.at.since_1970(),
            said: entry.said,
            by: entry.by,
            who: entry.who,
            app: entry.app,
            did: entry.did.into_iter().map(line).collect(),
            ended: entry.ended,
            why: entry.why,
            took_ms: entry.ms.end,
        }
    }
}

impl Did {
    /// What was typed is only counted, from here on.
    pub fn ran(line: &str, on: Option<&str>, ms: i64) -> Did {
        Did {
            line: kept::line(line),
            wrote: None,
            on: on.map(kept::on),
            how: OrderLine::OK.into(),
            ms,
            seen: None,
            looks: vec![],
        }
    }

    pub fn did_not_run(line: &str, why: &str, ms: i64) -> Did {
        Did {
            line: kept::line(line),
            wrote: None,
            on: None,
            how: kept::how(line, why),
            ms,
            seen: None,
            looks: vec![],
        }
    }

    /// `line`: with the words of what it looked for. `None`: it said the place.
    pub fn written_as(self, line: Option<&str>) -> Did {
        Did {
            wrote: line.map(kept::line),
            ..self
        }
    }

    /// Nothing on the screen changed after it.
    pub fn changed_nothing(&mut self) {
        if self.worked() {
            self.how = OrderLine::NOTHING_CHANGED.into();
        }
    }

    pub fn looked(&mut self, look: Look) {
        self.looks.push(look);
    }

    /// `picture`: of what it opened, by its path.
    pub fn shows(&mut self, picture: Option<String>) {
        self.seen = picture;
    }

    /// As far as anybody knows.
    pub fn worked(&self) -> bool {
        self.how == OrderLine::OK
    }

    /// When that was known, in milliseconds after [`Entry::at`].
    pub fn ms(&self) -> i64 {
        self.ms
    }

    pub(crate) fn line(&self) -> &str {
        &self.line
    }

    pub(crate) fn how(&self) -> &str {
        &self.how
    }

    pub(crate) fn left_all_as_it_was(&self) -> bool {
        self.how == OrderLine::NOTHING_CHANGED
    }

    /// It is for an app.
    pub fn acts(&self) -> bool {
        verb_of(&self.line).is_some_and(|verb| ACTS.contains(&&*verb))
    }
}

/// `click 640 212 on button "Reply" (ok)`, as a task says it.
impl fmt::Display for Did {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", line_on(&self.line, self.on.as_deref()), self.how)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = concat!(
        r#"{"at":"2026-12-23T00:41:07.123+01:00","said":"tell Ada that I am late","by":"voice","app":"Mail","#,
        r#""did":[{"line":"click 640 212","wrote":"click @\"Reply\"","on":"button \"Reply\"","how":"ok","ms":1104,"#,
        r#""looks":[{"first":80,"last":210,"look":360,"then":0.02}]},"#,
        r#"{"line":"type (9 letters)","how":"error: no_echo","ms":1420}],"#,
        r#""ended":"stopped by Esc","ms":{"words":310,"request":322,"letters":870,"action":1090,"end":2410},"#,
        r#""talk_ms":2300,"changed":1250}"#
    );

    fn entry() -> Entry {
        let click = Did::ran("click 640 212", Some("button \"Reply\""), 1104);
        let mut click = click.written_as(Some("click @\"Reply\""));
        click.looked(Look {
            first: Some(80),
            last: Some(210),
            look: 360,
            then: Some(0.02),
        });
        Entry {
            at: "2026-12-23T00:41:07.123+01:00".parse().unwrap(),
            said: "tell Ada that I am late".into(),
            by: By::Voice,
            who: None,
            app: Some("Mail".into()),
            did: vec![click, Did::did_not_run("type \"I am late\"", "error: no_echo", 1420)],
            ended: End::ByEsc,
            why: None,
            ms: Times {
                words: Some(310),
                request: Some(322),
                letters: Some(870),
                action: Some(1090),
                waited: None,
                end: 2410,
            },
            talk_ms: Some(2300),
            changed: Some(1250),
        }
    }

    #[test]
    fn an_order_is_one_line_that_a_person_can_read() {
        assert_eq!(serde_json::to_string(&entry()).unwrap(), LINE);
        assert_eq!(serde_json::from_str::<Entry>(LINE).unwrap(), entry());
        assert_eq!(entry().tidied(), entry());
        let short = r#"{"at":"2026-12-23T00:41:07.123+01:00","said":"","by":"typed","did":[],"ended":"went on","ms":{"end":7}}"#;
        let read: Entry = serde_json::from_str(short).unwrap();
        assert_eq!((read.ended, read.ms.words), (End::WentOn, None));
        assert_eq!(serde_json::to_string(&read).unwrap(), short);
    }

    #[test]
    fn it_says_which_other_program_asked() {
        let line = r#"{"at":"2026-12-23T00:41:07.123+01:00","said":"open the budget","by":"typed","who":"Claude Code","did":[],"ended":"done","ms":{"end":7}}"#;
        let entry: Entry = serde_json::from_str(line).unwrap();
        assert_eq!(serde_json::to_string(&entry).unwrap(), line);
        let began = began(&entry.at, &entry.said, entry.who.as_deref());
        assert_eq!(
            (&*began.said, began.who.as_deref()),
            ("open the budget", Some("Claude Code"))
        );
        assert_eq!(Order::from(entry).who, began.who);
    }

    #[test]
    fn a_line_reads_as_in_a_task() {
        let ran = Did::ran("click 1 2", Some("button \"Reply\""), 5);
        assert_eq!(ran.to_string(), "click 1 2 on button \"Reply\" (ok)");
        let refused = Did::did_not_run("click 1 2", "denied: no", 5);
        assert_eq!(refused.to_string(), "click 1 2 (denied: no)");
    }

    #[test]
    fn a_line_that_ran_and_changed_nothing_did_not_work() {
        let mut ran = Did::ran("click 1 2", None, 5);
        assert!(ran.worked());
        ran.changed_nothing();
        assert_eq!((ran.worked(), ran.how.as_str()), (false, "nothing changed"));
        let mut refused = Did::did_not_run("click 1 2", "denied: no", 5);
        refused.changed_nothing();
        assert_eq!((refused.worked(), refused.how.as_str()), (false, "denied: no"));
    }

    #[test]
    fn what_somebody_else_wrote_is_tidied_too() {
        let messy = Entry {
            said: " the key is https://a.example/?key=abcdefgh12 ".into(),
            app: Some("  Mail \n ".into()),
            why: Some("it says \"4711\"".into()),
            ..entry()
        };
        let tidy = messy.tidied();
        assert_eq!(tidy.said, "the key is https://a.example/?key=[redacted]");
        assert_eq!(tidy.app.unwrap(), "Mail");
        assert_eq!(tidy.why.unwrap(), "it says (4 letters)");
        let secret = Entry {
            said: "my pin is 4711".into(),
            why: Some("“my pin is 4711” did not run".into()),
            ..entry()
        };
        let tidy = secret.tidied();
        assert_eq!(tidy.said, "(14 letters)");
        assert_eq!(tidy.why.as_deref(), Some("(28 letters)"));
        assert_eq!(tidy.clone().tidied(), tidy, "a second time changes nothing");
    }

    #[test]
    fn the_app_hears_what_was_said_and_done_and_no_secret() {
        let order = Order::from(Entry {
            said: " my pin is 4711 ".into(),
            why: Some("“my pin is 4711” did not run".into()),
            ..entry()
        });
        let line = |line: &str, how: &str, after_ms: i64| OrderLine {
            line: line.into(),
            wrote: None,
            on: None,
            how: how.into(),
            after_ms,
            seen: None,
        };
        let click = OrderLine {
            wrote: Some("click @\"Reply\"".into()),
            on: Some("button \"Reply\"".into()),
            ..line("click 640 212", "ok", 1104)
        };
        let expected = Order {
            at: 1_797_982_867.123,
            said: "(14 letters)".into(),
            by: By::Voice,
            who: None,
            app: Some("Mail".into()),
            did: vec![click, line("type (9 letters)", "error: no_echo", 1420)],
            ended: End::ByEsc,
            why: Some("(28 letters)".into()),
            took_ms: 2410,
        };
        assert_eq!(order, expected);
    }
}
