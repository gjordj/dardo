//! Who gets what the app sees and hears. They agree to these words, so they say all of
//! it.

pub use crate::written::sharing::Texts;

/// What a sentence about it depends on.
#[derive(Debug, Clone, Copy)]
pub struct Sent<'a> {
    /// For as long as it hears them, and not only when they ask for something.
    pub is_live: bool,
    /// `None`: the whole screen.
    pub only_app: Option<&'a str>,
    /// Their voice too, and not only what became text here.
    pub has_voice: bool,
    /// And what they told it to remember, and asked for before.
    pub has_memory: bool,
    pub to: &'a [String],
}

impl crate::Texts {
    /// What nearly everybody reads, before anything else of the app. So it has only
    /// what goes there, and in few words. `has_memory` as in [`Sent`].
    pub fn sent_to_claude_alone(&self, has_memory: bool) -> String {
        let texts = &self.sharing;
        let remembered = has_memory.then_some(texts.remembered);
        let what = [Some(texts.words), remembered, Some(texts.pictures)];
        let what: Vec<String> = what.into_iter().flatten().map(String::from).collect();
        texts.claude_alone(&self.writing.and(&what))
    }

    pub fn sent(&self, sent: &Sent) -> String {
        let texts = &self.sharing;
        let [what, text_in_it] = match sent.only_app {
            Some(app) => [texts.windows(app), texts.text_in_them.into()],
            None => [texts.screen, texts.text_in_it].map(String::from),
        };
        let voice = sent.has_voice.then_some(texts.voice);
        let memory = sent.has_memory.then_some([texts.remembered, texts.asked_before]);
        let more = voice.into_iter().chain(memory.into_iter().flatten());
        let what: Vec<String> = [what, text_in_it].into_iter().chain(more.map(String::from)).collect();
        let (to, what) = (self.writing.and(sent.to), self.writing.and(&what));
        let sends = match sent.is_live {
            true => texts.while_live(&to, &what),
            false => texts.when_asked(&to, &what),
        };
        match sent.has_voice {
            true => sends,
            false => self.writing.sentences(&sends, texts.voice_stays),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Written;

    #[test]
    fn one_sentence_follows_another_as_its_language_writes_it() {
        for (code, ends) in [
            ("en", " to Anthropic. Your voice stays on this Mac."),
            ("ja", "をAnthropicに送ります。あなたの声はこのMacから出ません。"),
        ] {
            let sent = Written::of(code).unwrap().texts().sent(&Sent {
                is_live: false,
                only_app: None,
                has_voice: false,
                has_memory: false,
                to: &["Anthropic".to_owned()],
            });
            assert!(sent.ends_with(ends), "{sent}");
        }
    }
}
