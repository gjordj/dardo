//! The window with the list of its pages at the left, and what is on them. What one
//! can say, and what each version brought, is long and has files of its own.

pub struct Texts {
    /// What VoiceOver calls the list.
    pub pages: &'static str,

    pub learn: &'static str,
    pub say: &'static str,
    pub news: &'static str,

    pub yours: &'static str,
    pub my_words: &'static str,
    pub shortcuts: &'static str,
    pub history: &'static str,

    pub settings: &'static str,
    pub general: &'static str,
    pub before_it_acts: &'static str,
    pub privacy: &'static str,

    // Under the list.
    pub up_to_date: fn(version: &str) -> String,
    /// Nobody could find out whether there is a newer one.
    pub not_checked: fn(version: &str) -> String,
    pub updating: fn(newer: &str) -> String,
    /// It does not come by itself, and a press gets it.
    pub is_out: fn(newer: &str) -> String,
    pub home: &'static str,

    // In the field at the right of the title, and what VoiceOver calls that.
    pub search: &'static str,
    pub search_say: &'static str,
    pub search_history: &'static str,
    pub back: &'static str,

    // General.
    pub microphone: &'static str,
    pub system_default: &'static str,
    pub not_connected: &'static str,
    pub text_size: &'static str,
    pub standard: &'static str,
    pub large: &'static str,
    pub extra_large: &'static str,
    pub at_login: &'static str,
    /// As macOS calls its own settings.
    pub approve_login: &'static str,
    pub programs: &'static str,
    pub add: &'static str,
    pub add_to_claude: &'static str,
    pub added: &'static str,
    pub arrow: &'static str,
    pub in_screenshots: &'static str,
    pub language: &'static str,
    pub as_this_mac: &'static str,

    // Before it acts.
    pub when_it_acts: &'static str,
    pub count_down: &'static str,
    pub ask_me: &'static str,
    pub at_once: &'static str,
    pub to_cancel: &'static str,
    pub seconds: fn(seconds: u8) -> String,
    pub without_asking: &'static str,
    pub sends: &'static str,
    pub pays: &'static str,
    pub how_it_pays: &'static str,
    pub signs_in: &'static str,

    // Privacy.
    pub keep: &'static str,
    pub pictures: &'static str,
    pub record: &'static str,
    /// Less than one is none.
    pub recorded: fn(minutes: u64) -> String,
    pub delete_recorded: &'static str,
    pub what_is_sent: &'static str,
    pub read: &'static str,
    pub read_what_is_sent: &'static str,

    // My words, and the shortcuts.
    pub add_a_word: &'static str,
    pub add_a_shortcut: &'static str,
    pub shortcut_like: &'static str,
    pub write_like: fn(example: &str) -> String,
    pub numbers: &'static str,
    pub that_tab: &'static str,
    /// Words that one says.
    pub quoted: fn(words: &str) -> String,
    pub change_it: &'static str,
    pub remove: fn(it: &str) -> String,

    // The history, and one thing that they asked for.
    pub you_asked_for: &'static str,
    pub nothing_yet: &'static str,
    pub none_found: &'static str,
    pub delete_all: &'static str,
    pub deletes_all: &'static str,
    pub delete: &'static str,
    pub cancel: &'static str,
    pub copy: &'static str,
    pub rehearse: &'static str,
    /// By another program.
    pub was_asked: &'static str,
    pub was_said: &'static str,
    pub was_typed: &'static str,
    /// It had to wait, and went on by itself.
    pub went_on: &'static str,
    /// `app`: the one that was in front then.
    pub when: fn(day: &str, time: &str, app: Option<&str>) -> String,
    pub took: &'static str,
}

#[cfg(test)]
mod tests {
    use crate::WRITTEN;

    #[test]
    fn one_is_said_as_one() {
        for (language, texts) in WRITTEN {
            let [less, one, more] = [0, 1, 14].map(texts.window.recorded);
            assert!(!less.contains('0'), "{language:?}: {less}");
            assert!(
                one.starts_with("1 ") && more.starts_with("14 "),
                "{language:?}: {one}, {more}"
            );
            assert_ne!(one[2..], more[3..], "{language:?}");
            let [one, more] = [1, 3].map(texts.window.seconds);
            assert!(
                one.starts_with("1 ") && more.starts_with("3 "),
                "{language:?}: {one}, {more}"
            );
            assert_ne!(one[2..], more[2..], "{language:?}");
        }
    }

    #[test]
    fn an_app_is_named_only_when_one_was_in_front() {
        for (language, texts) in WRITTEN {
            let when = |app| (texts.window.when)("Today", "15:03", app);
            assert_eq!(when(None), "Today 15:03", "{language:?}");
            assert!(when(Some("Notes")).ends_with(" Notes"), "{language:?}");
        }
    }
}
