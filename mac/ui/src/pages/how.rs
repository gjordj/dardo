//! How things are, in a word or two.

use dardo_app::{Status, Talk, View};
use dardo_language::texts;

pub fn how(view: &View) -> String {
    let texts = &texts(view.shown_in).menu_box;
    let words = match view.status() {
        Status::Starting => return starting(view),
        Status::NeedsYou => texts.needs_you,
        Status::Offline => texts.offline,
        // They want it so, or another app has the microphone.
        Status::Ready if !matches!(view.talk, Talk::Waits(_)) => texts.muted,
        Status::Ready => texts.unheard,
        Status::Listening => texts.listening,
        Status::Thinking => texts.thinking,
        Status::Working => texts.working,
        Status::Asking => texts.waits_for_you,
        Status::Paused => texts.paused,
    };
    words.into()
}

/// They want to be heard, and nobody hears them yet.
fn starting(view: &View) -> String {
    let texts = &texts(view.shown_in).menu_box;
    let download = view.download.as_ref();
    match download.and_then(|download| download.share.as_ref().ok()) {
        Some(share) => texts.loading(&format!("{:.0}", 100.0 * share)),
        None if view.live_waits.is_some() => texts.unheard.into(),
        None => texts.starting.into(),
    }
}

#[cfg(test)]
mod tests {
    use dardo_app::{Download, Notice};
    use dardo_language::Written;
    use dardo_protocol::Label;

    use super::*;

    fn with(talk: Talk) -> View {
        View {
            doing: Some(Label::Listening),
            talk,
            ..View::default()
        }
    }

    #[test]
    fn it_is_muted_or_it_listens() {
        let (with_whom, fps) = ("Claude".into(), None);
        assert_eq!(how(&with(Talk::Off)), "Muted");
        assert_eq!(how(&with(Talk::Live { with: with_whom, fps })), "Listening");
        assert_eq!(how(&with(Talk::Held)), "Listening");
        let on_a_call = Talk::Waits("Zoom uses the microphone".into());
        assert_eq!(how(&with(on_a_call)), "Can't hear you");
    }

    #[test]
    fn it_is_in_the_language_that_they_read() {
        let mut view = with(Talk::LiveStarts);
        view.shown_in = Written::of("es");
        assert_eq!(how(&view), "Arrancando");
        let (spec, share) = (String::new(), Ok(0.624));
        view.download = Some(Download { spec, share });
        assert_eq!(how(&view), "Cargando, 62 %");
        view.talk = Talk::Off;
        assert_eq!(how(&view), "En silencio");
    }

    #[test]
    fn until_it_listens_it_says_how_far_that_is() {
        let mut view = with(Talk::LiveStarts);
        assert_eq!(how(&view), "Starting");
        view.live_waits = Some(Notice::line("Live waits for the microphone"));
        assert_eq!(how(&view), "Can't hear you");
        for (share, says) in [
            (Ok(0.0), "Loading, 0%"),
            (Ok(0.624), "Loading, 62%"),
            (Err("The disk is full.".into()), "Can't hear you"),
        ] {
            let spec = String::new();
            view.download = Some(Download { spec, share });
            assert_eq!(how(&view), says);
        }
    }

    #[test]
    fn a_problem_comes_before_what_loads() {
        let view = View {
            asks: true,
            download: Some(Download {
                spec: String::new(),
                share: Ok(0.5),
            }),
            ..with(Talk::LiveStarts)
        };
        assert_eq!(how(&view), "Needs you");
    }
}
