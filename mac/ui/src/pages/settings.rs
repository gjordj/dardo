//! The settings: all there is to set, on one page.

use dardo_app::{REPOSITORY, Settings, Update, View, Wish};
use dardo_stage::TextSize;
use dardo_stage::brand::NAME;
use dardo_voice::login_item::State;

use super::version::news;
use super::{capital, my_words, shortcuts, with_a_note};
use crate::own::{Login, Own, Todo};
use crate::page::{Page, Row, button, choice, label, line, seconds, sets, switch, title};
use crate::shown::Window;

pub const TITLE: &str = "Settings";

pub fn page(view: &View, own: &Own) -> Page {
    let settings = &view.settings;
    let is_kept = switch(settings.record, sets(|settings, on| settings.record = on));
    let voice = [
        microphone(settings, own),
        leads_to(Window::MyWords, my_words::TITLE, "Open", "Open my words"),
        leads_to(Window::Shortcuts, shortcuts::TITLE, "Open", "Open the shortcuts"),
    ];
    let last = [
        line("Keep what I ask, what came of it and pictures, for 14 days")
            .hinted("Small pictures of the apps and pages that it opened. They stay on this Mac.")
            .with(is_kept),
        leads_to(Window::FirstSteps, "What is sent", "Read", "Read what is sent"),
        version(view),
    ];
    let first = vec![title(TITLE)];
    let all = [
        first,
        at_login(&own.login),
        voice.into(),
        recordings(view),
        vec![arrow(settings), text_size(settings), in_screenshots(settings)],
        before_it_acts(settings),
        vec![programs(view)],
        last.into(),
    ];
    Page(all.into_iter().flatten().collect())
}

/// `does` is on its button, and `name` is what VoiceOver says of that.
fn leads_to(window: Window, words: &str, does: &str, name: &str) -> Row {
    line(words).with(button(does, move |own| own.open(window)).named(name))
}

/// What there is of them is said as long as there is any, also when the switch
/// is off.
fn recordings(view: &View) -> Vec<Row> {
    let settings = &view.settings;
    let records = switch(settings.records_voice, sets(|settings, on| settings.records_voice = on));
    let records = line("Record my voice, for 7 days").with(records);
    let much = match view.recorded.as_secs() / 60 {
        _ if view.recorded.is_zero() => return vec![records],
        0 => "Less than a minute".to_owned(),
        1 => "1 minute".to_owned(),
        minutes => format!("{minutes} minutes"),
    };
    let delete = button("Delete", |own| own.wish(Wish::DeleteRecordings)).named("Delete what is recorded");
    vec![records, label(format!("{much} recorded")).close().with(delete)]
}

/// It counts down or it asks: each switch turns the other off, and asking no
/// more brings the countdown back that was there. With both off it does it at
/// once.
fn before_it_acts(settings: &Settings) -> Vec<Row> {
    let counts = switch(settings.counts_down(), sets(Settings::count_down));
    let within = seconds(
        settings.countdown,
        Settings::COUNTDOWN,
        sets(|settings, seconds| settings.countdown = seconds),
    );
    let asks = switch(settings.ask_first, sets(Settings::ask));
    let mut rows = vec![line("Count down before it sends, deletes or closes").with(counts)];
    if settings.counts_down() {
        rows.push(line("Seconds to cancel").with(within));
    }
    rows.push(line("Ask me before it sends, deletes or closes").with(asks));
    rows
}

/// Claude Code is one of them, and hears of Dardo here.
fn programs(view: &View) -> Row {
    let settings = &view.settings;
    let may = switch(settings.programs_ask, sets(|settings, on| settings.programs_ask = on));
    let row = line("Let other programs use Dardo");
    let row = match (settings.programs_ask, view.added_to_claude) {
        (false, _) => row,
        (true, true) => row.noted("Added"),
        (true, false) => row.with(button("Add to Claude Code", |own| own.wish(Wish::AddToClaude))),
    };
    row.with(may)
}

