//! What comes before something that cannot be taken back, and what it does without a
//! question.

use dardo_app::{Before, Settings, View};
use dardo_language::texts;
use dardo_language::window::Texts;

use super::with_a_note;
use crate::own::Own;
use crate::page::{Page, Row, Sign, bare, heading, line, seconds, sets, switch, ways};

pub fn page(view: &View, _: &Own) -> Page {
    let settings = &view.settings;
    let texts = &texts(view.shown_in).window;
    let before = settings.before();
    let all = vec![
        (Before::CountsDown, Sign::Timer, texts.count_down),
        (Before::Asks, Sign::Ask, texts.ask_me),
        (Before::AtOnce, Sign::Bolt, texts.at_once),
    ];
    let ways = ways(all, &before, sets(Settings::act)).named(texts.when_it_acts);
    let mut rows = vec![heading(texts.when_it_acts), bare(ways)];
    if before == Before::CountsDown {
        let set = sets(|settings, seconds| settings.countdown = seconds);
        let within = seconds(settings.countdown, Settings::COUNTDOWN, view.shown_in, set);
        rows.push(line(texts.to_cancel).with(within));
    }
    // Who is always asked has nothing to choose here.
    if before != Before::Asks {
        rows.extend(without_asking(settings, texts));
    }
    Page(rows)
}

/// Only what they have asked for.
fn without_asking(settings: &Settings, texts: &Texts) -> Vec<Row> {
    let sends = switch(settings.sends, sets(|settings, on| settings.sends = on));
    let pays = switch(settings.pays, sets(|settings, on| settings.pays = on));
    let signs_in = switch(settings.signs_in, sets(|settings, on| settings.signs_in = on));
    let how = settings.pays.then(|| texts.how_it_pays.to_owned());
    let mut rows = vec![
        heading(texts.without_asking),
        line(texts.sends).signed(Sign::Send).with(sends),
    ];
    rows.extend(with_a_note(line(texts.pays).signed(Sign::Pay).with(pays), how));
    rows.push(line(texts.signs_in).signed(Sign::Key).with(signs_in));
    rows
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    const WAYS: &str = "When it sends, deletes or closes";
    const SECONDS: &str = "Seconds to cancel";
    const ALONE: &str = "What it does without asking me";
    const SENDS: &str = "Send messages";
    const PAYS: &str = "Pay";
    const SIGNS_IN: &str = "Type passwords";

    fn shown(settings: &Settings) -> Page {
        let view = View {
            settings: Arc::new(settings.clone()),
            ..View::default()
        };
        page(&view, &Own::default())
    }

    #[test]
    fn one_of_three_ways_holds_and_each_has_what_it_needs() {
        let (mut own, mut settings) = (Own::default(), Settings::default());
        let alone = [ALONE, SENDS, PAYS, SIGNS_IN];
        for (way, below) in [
            ("Count down", [&[WAYS, SECONDS][..], &alone].concat()),
            ("Ask me", vec![WAYS]),
            ("At once", [&[WAYS][..], &alone].concat()),
            ("Count down", [&[WAYS, SECONDS][..], &alone].concat()),
        ] {
            shown(&settings).choose(WAYS, way, &mut own);
            settings = own.changed(&settings);
            let page = shown(&settings);
            assert_eq!(page.options(WAYS), (vec!["Count down", "Ask me", "At once"], Some(way)));
            assert_eq!(page.words(), below, "{way}");
        }
        assert_eq!(settings, Settings::default(), "it is as it was at first");
    }

    #[test]
    fn they_choose_how_long_they_have_to_cancel() {
        let settings = Settings {
            countdown: 7,
            ..Settings::default()
        };
        let (page, mut own) = (shown(&settings), Own::default());
        let seconds = page.seconds(SECONDS);
        assert_eq!((seconds.least, seconds.now, seconds.most), (1, 7, 10));
        page.set(SECONDS, 5, &mut own);
        assert_eq!(own.changed(&settings).countdown, 5);
    }

    #[test]
    fn each_switch_is_for_one_thing_that_it_does_without_asking() {
        let usual = Settings::default();
        let page = shown(&usual);
        let is_on = [SENDS, PAYS, SIGNS_IN].map(|name| page.is_on(name));
        assert_eq!(is_on, [true, false, false], "money and passwords wait for a yes");
        let mut own = Own::default();
        page.turn(SENDS, false, &mut own);
        page.turn(PAYS, true, &mut own);
        page.turn(SIGNS_IN, true, &mut own);
        let expected = Settings {
            sends: false,
            pays: true,
            signs_in: true,
            ..usual.clone()
        };
        assert_eq!(own.changed(&usual), expected);
    }

    #[test]
    fn who_lets_it_pay_reads_what_holds_all_the_same() {
        let pays = Settings {
            pays: true,
            ..Settings::default()
        };
        let page = shown(&pays);
        let place = page.0.iter().position(|row| row.words == PAYS).unwrap();
        let below = &page.0[place + 1];
        assert!(below.is_under && below.words.contains("3 seconds"), "{}", below.words);
    }
}
