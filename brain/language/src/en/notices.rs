use crate::notices::Texts;
use crate::told::{Failed, Told};

pub const TEXTS: Texts = Texts {
    screen: Told {
        short: "Turn on Screen Recording for Dardo",
        full: "Dardo cannot see the screen. In System Settings > Privacy & Security > Screen & System Audio \
               Recording, turn on Dardo (not your terminal), then quit and reopen Dardo. Already on? Remove it there \
               with - and add this copy with +.",
    },
    accessibility: Told {
        short: "Turn on Accessibility for Dardo",
        full: "Dardo cannot read or use other apps, so no screen is sent and nothing is clicked or typed. In System \
               Settings > Privacy & Security > Accessibility (since macOS 27.3: System & App Protection Override), \
               turn on Dardo (not your terminal). Already on? Remove it there with - and add this copy with +.",
    },
    microphone: Told {
        short: "Turn on Microphone for Dardo",
        full: "Dardo cannot hear you. In System Settings > Privacy & Security > Microphone, turn on Dardo.",
    },
    some_apps_only: Told {
        short: "Dardo may use only the apps you chose",
        full: "macOS lets Dardo use only the apps you chose, and what it types may get lost. Allow it the whole Mac in \
               System Settings > Privacy & Security > System & App Protection Override, or turn on “Work behind my \
               windows” in the menu to work in one of those apps.",
    },
    cannot_be_stopped: "Dardo could not stop for you",
    settings_file: "Your settings file has a mistake",
    model: "The model does not start",
    not_ready: |who| format!("{who} is not ready"),
    sees_nothing: "Dardo cannot see the screen",
    stopped: "Dardo stopped",
    stopped_because: |why| match why {
        Some(why) => format!("Dardo stopped. {why} It starts again by itself."),
        None => "Dardo stopped. It starts again by itself.".into(),
    },

    lid: Told {
        short: "I can't hear you: the lid is closed",
        full: "With the lid closed, this Mac turns its own microphone off. Connect a headset, pick another microphone \
               in Settings, or open the lid.",
    },
    no_microphone: Told {
        short: "This Mac has no microphone: connect one",
        full: "This Mac has no microphone. Connect one, or a headset that has one.",
    },
    no_sound: "No microphone audio",
    microphone_stopped: Failed {
        short: "Microphone stopped",
        full: |why| format!("The microphone stopped: {why}."),
    },
    waits_for_microphone: Failed {
        short: "Live waits for the microphone",
        full: |why| format!("The microphone stopped: {why}. Live goes on when it is back."),
    },
    waits_for_speech_model: Told {
        short: "Live waits for its speech model",
        full: "The speech model is on its way. With it this Mac writes down what you say.",
    },
    speech_model_failed: |why| format!("The speech model did not come: {why}. I try again by myself."),
    live_stopped: "Live stopped",
    nobody_runs_live: Told {
        short: "No model runs Live",
        full: "Name one as live_provider in ~/.config/dardo/config.toml, or hold the talk keys while you speak.",
    },
    keeps_voice: "Your voice stays here: Live is off",
    keeps_voice_because: |live, writes_down| {
        format!(
            "Live with {live} hears your voice, and you chose {writes_down} so that it stays on this Mac. Name another \
             live_provider or stt in ~/.config/dardo/config.toml."
        )
    },
    on_a_call: |who| format!("{who} uses the microphone"),
    hears_after_the_call: |who| format!("{who} uses the microphone. I'll listen again after that."),

    listening: "Listening",
    muted: "Muted. Unmute it in the menu of Dardo.",
    muted_with_keys: ["Muted. Press ", " to unmute."],

    paid: "Paid",
    nothing_goes_out: "Canceled",
    not_paid: |why| format!("It was not paid. {why}"),
    paid_or_not: "I can't tell whether it was paid.",

    first_see: "First see what is sent",
    still_starting: "Still starting",

    settings_not_saved: Failed {
        short: "Could not save your settings",
        full: |why| format!("Dardo could not save your settings: {why}."),
    },
    memory_not_saved: Failed {
        short: "Could not save what it remembers",
        full: |why| format!("Dardo could not save what it remembers: {why}."),
    },
    voice_not_saved: Failed {
        short: "Could not save what you say",
        full: |why| format!("Dardo could not save what you say: {why}."),
    },
    record_not_deleted: Failed {
        short: "Could not delete the record",
        full: |why| format!("Dardo cannot delete the record: {why}."),
    },
    voice_not_deleted: Failed {
        short: "Could not delete what is recorded",
        full: |why| format!("Dardo could not delete what is recorded: {why}."),
    },
    not_all_deleted: "Could not delete all",
    notes_not_deleted: |why| format!("Dardo cannot delete its notes: {why}."),
    diary_not_deleted: |why| format!("Dardo cannot delete the diary: {why}."),
    tasks_not_deleted: |why| format!("Dardo cannot delete the old list of tasks: {why}."),

    report_it: "Report this",

    updated: |version| format!("🎉 Updated to {version}"),
    updated_and_muted: |version| format!("🎉 Updated to {version}. Still muted: press "),
    to_unmute: " to unmute",
    cannot_update: "Dardo cannot update itself here",
    move_it: |version| {
        format!(
            "Version {version} is out, and Dardo cannot update itself where it is. Quit it, move it to Applications \
             and open it there."
        )
    },
    move_it_home: |version| {
        format!(
            "Version {version} is out, and Dardo cannot update itself where it is. Quit it, copy it to a folder \
             “Applications” in your home folder and open it there."
        )
    },
};
