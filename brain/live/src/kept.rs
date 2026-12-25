//! What the user told it to remember, for a model that does not know it yet.

/// What it is told when all of it is gone.
const NOTHING: &str = "Nothing is left of what the user had told you to remember: go by none of it any more.";

/// What the model at hand was told of it last. `None`: nothing.
///
/// It is told with the next message, and not before the conversation starts: a kept
/// process of the model would have to begin again for each change.
#[derive(Debug, Default)]
pub struct Kept(Option<String>);

impl Kept {
    /// The `news` for the model, after what is remembered `now` when it has not read
    /// that. `remembers_nothing`: it has just started.
    pub fn before(&mut self, news: String, now: Option<String>, remembers_nothing: bool) -> String {
        let known = self.0.take().filter(|_| !remembers_nothing);
        if known == now {
            self.0 = now;
            return news;
        }
        let note = format!("[Dardo note] {}", now.as_deref().unwrap_or(NOTHING));
        self.0 = now;
        match news.is_empty() {
            true => note,
            false => format!("{note}\n\n{news}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_told_once_and_again_when_it_is_another() {
        let mut kept = Kept::default();
        let mut told = |now: Option<&str>, remembers_nothing| {
            kept.before("open it".into(), now.map(String::from), remembers_nothing)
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
            Kept::default().before(String::new(), Some("- a".into()), true),
            "[Dardo note] - a"
        );
    }
}
