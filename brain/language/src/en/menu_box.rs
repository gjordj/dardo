use crate::menu_box::Texts;

pub const TEXTS: Texts = Texts {
    starting: "Starting",
    loading: |percent| format!("Loading, {percent:.0}%"),
    needs_you: "Needs you",
    offline: "No internet",
    muted: "Muted",
    unheard: "Can't hear you",
    listening: "Listening",
    thinking: "Thinking",
    working: "Working",
    waits_for_you: "Waiting for you",
    paused: "Paused",

    live: "Live",
    press_the_keys: "Press the keys",
    try_again: "Try again",
    read: "Read",
    say_something: "Say “open Notes”",
    works_behind: "Work behind my windows",
    records: "Recording your voice",
    settings: "Settings",
    open_the_settings: "Open the settings",
    quit: "Quit",
};
