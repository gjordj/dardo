//! What every version brought, the newest one first.

use dardo_app::View;
use dardo_language::news::Version;
use dardo_language::texts;

use super::say::line_of;
use crate::clock::Clock;
use crate::own::Own;
use crate::page::{Brought, Page, Row, label, phrase};

/// So many versions one sees at first.
const LAST: usize = 5;
const DAY: f64 = 86_400.0;

pub fn page(view: &View, own: &Own) -> Page {
    let texts = &texts(view.shown_in).news;
    let (last, older) = texts.versions.split_at(LAST.min(texts.versions.len()));
    let all = |versions: &'static [Version]| versions.iter().flat_map(move |version| card(version, view, &own.clock));
    let mut rows: Vec<Row> = all(last).collect();
    if own.older {
        rows.extend(all(older));
    } else if !older.is_empty() {
        rows.push(label(texts.older).loose().opens(|own| own.older = true));
    }
    Page(rows)
}

/// First what is new, and then what is better.
fn card(version: &'static Version, view: &View, clock: &Clock) -> Vec<Row> {
    let texts = &texts(view.shown_in).news;
    let when = version.date.seen_from(today(clock));
    let head = label((texts.head)(version.number, when)).loose();
    let new = version.new.iter().map(|thing| line_of(thing, view));
    let new = new.map(|line| line.signed(Brought::New, texts.is_new));
    let better = version.better.iter().map(|better| phrase("", *better));
    let better = better.map(|line| line.signed(Brought::Better, texts.is_better));
    [head].into_iter().chain(new.chain(better).map(Row::from)).collect()
}

/// In days since 1970, where the user is.
fn today(clock: &Clock) -> i64 {
    let here = clock.now + (clock.offset)(clock.now);
    here.div_euclid(DAY) as i64
}

#[cfg(test)]
mod tests {
    use dardo_app::Wish;
    use dardo_language::news::Date;
    use dardo_language::{Language, WRITTEN};

    use super::super::say::tests::{in_language, lines};
    use super::*;
    use crate::page::Near;

    /// 24 December 2026, at noon in Greenwich.
    const EVE: f64 = 1_798_113_600.0;

    #[test]
    fn the_last_versions_are_open_and_the_older_ones_come_when_asked_for() {
        for (language, texts) in WRITTEN {
            let view = in_language(language);
            let mut own = Own::default();
            // Long after them, when each has its year.
            own.clock.now = EVE + 1000.0 * DAY;
            let numbers = |page: &Page| -> Vec<String> {
                let heads = page.words().into_iter().filter_map(|head| head.split(',').next());
                heads.map(str::to_owned).collect()
            };
            let all: Vec<_> = texts.news.versions.iter().map(|version| version.number).collect();
            let first = page(&view, &own);
            let mut seen = all[..LAST].to_vec();
            seen.push(texts.news.older);
            assert_eq!(numbers(&first), seen);
            first.open(texts.news.older, &mut own);
            assert_eq!(numbers(&page(&view, &own)), all);
        }
    }

    #[test]
    fn a_version_says_when_it_came_where_the_user_is() {
        static CAME: Version = Version {
            number: "0.4.76",
            date: Date {
                year: 2026,
                month: 12,
                day: 24,
            },
            new: &[],
            better: &["It answers in your language"],
        };
        let head = |now: f64, offset: fn(f64) -> f64| {
            let clock = Clock {
                now,
                offset,
                is_twelve_hours: false,
            };
            let card = card(&CAME, &in_language(Language::Spanish), &clock);
            card[0].words.clone()
        };
        assert_eq!(head(EVE, |_| 0.0), "0.4.76, hoy");
        assert_eq!(head(EVE, |_| 14.0 * 3600.0), "0.4.76, ayer", "it is the next day there");
        assert_eq!(head(EVE + 2.0 * DAY, |_| 0.0), "0.4.76, 24 de diciembre");
    }

    #[test]
    fn what_is_new_can_be_tried_and_has_a_sign_of_its_own() {
        let mut own = Own {
            older: true,
            ..Own::default()
        };
        let page = page(&in_language(Language::English), &own);
        let lines = lines(&page);
        let list = lines.iter().find(|line| line.says == "“Put milk on my list”").unwrap();
        assert_eq!(list.sign, Some((Brought::New, "New".into())));
        let Near::Button(_, press) = &list.near else {
            panic!("it can be tried");
        };
        press.run((), &mut own);
        assert!(matches!(&own.wishes()[..], [Wish::Ask(words)] if words == "Put milk on my list"));
        let better = Some((Brought::Better, "Better".to_owned()));
        let answers = lines
            .iter()
            .find(|line| line.does == "It answers in your language")
            .unwrap();
        assert!(answers.sign == better && answers.says.is_empty() && answers.is_only_read());
    }
}
