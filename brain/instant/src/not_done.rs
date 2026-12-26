//! What the user reads when a line did not run.

use std::borrow::Cow;

use dardo_language::{Texts, not_done};
use dardo_lines::apps::how_many_tabs;
use dardo_protocol::NotDone;
use dardo_text::text::prefix;

const MAX_TITLE: usize = 80;
const MAX_MESSAGE: usize = 300;

/// Of the line of `title`. `why`: what the app or the safety gate answered,
/// often a code.
pub fn did_not_run(title: &str, why: &str, texts: &Texts) -> String {
    let title = texts.writing.quoted(prefix(title, MAX_TITLE));
    let told = texts.not_done.did_not_run(&title, &in_words(why, texts));
    prefix(&told, MAX_MESSAGE).to_owned()
}

/// No code is for the user, nor what comes after it: that is for a model. Before it can stand that the planner refused or
/// skipped the line.
pub fn in_words<'a>(why: &'a str, texts: &Texts) -> Cow<'a, str> {
    let rest = why.split_once(": ").map_or(why, |(_, rest)| rest);
    let coded = [why, rest].into_iter().find_map(|why| Some((NotDone::of(why)?, why)));
    let Some((code, why)) = coded else {
        return spelled_out(why);
    };
    if let Some(all) = how_many_tabs(why) {
        return texts.not_done.only_tabs(all as u64).into();
    }
    let about = why.split_once(':').map_or("", |(_, about)| about.trim());
    if code == NotDone::BadCommand && !about.is_empty() {
        return about.into();
    }
    said(code, &texts.not_done).into()
}

fn said(code: NotDone, why: &not_done::Texts) -> &'static str {
    match code {
        NotDone::AxFocusFailed => why.field_takes_no_keys,
        NotDone::Asking => why.no_reaction,
        NotDone::AsksFirst => why.asks_first,
        NotDone::BackgroundFocus => why.comes_to_the_front,
        NotDone::BadCommand => why.cannot_do_that,
        NotDone::Compacting => why.compacting,
        NotDone::CopyFailed => why.not_copied,
        NotDone::DrawLimit => why.too_many_drawings,
        NotDone::DrawSecureField => why.over_a_password,
        NotDone::ElementDisabled => why.disabled,
        NotDone::GuideMode => why.guide_mode,
        NotDone::Interrupted => why.interrupted,
        NotDone::ModeUnavailable => why.no_such_mode,
        NotDone::NoCommand => why.no_such_command,
        NotDone::NoEcho => why.not_shown,
        NotDone::NoSuchText => why.no_such_words,
        NotDone::NoTab => why.no_such_tab,
        NotDone::NoTargetApp => why.no_app,
        NotDone::NotClosed => why.still_open,
        NotDone::NotInBackground => why.not_behind,
        NotDone::NotMoved => why.not_moved,
        NotDone::NotSeen => why.not_seen,
        NotDone::NothingToCancel => why.nothing_asks,
        NotDone::OffTargetApp | NotDone::OffTargetElement => why.another_app,
        NotDone::OffTargetWindow => why.covered,
        NotDone::OnlyTheirs => why.only_you,
        NotDone::OpenFailed => why.did_not_open,
        NotDone::OpenInvalidUrl => why.wrong_address,
        NotDone::OpenNotFound => why.not_found,
        NotDone::OpenSchemeRefused => why.other_links,
        NotDone::OpenTimeout => why.slow_to_open,
        NotDone::ReplacementUnverified => why.not_replaced,
        NotDone::SelectionUnverified => why.not_selected,
        NotDone::StaleTarget | NotDone::NoFrameMapping => why.screen_changed,
        NotDone::StillThere => why.still_there,
        NotDone::TabFailed => why.not_in_front,
        NotDone::TargetChanged => why.another_app_came,
        NotDone::TargetNotFront => why.app_not_in_front,
    }
}

/// A code that nobody here knows is of an app of another version. All else is
/// in words, and may name something with an underscore.
fn spelled_out(why: &str) -> Cow<'_, str> {
    let code = why.split(':').next().unwrap_or_default();
    let is_code = code.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'));
    match code.matches('_').count() {
        gaps if gaps > 0 && is_code => why.replacen('_', " ", gaps).into(),
        _ => why.into(),
    }
}
