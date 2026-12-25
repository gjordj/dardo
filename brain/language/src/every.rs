//! What is so of all texts, in every language.

use std::fmt::Debug;

use crate::{Language, Texts, WRITTEN, texts};

/// Of the words that stand beside the companion: the rest would be cut off.
const LINE: usize = 40;

/// What is called the same in both.
const SAME: [&str; 3] = ["control: \"Control\"", "esc: \"Esc\"", "general: \"General\""];

/// As `name: "text"`, one after another. What has a gap in it is a function, and is
/// not among them.
fn all(texts: &Texts) -> Vec<String> {
    let parts: [&dyn Debug; 16] = [
        &texts.claude,
        &texts.clock,
        &texts.first_steps,
        &texts.keys,
        &texts.light,
        &texts.limits,
        &texts.list,
        &texts.menu,
        &texts.menu_box,
        &texts.notices,
        &texts.orders,
        &texts.sharing,
        &texts.unseen,
        &texts.welcome,
        &texts.whats_new,
        &texts.window,
    ];
    let written = parts.map(|part| format!("{part:#?}")).concat();
    let lines = written.lines().map(|line| line.trim().trim_end_matches(','));
    lines.filter(|line| line.contains('"')).map(String::from).collect()
}

#[test]
fn none_is_empty_and_none_has_a_sign_that_nobody_types() {
    for (language, texts) in WRITTEN {
        let all = all(texts);
        assert!(all.len() > 150, "{language:?}: {}", all.len());
        for text in all {
            assert!(!text.contains("\"\""), "{language:?}: {text}");
            assert!(!text.contains(['—', '·']), "{language:?}: {text}");
        }
    }
}

#[test]
fn each_is_said_in_its_language_and_only_names_are_the_same() {
    let english = all(texts(Some(Language::English)));
    for (language, texts) in WRITTEN.into_iter().skip(1) {
        let same: Vec<_> = all(texts).into_iter().filter(|text| english.contains(text)).collect();
        assert_eq!(same, SAME, "{language:?}");
    }
}

/// What a line has room for, whoever reads it.
#[test]
fn what_stands_beside_the_companion_fits_on_a_line() {
    for (language, texts) in WRITTEN {
        let (notices, claude) = (&texts.notices, &texts.claude);
        let lines = [
            notices.screen.short,
            notices.accessibility.short,
            notices.microphone.short,
            notices.some_apps_only.short,
            notices.cannot_be_stopped,
            notices.settings_file,
            notices.model,
            notices.sees_nothing,
            notices.stopped,
            notices.lid.short,
            notices.no_microphone.short,
            notices.no_sound,
            notices.microphone_stopped.short,
            notices.waits_for_microphone.short,
            notices.waits_for_speech_model.short,
            notices.live_stopped,
            notices.nobody_runs_live.short,
            notices.keeps_voice,
            notices.first_see,
            notices.still_starting,
            notices.settings_not_saved.short,
            notices.memory_not_saved.short,
            notices.voice_not_saved.short,
            notices.record_not_deleted.short,
            notices.voice_not_deleted.short,
            notices.not_all_deleted,
            notices.cannot_update,
            claude.is_missing,
            claude.is_signed_out,
            claude.was_not_told,
        ];
        for line in lines {
            assert!(line.chars().count() <= LINE, "{language:?}: {line}");
        }
    }
}
