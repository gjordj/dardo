//! What it keeps on this Mac and for how long, and what goes out of it.

use dardo_app::{View, Wish};
use dardo_language::texts;
use dardo_language::window::Texts;

use crate::own::Own;
use crate::page::{Page, Row, Sign, button, label, line, sets, switch};
use crate::shown::Window;

pub fn page(view: &View, _: &Own) -> Page {
    let texts = &texts(view.shown_in).window;
    let keeps = switch(view.settings.record, sets(|settings, on| settings.record = on));
    let keeps = line(texts.keep).wrapped().signed(Sign::History).with(keeps);
    let read = button(texts.read, |own| own.open(Window::FirstSteps));
    let sent = line(texts.what_is_sent).signed(Sign::Shield);
    let mut rows = vec![keeps.hinted(texts.pictures)];
    rows.extend(recordings(view, texts));
    rows.push(sent.with(read.named(texts.read_what_is_sent)));
    Page(rows)
}

/// What there is of them is said as long as there is any, also when the switch
/// is off.
fn recordings(view: &View, texts: &Texts) -> Vec<Row> {
    let settings = &view.settings;
    let records = switch(settings.records_voice, sets(|settings, on| settings.records_voice = on));
    let records = line(texts.record).signed(Sign::Record).with(records);
    if view.recorded.is_zero() {
        return vec![records];
    }
    let much = (texts.recorded)(view.recorded.as_secs() / 60);
    let delete = button(texts.delete, |own| own.wish(Wish::DeleteRecordings)).named(texts.delete_recorded);
    vec![records, label(much).close().under().with(delete)]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_app::Settings;

    use super::*;
    use crate::own::Todo;
    use crate::testing::samples::ready;

    const KEEP: &str = "Keep what I ask, what came of it and small pictures, for 14 days";
    const RECORD: &str = "Record my voice, for 7 days";

    fn shown() -> Page {
        page(&ready(), &Own::default())
    }

    #[test]
    fn nothing_is_kept_until_they_want_it() {
        let (page, usual, mut own) = (shown(), Settings::default(), Own::default());
        assert_eq!(page.words(), [KEEP, RECORD, "What is sent"]);
        assert!(!page.is_on(KEEP) && !page.is_on(RECORD));
        page.turn(KEEP, true, &mut own);
        page.turn(RECORD, true, &mut own);
        let expected = Settings {
            record: true,
            records_voice: true,
            ..usual.clone()
        };
        assert_eq!(own.changed(&usual), expected);
    }

    #[test]
    fn what_is_recorded_can_be_deleted_also_when_the_switch_is_off() {
        for (seconds, says) in [
            (4, "Less than a minute recorded"),
            (60, "1 minute recorded"),
            (14 * 60 + 59, "14 minutes recorded"),
        ] {
            let view = View {
                recorded: Duration::from_secs(seconds),
                ..ready()
            };
            let (page, mut own) = (page(&view, &Own::default()), Own::default());
            assert!(page.words().contains(&says), "{:?}", page.words());
            page.press("Delete what is recorded", &mut own);
            assert!(matches!(own.wishes()[..], [Wish::DeleteRecordings]));
        }
    }

    #[test]
    fn what_is_sent_can_be_read_again() {
        let mut own = Own::default();
        shown().press("Read what is sent", &mut own);
        assert!(matches!(own.todo[..], [Todo::Open(Window::FirstSteps)]));
    }
}
