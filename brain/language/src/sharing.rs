//! Who gets what the app sees and hears. They agree to these words, so they say all of
//! it.

#[derive(Debug)]
pub struct Texts {
    pub nobody: &'static str,
    /// What nearly everybody reads, before anything else of the app. So it has only
    /// what goes there, and in few words. `has_memory` as in [`Sent`].
    pub claude_alone: fn(has_memory: bool) -> String,
    pub sends: fn(&Sent) -> String,
    /// A sentence after one of those.
    pub updates: &'static str,
}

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
