//! The box that opens under the icon in the menu bar.

#[derive(Debug)]
pub struct Texts {
    // How things are, in a word or two.
    pub starting: &'static str,
    /// So many percent of its speech model are here.
    pub loading: fn(percent: f64) -> String,
    pub needs_you: &'static str,
    pub offline: &'static str,
    pub muted: &'static str,
    /// They want to be heard, and nobody hears them.
    pub unheard: &'static str,
    pub listening: &'static str,
    pub thinking: &'static str,
    pub working: &'static str,
    pub waits_for_you: &'static str,
    pub paused: &'static str,

    /// What the switch at its top is called, for who does not see it.
    pub live: &'static str,
    /// In place of how things are, while it waits for other keys.
    pub press_the_keys: &'static str,
    pub try_again: &'static str,
    /// Opens what they have to read before they agree to it.
    pub read: &'static str,
    /// Where they have asked for nothing yet.
    pub say_something: &'static str,
    pub works_behind: &'static str,
    pub records: &'static str,
    pub settings: &'static str,
    pub open_the_settings: &'static str,
    pub quit: &'static str,
}
