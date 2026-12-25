//! What it tells of itself beside the companion, and in the box: what is missing, what
//! did not work, what goes on.

use crate::told::{Around, Failed, Told};

#[derive(Debug)]
pub struct Texts {
    // What they have to put right.
    pub screen: Told,
    pub accessibility: Told,
    pub microphone: Told,
    pub some_apps_only: Told,
    /// Each of these comes with a reason, up to 40 characters.
    pub cannot_be_stopped: &'static str,
    pub settings_file: &'static str,
    pub model: &'static str,
    pub not_ready: fn(who: &str) -> String,
    pub sees_nothing: &'static str,
    /// The reason is a sentence of its own.
    pub stopped: &'static str,
    pub stopped_because: fn(why: Option<&str>) -> String,

    // Nobody hears them.
    pub lid: Told,
    pub no_microphone: Told,
    pub no_sound: &'static str,
    pub microphone_stopped: Failed,
    pub waits_for_microphone: Failed,
    pub waits_for_speech_model: Told,
    pub speech_model_failed: fn(why: &str) -> String,
    pub live_stopped: &'static str,
    pub nobody_runs_live: Told,
    pub keeps_voice: &'static str,
    /// `live` would hear what `writes_down` keeps here.
    pub keeps_voice_because: fn(live: &str, writes_down: &str) -> String,
    pub on_a_call: fn(who: &str) -> String,
    /// The same, said once beside the companion.
    pub hears_after_the_call: fn(who: &str) -> String,

    // They mute it.
    pub listening: &'static str,
    pub muted: &'static str,
    pub muted_with_keys: Around,

    // Money, on the card for it and below that.
    pub paid: &'static str,
    pub nothing_goes_out: &'static str,
    /// The reason is a sentence of its own.
    pub not_paid: fn(why: &str) -> String,
    /// Dardo pressed what pays, and nobody can look any more what came of it.
    pub paid_or_not: &'static str,

    // They are too early.
    pub first_see: &'static str,
    pub still_starting: &'static str,

    // Its files.
    pub settings_not_saved: Failed,
    pub memory_not_saved: Failed,
    pub voice_not_saved: Failed,
    pub record_not_deleted: Failed,
    pub voice_not_deleted: Failed,
    pub not_all_deleted: &'static str,
    pub notes_not_deleted: fn(why: &str) -> String,
    pub diary_not_deleted: fn(why: &str) -> String,
    pub tasks_not_deleted: fn(why: &str) -> String,

    /// The button under what did not work.
    pub report_it: &'static str,

    // A newer version.
    pub updated: fn(version: &str) -> String,
    /// Before the keys, and after them.
    pub updated_and_muted: fn(version: &str) -> String,
    pub to_unmute: &'static str,
    pub cannot_update: &'static str,
    /// And it is not among the apps.
    pub move_it: fn(version: &str) -> String,
    /// It is there already, and may not be changed.
    pub move_it_home: fn(version: &str) -> String,
}
