//! What is about all of it: how it hears, how it looks, and in which language.

use dardo_app::{Settings, Used, View, Wish};
use dardo_language::window::Texts;
use dardo_language::{Written, texts};
use dardo_stage::TextSize;
use dardo_text::unicode::lower_without_marks;
use dardo_voice::login_item::State;

use super::{apart, with_a_note};
use crate::own::{Login, Own, Todo, Trouble};
use crate::page::{Page, Row, Sign, button, choice, line, sets, switch};

pub fn page(view: &View, own: &Own) -> Page {
    let settings = &view.settings;
    let texts = &texts(view.shown_in).window;
    let first = vec![microphone(settings, own, texts), text_size(settings, texts)];
    let looks = vec![
        arrow(settings, texts),
        list_in_corner(view),
        in_screenshots(settings, texts),
    ];
    let all = [
        first,
        at_login(&own.login, texts),
        programs(view, texts),
        apart(looks),
        limits(view),
        vec![language(settings, texts)],
    ];
    Page(all.into_iter().flatten().collect())
}

fn microphone(settings: &Settings, own: &Own, texts: &Texts) -> Row {
    let here = own
        .microphones
        .iter()
        .map(|one| (Some(one.id.clone()), one.name.clone()));
    let usual = (None, texts.system_default.to_owned());
    let mut options: Vec<_> = [usual].into_iter().chain(here).collect();
    if !options.iter().any(|(id, _)| *id == settings.microphone) {
        options.push((settings.microphone.clone(), texts.not_connected.to_owned()));
    }
    let choose = sets(|settings, id| settings.microphone = id);
    let choice = choice(options, &settings.microphone, choose);
    line(texts.microphone).signed(Sign::Microphone).with(choice)
}

fn text_size(settings: &Settings, texts: &Texts) -> Row {
    let sizes = [
        (TextSize::Standard, texts.standard),
        (TextSize::Large, texts.large),
        (TextSize::ExtraLarge, texts.extra_large),
    ];
    let sizes = sizes.map(|(size, name)| (size, name.to_owned())).into();
    let choose = sets(|settings, size| settings.text_size = size);
    let choice = choice(sizes, &settings.text_size, choose);
    line(texts.text_size).signed(Sign::Size).with(choice)
}

fn at_login(Login { state, trouble }: &Login, texts: &Texts) -> Vec<Row> {
    // Only an app in its bundle can.
    if *state == State::Unavailable {
        return vec![];
    }
    let opens = switch(*state != State::Off, |on, own| own.todo.push(Todo::OpenAtLogin(on)));
    let is_waiting = *state == State::NeedsApproval;
    let approve = is_waiting.then(|| texts.approve_login.to_owned());
    let refused = trouble.as_ref().map(|Trouble { wanted, why }| match wanted {
        true => texts.at_login_stays_off(why),
        false => texts.at_login_stays_on(why),
    });
    with_a_note(
        line(texts.at_login).signed(Sign::Login).with(opens),
        refused.or(approve),
    )
}

/// Claude Code is one of them, and hears of Dardo here.
fn programs(view: &View, texts: &Texts) -> Vec<Row> {
    let settings = &view.settings;
    let may = switch(settings.programs_ask, sets(|settings, on| settings.programs_ask = on));
    let mut rows = vec![line(texts.programs).signed(Sign::Plug).with(may)];
    if settings.programs_ask {
        let claude = line("Claude Code").close().under();
        let add = || button(texts.add, |own| own.wish(Wish::AddToClaude)).named(texts.add_to_claude);
        rows.push(match view.added_to_claude {
            true => claude.noted(texts.added),
            false => claude.with(add()),
        });
    }
    rows
}

/// Off, it still comes with all that it has to tell.
fn arrow(settings: &Settings, texts: &Texts) -> Row {
    let stays = switch(settings.companion, sets(|settings, on| settings.companion = on));
    line(texts.arrow).signed(Sign::Arrow).with(stays)
}

/// Off, it still comes when something on it changes.
fn list_in_corner(view: &View) -> Row {
    let stays = switch(
        view.settings.list_in_corner,
        sets(|settings, on| settings.list_in_corner = on),
    );
    line(texts(view.shown_in).list.in_corner).signed(Sign::List).with(stays)
}

/// What the model sees of it does not change with this.
fn in_screenshots(settings: &Settings, texts: &Texts) -> Row {
    let is_there = switch(
        settings.in_screenshots,
        sets(|settings, on| settings.in_screenshots = on),
    );
    line(texts.in_screenshots).signed(Sign::Screen).with(is_there)
}