/// And where it comes from: a newer one that does not come by itself is there
/// to be fetched.
fn version(view: &View) -> Row {
    let (title, page) = match &view.update {
        Some(Update::Out(release)) => ("Download", release.page.to_string()),
        _ => ("GitHub", REPOSITORY.to_owned()),
    };
    let home = button(title, move |own| own.todo.push(Todo::Browse(page.clone())));
    let version = line(format!("{NAME} {}", view.version));
    version.noted(news(view)).loose().with(home)
}

fn at_login(Login { state, trouble }: &Login) -> Vec<Row> {
    // Only an app in its bundle can.
    if *state == State::Unavailable {
        return vec![];
    }
    let opens = switch(*state != State::Off, |on, own| own.todo.push(Todo::OpenAtLogin(on)));
    let is_waiting = *state == State::NeedsApproval;
    let approve = is_waiting.then(|| "Approve it in System Settings > General > Login Items".to_owned());
    let wrong = trouble.as_deref().map(capital).or(approve);
    with_a_note(line("Open at login").with(opens), wrong)
}

fn microphone(settings: &Settings, own: &Own) -> Row {
    let here = own
        .microphones
        .iter()
        .map(|one| (Some(one.id.clone()), one.name.clone()));
    let mut options: Vec<_> = [(None, "System default".to_owned())].into_iter().chain(here).collect();
    if !options.iter().any(|(id, _)| *id == settings.microphone) {
        options.push((settings.microphone.clone(), "One that is not connected".into()));
    }
    let choose = sets(|settings, id| settings.microphone = id);
    line("Microphone").with(choice(options, &settings.microphone, choose))
}

/// Off, it still comes with all that it has to tell.
fn arrow(settings: &Settings) -> Row {
    let stays = switch(settings.companion, sets(|settings, on| settings.companion = on));
    line("Show the arrow beside my mouse").with(stays)
}

fn text_size(settings: &Settings) -> Row {
    let sizes = [
        (TextSize::Standard, "Standard"),
        (TextSize::Large, "Large"),
        (TextSize::ExtraLarge, "Extra large"),
    ];
    let sizes = sizes.map(|(size, name)| (size, name.to_owned())).into();
    let choose = sets(|settings, size| settings.text_size = size);
    line("Text size of answers").with(choice(sizes, &settings.text_size, choose))
}

