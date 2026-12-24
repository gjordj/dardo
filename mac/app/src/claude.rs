//! What of Claude Code is missing on this Mac, and what the user reads of
//! that.

use dardo_language::claude::Texts;

/// It can come, but only when the user wants it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// It is not on this Mac.
    Program,
    /// Nobody is signed in to it.
    SignIn,
}

/// For whoever was without it when it was needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claude {
    /// `None`: it is ready now.
    pub missing: Option<Missing>,
    /// It is on its way, or they are in their browser.
    pub comes: bool,
    /// Why it did not come, in a sentence.
    pub trouble: Option<String>,
}

impl Claude {
    /// `None`: there is nothing to say of it any more.
    pub fn sentence(&self, texts: &Texts) -> Option<String> {
        Some(match (self.missing?, &self.trouble) {
            (Missing::SignIn, Some(why)) => (texts.did_not_sign_in)(why),
            (Missing::SignIn, None) => texts.needs_an_account.into(),
            (Missing::Program, _) if self.comes => texts.comes.into(),
            (Missing::Program, Some(why)) => (texts.did_not_come)(why),
            (Missing::Program, None) => texts.needs_it.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::{Language, texts};

    use super::*;

    #[test]
    fn they_read_what_comes_next() {
        let sentence = |missing, comes, trouble: Option<&str>| {
            let trouble = trouble.map(String::from);
            Claude {
                missing,
                comes,
                trouble,
            }
            .sentence(&texts(Some(Language::English)).claude)
            .unwrap_or_default()
        };
        let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
        let offline = Some("This Mac does not reach claude.ai.");
        for (sentence, begins) in [
            (
                sentence(program, false, None),
                "Dardo thinks with Claude Code, which is not",
            ),
            (sentence(program, true, None), "Claude Code comes from Anthropic."),
            (
                sentence(program, false, offline),
                "Claude Code is not here yet. This Mac does not reach claude.ai.",
            ),
            (sentence(sign_in, false, None), "Dardo thinks with Claude Code. Sign in"),
            (sentence(sign_in, true, None), "Dardo thinks with Claude Code. Sign in"),
            (
                sentence(sign_in, false, Some("Nobody signed in.")),
                "Nobody signed in. Dardo thinks with Claude Code, which needs a paid Claude plan. Sign in again.",
            ),
        ] {
            assert!(sentence.starts_with(begins), "{sentence}");
        }
        assert_eq!(sentence(None, false, offline), "");
    }
}