/// There is little room in the menu bar: it stands there only for who wants it.
fn limits(view: &View) -> Vec<Row> {
    let texts = &texts(view.shown_in).limits;
    let is_there = switch(
        view.settings.shows_limits,
        sets(|settings, on| settings.shows_limits = on),
    );
    let why_not = (view.used == Used::NoPlan).then(|| texts.no_plan.to_owned());
    with_a_note(line(texts.shows).signed(Sign::Gauge).with(is_there), why_not)
}

/// Of the windows and the cards. What it answers is in the language that they speak.
fn language(settings: &Settings, texts: &Texts) -> Row {
    let mut all: Vec<_> = Written::all().collect();
    // Čeština stands among those with a C.
    all.sort_by_cached_key(|language| lower_without_marks(language.name()));
    let written = all
        .iter()
        .map(|language| (Some(language.code().to_owned()), language.name().to_owned()));
    let usual = (None, texts.as_this_mac.to_owned());
    let options: Vec<_> = [usual].into_iter().chain(written).collect();
    let choose = sets(|settings, code| settings.shown_in = code);
    let choice = choice(options, &settings.shown_in, choose);
    line(texts.language).signed(Sign::Globe).with(choice)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_voice::Input;

    use super::*;
    use crate::testing::samples::{ready, used_up};

    const MICROPHONE: &str = "Microphone";
    const SIZE: &str = "Text size of answers";
    const LOGIN: &str = "Open at login";
    const PROGRAMS: &str = "Let other programs use Dardo";
    const ADD: &str = "Add to Claude Code";
    const ARROW: &str = "Show the arrow beside my mouse";
    const LIST: &str = "Show my list in the corner";
    const IN_SCREENSHOTS: &str = "Show Dardo in screenshots and recordings";
    const LIMITS: &str = "Show my Claude usage in the menu bar";
    const LANGUAGE: &str = "Language";

    fn with(settings: Settings) -> View {
        View {
            settings: Arc::new(settings),
            ..View::default()
        }
    }

    fn shown(own: &Own) -> Page {
        page(&ready(), own)
    }

    #[test]
    fn there_is_only_this() {
        assert_eq!(
            shown(&Own::default()).words(),
            [
                MICROPHONE,
                SIZE,
                LOGIN,
                PROGRAMS,
                ARROW,
                LIST,
                IN_SCREENSHOTS,
                LIMITS,
                LANGUAGE
            ]
        );
    }

    #[test]
    fn a_control_changes_its_own_setting_and_no_other() {
        let mut own = Own {
            microphones: vec![Input {
                id: "2".into(),
                name: "AirPods".into(),
            }],
            ..Own::default()
        };
        let usual = Settings::default();
        let page = shown(&own);
        page.turn(ARROW, !usual.companion, &mut own);
        page.turn(LIST, !usual.list_in_corner, &mut own);
        page.turn(IN_SCREENSHOTS, !usual.in_screenshots, &mut own);
        page.turn(LIMITS, !usual.shows_limits, &mut own);
        page.turn(PROGRAMS, !usual.programs_ask, &mut own);
        page.choose(MICROPHONE, "AirPods", &mut own);
        page.choose(SIZE, "Large", &mut own);
        page.choose(LANGUAGE, "Español", &mut own);
        let expected = Settings {
            companion: !usual.companion,
            list_in_corner: !usual.list_in_corner,
            in_screenshots: !usual.in_screenshots,
            shows_limits: !usual.shows_limits,
            programs_ask: !usual.programs_ask,
            microphone: Some("2".into()),
            text_size: TextSize::Large,
            shown_in: Some("es".into()),
            ..usual.clone()
        };
        assert_eq!(own.changed(&usual), expected);
        let usual = shown(&Own::default());
        for name in [ARROW, LIST, IN_SCREENSHOTS] {
            assert!(usual.is_on(name), "{name}: until they do not");
        }
        assert!(!usual.is_on(LIMITS), "not until they want it");
    }

    #[test]
    fn it_says_why_there_is_no_number() {
        let words = |used| {
            let view = View { used, ..used_up(94) };
            page(&view, &Own::default()).words().join(", ")
        };
        let why = format!("{LIMITS}, Only with a Claude plan, {LANGUAGE}");
        assert!(words(Used::NoPlan).ends_with(&why));
        assert!(words(Used::Unknown).ends_with(&format!("{LIMITS}, {LANGUAGE}")));
    }

    #[test]
    fn a_language_has_the_name_that_its_people_give_it() {
        let options = |shown_in: Option<Written>| {
            let settings = Settings {
                shown_in: shown_in.map(|language| language.code().to_owned()),
                ..Settings::default()
            };
            let view = View {
                shown_in,
                ..with(settings)
            };
            let page = page(&view, &Own::default());
            let name = if shown_in.is_some() { "Idioma" } else { LANGUAGE };
            let (options, chosen) = page.options(name);
            let own = |words: Vec<&str>| words.into_iter().map(str::to_owned).collect::<Vec<_>>();
            (own(options), chosen.map(str::to_owned))
        };
        let (names, chosen) = options(None);
        assert_eq!(chosen.as_deref(), Some("As this Mac"));
        assert_eq!(names[0], "As this Mac");
        assert!(
            ["English", "Español"]
                .iter()
                .all(|own| names.iter().any(|name| name == own))
        );
        assert_eq!(names.len(), 1 + Written::all().count());
        assert!(names[1..].is_sorted_by_key(|name| lower_without_marks(name)));
        let (names, chosen) = options(Written::of("es"));
        assert_eq!(names[0], "El de este Mac");
        assert_eq!(chosen.as_deref(), Some("Español"));
    }

    #[test]
    fn claude_code_hears_of_it_once_other_programs_may_ask() {
        let shown = |programs_ask, added_to_claude| {
            let settings = Settings {
                programs_ask,
                ..Settings::default()
            };
            let view = View {
                added_to_claude,
                ..with(settings)
            };
            page(&view, &Own::default())
        };
        let off = shown(false, false);
        assert!(!off.is_on(PROGRAMS) && !off.has(ADD));
        let (on, mut own) = (shown(true, false), Own::default());
        assert!(on.is_on(PROGRAMS));
        on.press(ADD, &mut own);
        assert!(matches!(own.wishes()[..], [Wish::AddToClaude]));
        let added = shown(true, true);
        assert!(added.words().contains(&"Added") && !added.has(ADD));
        assert!(!shown(false, true).words().contains(&"Added"));
    }

    #[test]
    fn answers_come_in_three_sizes() {
        let sizes = vec!["Standard", "Large", "Extra large"];
        let options = |page: &Page| {
            let (options, chosen) = page.options(SIZE);
            assert_eq!(options, sizes);
            chosen.map(str::to_owned)
        };
        assert_eq!(options(&shown(&Own::default())).as_deref(), Some("Standard"));
        let large = Settings {
            text_size: TextSize::ExtraLarge,
            ..Settings::default()
        };
        assert_eq!(
            options(&page(&with(large), &Own::default())).as_deref(),
            Some("Extra large")
        );
    }

    #[test]
    fn a_microphone_that_is_gone_stays_the_one() {
        let settings = Settings {
            microphone: Some("2".into()),
            ..Settings::default()
        };
        let page = page(&with(settings), &Own::default());
        assert_eq!(
            page.options(MICROPHONE),
            (
                vec!["System default", "One that is not connected"],
                Some("One that is not connected")
            )
        );
    }

    /// What is said under it.
    fn note(page: &Page) -> &str {
        let place = page.0.iter().position(|row| row.words == LOGIN).unwrap();
        let below = &page.0[place + 1];
        assert!(below.is_under, "{}", below.words);
        &below.words
    }

    #[test]
    fn it_opens_at_login_when_macos_lets_it() {
        let with = |state| {
            let login = Login { state, trouble: None };
            shown(&Own {
                login,
                ..Own::default()
            })
        };
        let mut own = Own::default();
        assert!(!with(State::Off).is_on(LOGIN));
        with(State::Off).turn(LOGIN, true, &mut own);
        assert!(matches!(own.todo[..], [Todo::OpenAtLogin(true)]));
        assert!(with(State::On).is_on(LOGIN));
        // The user has to approve it in the System Settings, and can take it back here.
        let waits = with(State::NeedsApproval);
        assert!(waits.is_on(LOGIN));
        assert_eq!(
            note(&waits),
            "Approve it in System Settings > General > Login Items & Extensions"
        );
        assert!(!with(State::Unavailable).has(LOGIN));
    }

    #[test]
    fn it_says_why_macos_did_not_let_it() {
        for (wanted, state, says) in [
            (true, State::Off, "Could not turn it on: not allowed"),
            (false, State::On, "Could not turn it off: not allowed"),
        ] {
            let trouble = Some(Trouble {
                wanted,
                why: "not allowed".into(),
            });
            let page = shown(&Own {
                login: Login { state, trouble },
                ..Own::default()
            });
            assert_eq!((page.is_on(LOGIN), note(&page)), (!wanted, says));
        }
    }
}