/// What the model sees of it does not change with this.
fn in_screenshots(settings: &Settings) -> Row {
    let is_there = switch(
        settings.in_screenshots,
        sets(|settings, on| settings.in_screenshots = on),
    );
    line("Show Dardo in screenshots and recordings").with(is_there)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use dardo_voice::Input;

    use super::*;
    use crate::testing::samples::{ready, release, with_news};

    const COUNTS: &str = "Count down before it sends, deletes or closes";
    const SECONDS: &str = "Seconds to cancel";
    const ASKS: &str = "Ask me before it sends, deletes or closes";
    const KEEP: &str = "Keep what I ask, what came of it and pictures, for 14 days";
    const RECORD: &str = "Record my voice, for 7 days";
    const ARROW: &str = "Show the arrow beside my mouse";
    const IN_SCREENSHOTS: &str = "Show Dardo in screenshots and recordings";
    const PROGRAMS: &str = "Let other programs use Dardo";
    const ADD: &str = "Add to Claude Code";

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
                "Settings",
                "Open at login",
                "Microphone",
                "My words",
                "Shortcuts",
                RECORD,
                ARROW,
                "Text size of answers",
                IN_SCREENSHOTS,
                COUNTS,
                SECONDS,
                ASKS,
                PROGRAMS,
                KEEP,
                "What is sent",
                &format!("{NAME} 1.2.3"),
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
        page.turn(KEEP, !usual.record, &mut own);
        page.turn(RECORD, !usual.records_voice, &mut own);
        page.turn(ARROW, !usual.companion, &mut own);
        page.turn(IN_SCREENSHOTS, !usual.in_screenshots, &mut own);
        page.turn(PROGRAMS, !usual.programs_ask, &mut own);
        page.choose("Microphone", "AirPods", &mut own);
        page.choose("Text size of answers", "Large", &mut own);
        page.set(SECONDS, 5, &mut own);
        let expected = Settings {
            countdown: 5,
            record: !usual.record,
            records_voice: !usual.records_voice,
            companion: !usual.companion,
            in_screenshots: !usual.in_screenshots,
            programs_ask: !usual.programs_ask,
            microphone: Some("2".into()),
            text_size: TextSize::Large,
            ..usual.clone()
        };
        assert_eq!(own.changed(&usual), expected);
        let usual = shown(&Own::default());
        assert!(!usual.is_on(KEEP), "until they want it");
        assert!(usual.is_on(ARROW) && usual.is_on(IN_SCREENSHOTS), "until they do not");
    }

    #[test]
    fn of_two_switches_one_turns_the_other_off() {
        let mut own = Own::default();
        let mut settings = Settings::default();
        let shown = |settings: &Settings| page(&with(settings.clone()), &Own::default());
        assert!(shown(&settings).is_on(COUNTS));
        for (switch, on, counts, asks) in [
            (ASKS, true, false, true),
            (COUNTS, true, true, false),
            (ASKS, true, false, true),
            (ASKS, false, true, false),
            (COUNTS, false, false, false),
            (ASKS, true, false, true),
            (ASKS, false, false, false),
        ] {
            shown(&settings).turn(switch, on, &mut own);
            settings = own.changed(&settings);
            let page = shown(&settings);
            assert_eq!([page.is_on(COUNTS), page.is_on(ASKS)], [counts, asks], "{switch}: {on}");
            assert_eq!(page.has(SECONDS), counts, "they are there while it counts");
        }
    }

    #[test]
    fn they_choose_how_long_they_have_to_cancel() {
        let settings = Settings {
            countdown: 7,
            ..Settings::default()
        };
        let seconds = page(&with(settings), &Own::default()).seconds(SECONDS);
        assert_eq!((seconds.least, seconds.now, seconds.most), (1, 7, 10));
    }

    #[test]
    fn what_is_recorded_can_be_deleted_also_when_the_switch_is_off() {
        assert!(!shown(&Own::default()).is_on(RECORD));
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
            let (options, chosen) = page.options("Text size of answers");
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
            page.options("Microphone"),
            (
                vec!["System default", "One that is not connected"],
                Some("One that is not connected")
            )
        );
    }

    #[test]
    fn it_leads_to_the_other_windows_and_to_its_home() {
        let mut own = Own::default();
        let page = shown(&own);
        page.press("Open my words", &mut own);
        page.press("Open the shortcuts", &mut own);
        page.press("Read what is sent", &mut own);
        page.press("GitHub", &mut own);
        let [
            Todo::Open(Window::MyWords),
            Todo::Open(Window::Shortcuts),
            Todo::Open(Window::FirstSteps),
            Todo::Browse(home),
        ] = &own.todo[..]
        else {
            panic!("four things to do");
        };
        assert_eq!(home, REPOSITORY);
    }

    #[test]
    fn a_newer_version_comes_by_itself_or_is_there_to_be_fetched() {
        let mut own = Own::default();
        let comes = page(&with_news(Update::Coming(release())), &own);
        assert_eq!(comes.words().last(), Some(&"Updating to 9.0.1"));
        assert!(comes.has("GitHub"));
        page(&with_news(Update::Out(release())), &own).press("Download", &mut own);
        assert!(matches!(&own.todo[..], [Todo::Browse(page)] if *page == release().page.to_string()));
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
        assert!(!with(State::Off).is_on("Open at login"));
        with(State::Off).turn("Open at login", true, &mut own);
        assert!(matches!(own.todo[..], [Todo::OpenAtLogin(true)]));
        assert!(with(State::On).is_on("Open at login"));
        // The user has to approve it in the System Settings, and can take it back here.
        let waits = with(State::NeedsApproval);
        assert!(waits.is_on("Open at login"));
        assert_eq!(
            waits.words()[2],
            "Approve it in System Settings > General > Login Items"
        );
        assert!(!with(State::Unavailable).has("Open at login"));
    }

    #[test]
    fn it_says_why_macos_did_not_let_it() {
        let login = Login {
            state: State::Off,
            trouble: Some("could not turn on opening at login: not allowed".into()),
        };
        let page = shown(&Own {
            login,
            ..Own::default()
        });
        assert!(!page.is_on("Open at login"));
        assert_eq!(page.words()[2], "Could not turn on opening at login: not allowed");
    }
}
