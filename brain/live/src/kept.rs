//! What holds for all that they ask for, as the model is told it: what they want remembered, and whether they want to
//! be asked anything.

/// All that they had wanted remembered is gone.
const NOTHING: &str = "Nothing is left of what the user had told you to remember: go by none of it any more.";
/// The instructions say what these mean.
const NO_QUESTIONS: &str = "[no questions]";
const QUESTIONS_AGAIN: &str = "[questions again]";

/// What the model at hand was told of it last.
///
/// It is told with the next message, and not before the conversation starts: a kept
/// process of the model would have to begin again for each change.
#[derive(Debug, Default)]
pub struct Kept {
    /// `None`: nothing.
    remembered: Option<String>,
    no_questions: bool,
}

impl Kept {
    /// The `news` for the model, after what holds now when it has not read that:
    /// what is `remembered`, and whether they want `no_questions`.
    /// `remembers_nothing`: it has just started.
    pub fn before(
        &mut self,
        news: String,
        remembered: Option<String>,
        no_questions: bool,
        remembers_nothing: bool,
    ) -> String {
        if remembers_nothing {
            *self = Self::default();
        }
        let changed = self.remembered != remembered;
        let note = changed.then(|| format!("[Dardo note] {}", remembered.as_deref().unwrap_or(NOTHING)));
        let asks = if no_questions { NO_QUESTIONS } else { QUESTIONS_AGAIN };
        let asks = (self.no_questions != no_questions).then(|| asks.to_owned());
        *self = Self {
            remembered,
            no_questions,
        };
        let news = Some(news).filter(|news| !news.is_empty());
        [note, asks, news]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_told_once_and_again_when_it_is_another() {
        let mut kept = Kept::default();
        let mut told = |now: Option<&str>, remembers_nothing| {
            kept.before("open it".into(), now.map(String::from), false, remembers_nothing)
        };
        assert_eq!(told(None, true), "open it", "not a letter when there is nothing");
        assert_eq!(told(Some("- a"), false), "[Dardo note] - a\n\nopen it");
        assert_eq!(told(Some("- a"), false), "open it");
        assert_eq!(told(Some("- a\n- b"), false), "[Dardo note] - a\n- b\n\nopen it");
        assert_eq!(told(Some("- a\n- b"), true), "[Dardo note] - a\n- b\n\nopen it");
        assert_eq!(told(None, false), format!("[Dardo note] {NOTHING}\n\nopen it"));
        assert_eq!(told(None, false), "open it");
        assert_eq!(told(Some("- a"), true), "[Dardo note] - a\n\nopen it");
        assert_eq!(told(None, true), "open it", "that one never heard of any");
        assert_eq!(
            Kept::default().before(String::new(), Some("- a".into()), false, true),
            "[Dardo note] - a"
        );
    }

    /// They can switch it while a model works that was told the other.
    #[test]
    fn it_knows_whether_they_want_questions() {
        let mut kept = Kept::default();
        let mut told =
            |no_questions, remembers_nothing| kept.before("open it".into(), None, no_questions, remembers_nothing);
        assert_eq!(told(false, true), "open it", "it may ask unless it hears otherwise");
        assert_eq!(told(true, false), "[no questions]\n\nopen it");
        assert_eq!(told(true, false), "open it");
        assert_eq!(
            told(true, true),
            "[no questions]\n\nopen it",
            "this one has just started"
        );
        assert_eq!(told(false, false), "[questions again]\n\nopen it");
        assert_eq!(told(false, false), "open it");
        assert_eq!(told(true, false), "[no questions]\n\nopen it");
        assert_eq!(told(false, true), "open it", "that one never heard of it");
        let both = Kept::default().before("open it".into(), Some("- a".into()), true, true);
        assert_eq!(both, "[Dardo note] - a\n\n[no questions]\n\nopen it");
    }
}
