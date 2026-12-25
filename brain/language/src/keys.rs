//! The keys: how each is called, and why they cannot have some of them.

#[derive(Debug)]
pub struct Texts {
    pub names: Names,
    /// For who hears it: "Control, Shift and Space".
    pub together: fn(names: &[String]) -> String,
    /// The ones that mute it, unless they chose others.
    pub control_twice: &'static str,
    pub esc_twice: &'static str,

    // To choose others.
    pub mutes: &'static str,
    pub others: &'static str,
    pub cancel: &'static str,
    /// Nobody would guess the last of it.
    pub how_with_control: &'static str,
    pub how: fn(keys: &str) -> String,

    // Why not these.
    pub one_alone: &'static str,
    pub stops: &'static str,
    pub are_ours: fn(keys: &str) -> String,
    pub would_type: &'static str,
    pub are_of_macos: fn(keys: &str, does: Does) -> String,
    pub dictates: &'static str,
    pub are_taken: fn(keys: &str) -> String,
}

/// Those with more than a sign or a letter on them. On the drawing of a key they have
/// small letters.
#[derive(Debug)]
pub struct Names {
    pub control: &'static str,
    pub option: &'static str,
    pub shift: &'static str,
    pub command: &'static str,
    pub space: &'static str,
    pub returns: &'static str,
    pub tab: &'static str,
    pub esc: &'static str,
    pub delete: &'static str,
    pub forward_delete: &'static str,
    pub home: &'static str,
    pub end: &'static str,
    pub page_up: &'static str,
    pub page_down: &'static str,
    pub caps_lock: &'static str,
    pub help: &'static str,
    pub mute: &'static str,
    pub volume_up: &'static str,
    pub volume_down: &'static str,
    pub brightness_up: &'static str,
    pub brightness_down: &'static str,
    pub play: &'static str,
    pub next_track: &'static str,
    pub previous_track: &'static str,
    /// One that has no name on a Mac, by its number.
    pub numbered: fn(number: &str) -> String,
}

/// What macOS and nearly every app do with some keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Spotlight,
    SwitchesTheKeyboard,
    SearchesInFinder,
    Emoji,
    SwitchesTheApp,
    SwitchesTheWindow,
    Quits,
    LogsOut,
    LocksTheScreen,
    ClosesTheWindow,
    Hides,
    HidesTheOthers,
    Minimizes,
    OpensTheSettings,
    FillsTheScreen,
    Copies,
    Pastes,
    Cuts,
    Undoes,
    Redoes,
    SelectsAll,
    Saves,
    Prints,
    MakesANewOne,
    Opens,
    Finds,
    OpensATab,
    TakesAScreenshot,
    Helps,
    MissionControl,
    AppExpose,
    SwitchesTheSpace,
}
