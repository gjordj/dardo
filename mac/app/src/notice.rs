//! What the app says when something goes wrong: a line for the companion,
//! and all of it for whoever wants to read it.

use dardo_language::{Failed, Told};
use dardo_protocol::ErrorEvent;
use dardo_text::tongue::Tongue;

/// Of the companion's line, in characters.
const LINE: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub short: String,
    pub full: String,
}

impl Notice {
    pub fn new(short: &str, full: impl Into<String>) -> Notice {
        Notice {
            short: cut(short),
            full: full.into(),
        }
    }

    pub fn told(told: Told) -> Notice {
        Notice::new(told.short, told.full)
    }

    /// `why`: without a full stop.
    pub fn failed(failed: Failed, why: &str) -> Notice {
        Notice::new(failed.short, (failed.full)(why))
    }

    /// One that says it all in a line.
    pub fn line(text: &str) -> Notice {
        Notice::new(text, text.trim())
    }

    /// What the brain could not do. Of a model that failed it says first what
    /// the user can do about it.
    pub fn of(error: &ErrorEvent, tongue: Tongue) -> Notice {
        let said = error.message.trim();
        let summary = tongue.pick(match error.code.as_str() {
            "timeout" => ["Took too long, so I stopped", "Tardaba demasiado, así que lo dejo"],
            "stuck" => [
                "Stuck on the same step, so I stopped",
                "No paso de aquí, así que lo dejo",
            ],
            "max_turns" => ["Ran out of steps before finishing", "Demasiados pasos, y no he acabado"],
            "unverified" => [
                "Done, but I could not confirm it",
                "Hecho, pero no lo he podido comprobar",
            ],
            "instant" => ["That command did not run", "Eso no ha funcionado"],
            "agent_acting" => ["Another agent is acting", "Hay otro agente trabajando"],
            "acting_lock" => ["Cannot create the acting lock", "No he podido ponerme a trabajar"],
            "audio" | "audio_busy" | "audio_empty" => ["I could not hear that", "No te he oído bien"],
            "dry_run_only" => ["This model only replays a script", "Este modelo solo repite un guion"],
            _ if said.is_empty() => ["That did not work", "Eso no ha funcionado"],
            _ => [said; 2],
        });
        match said {
            "" => Notice::line(summary),
            _ if said.chars().count() <= LINE => Notice::line(said),
            _ => Notice::new(summary, said),
        }
    }

    /// The companion's line leaves something out.
    pub fn has_more(&self) -> bool {
        self.short != self.full
    }
}

/// On one line, whole words only.
fn cut(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let line = words.join(" ");
    if line.chars().count() <= LINE {
        return line;
    }
    let start: String = line.chars().take(LINE).collect();
    // The last word goes, whole or not: the ellipsis needs its place.
    let whole = start
        .rsplit_once(' ')
        .map_or_else(|| start.chars().take(LINE - 1).collect(), |(whole, _)| whole.to_owned());
    format!("{}…", whole.trim_end_matches([',', ';', ':', '-', '.', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(code: &str, message: &str) -> Notice {
        let error = ErrorEvent {
            code: code.into(),
            message: message.into(),
            speech_fallback: None,
            tried: None,
        };
        Notice::of(&error, Tongue::English)
    }

    #[test]
    fn a_short_message_is_the_line() {
        let notice = told("audio", " No speech heard ");
        assert_eq!(notice, Notice::line("No speech heard"));
        assert!(!notice.has_more());
    }

    #[test]
    fn a_long_one_has_a_line_of_its_own() {
        let why = "The task took longer than 120 seconds: ask for it in smaller parts.";
        let notice = told("timeout", why);
        assert_eq!((&*notice.short, &*notice.full), ("Took too long, so I stopped", why));
        assert!(notice.has_more());
    }

    #[test]
    fn of_a_model_that_failed_the_line_says_what_to_do() {
        let why = "Wait a minute, then try again. OpenAI answered HTTP 429: too many requests.";
        assert_eq!(
            told("error", why),
            Notice::new("Wait a minute, then try again. OpenAI…", why)
        );
    }

    #[test]
    fn there_is_always_something_to_read() {
        assert_eq!(told("error", " "), Notice::line("That did not work"));
        assert_eq!(told("stuck", "").short, "Stuck on the same step, so I stopped");
    }

    #[test]
    fn a_line_is_cut_between_words() {
        for (text, line) in [
            ("two\nlines", "two lines"),
            (
                "exactly forty characters are not cut off",
                "exactly forty characters are not cut off",
            ),
            (
                "one more than forty characters, which is",
                "one more than forty characters, which is",
            ),
            (
                "a line that has to end before, somewhere",
                "a line that has to end before, somewhere",
            ),
            (
                "a line that has to end somewhere, before here",
                "a line that has to end somewhere…",
            ),
            (&"x".repeat(60), &format!("{}…", "x".repeat(39))),
        ] {
            assert_eq!(cut(text), line);
            assert!(cut(text).chars().count() <= LINE);
        }
    }
}
