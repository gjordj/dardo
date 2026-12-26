//! The panel that opens from the menu bar: the settings, small. How things
//! are, what is wrong if anything is, what they asked for last, and what one
//! wants at hand.

use dardo_app::{Fix, Settings, Status, Talk, View, Wish};
use dardo_language::{Texts, texts};
use dardo_protocol::Mode;

use super::first_steps::{self, Step};
use super::how::how;
use super::limits::used_now;
use super::mute_keys::{how_to_mute, keys, trouble};
use super::order::{line_of, line_of_open};
use super::tokens::used_today;
use super::{apart, history};
use crate::clock::Day;
use crate::own::{Own, Todo};
use crate::page::{Light, Mark, Page, Row, bare, button, label, line, pale, primary, sentence, sets, switch};
use crate::shown::Window;

/// So many of what they asked for. The history has all of it.
const LAST: usize = 5;

pub fn page(view: &View, own: &Own) -> Page {
    let texts = texts(view.shown_in);
    let mut wrong = what_is_wrong(view, texts);
    wrong.extend(trouble(&view.settings, own, &texts.keys).map(sentence));
    let used = used_now(view, own).into_iter().chain(used_today(view, own));
    let last = [behind(view, texts)].into_iter().chain(used);
    let all = [
        vec![head(view, own, texts)],
        wrong,
        apart(last_orders(view, own, texts)),
        apart(last.collect()),
        foot(view, texts),
    ];
    Page(all.into_iter().flatten().collect())
}

/// How it is, and what mutes it: a tap of the keys does the same as the
/// switch.
fn head(view: &View, own: &Own, texts: &Texts) -> Row {
    let says = match own.is_recording {
        true => texts.menu_box.press_the_keys.into(),
        false => how(view),
    };
    let dart = Mark::Dart(light(view.status()));
    let row = line(says).marked(dart, texts).loose();
    let live = switch(view.settings.live, |on, own| own.wish(Wish::Live(on)));
    let keys = keys(&view.settings, own, texts);
    let row = row.with(keys).with(live.named(texts.menu_box.live));
    row.hinted(how_to_mute(&view.settings, own, &texts.keys))
}

fn light(status: Status) -> Light {
    match status {
        Status::Listening | Status::Thinking | Status::Working => Light::Bright,
        Status::NeedsYou | Status::Asking => Light::Waits,
        Status::Offline => Light::Offline,
        Status::Ready | Status::Starting | Status::Paused => Light::Off,
    }
}

/// One thing at a time, with the button that puts it right if it does not go
/// on by itself.
fn what_is_wrong(view: &View, texts: &Texts) -> Vec<Row> {
    if let Some((what_for, step)) = first_steps::next(view) {
        return vec![missing(what_for, step, texts)];
    }
    if let Some(problem) = &view.problem {
        let button = match problem.fix {
            Fix::OpenSettings => {
                let open = texts.first_steps.open_system_settings;
                primary(open, |own| own.wish(Wish::OpenSystemSettings))
            }
            _ => primary(texts.menu_box.try_again, |own| own.wish(Wish::Again)),
        };
        return vec![sentence(&problem.notice.full), bare(button).close()];
    }
    let another_app = match &view.talk {
        Talk::Waits(why) => Some(why),
        _ => None,
    };
    let why = view.live_waits.as_ref().map(|why| &why.full).or(another_app);
    why.map(sentence).into_iter().collect()
}

fn missing(what_for: &str, step: Step, texts: &Texts) -> Row {
    let row = line(what_for);
    let way_on = match step {
        Step::Wait => return row.marked(Mark::Runs, texts),
        // They agree only to what they can read, and that is there.
        Step::Agree => primary(texts.menu_box.read, |own| own.open(Window::FirstSteps)),
        _ => primary(step.title(&texts.first_steps), move |own| step.go(own)),
    };
    let name = format!("{}, {what_for}", way_on.name);
    row.with(way_on.named(name))
}

/// The one that goes on comes first.
fn last_orders(view: &View, own: &Own, texts: &Texts) -> Vec<Row> {
    let (goes_on, reads) = (view.goes_on.iter(), view.shown_in);
    let goes_on = goes_on.map(|order| (order.at, line_of_open(order, when(order.at, own), reads)));
    let over = view.orders.iter();
    let over = over.map(|order| (order.at, line_of(order, when(order.at, own), reads)));
    let last = goes_on.chain(over).take(LAST);
    let rows: Vec<Row> = last
        .map(|(at, row)| row.opens(move |own| history::open_at(at, own)))
        .collect();
    if rows.is_empty() {
        return vec![pale(texts.menu_box.say_something)];
    }
    rows
}

/// Of another day, that says more than the time.
fn when(at: f64, own: &Own) -> String {
    match own.clock.day(at) {
        Day::Today => own.clock.time(at),
        _ => own.clock.day_name(at),
    }
}

fn behind(view: &View, texts: &Texts) -> Row {
    let is_behind = view.settings.mode == Mode::Background;
    line(texts.menu_box.works_behind).with(switch(is_behind, sets(stay_behind)))
}

/// Otherwise it uses their mouse and keyboard, and they have just said so.
fn stay_behind(settings: &mut Settings, on: bool) {
    settings.mode = if on { Mode::Background } else { Mode::Drive };
    settings.drive |= !on;
}

/// Nobody has to look in the settings whether they are recorded: it is their
/// voice, and that of whoever is near them. That has a line of its own, for
/// beside the buttons there is no room for it in most languages.
fn foot(view: &View, all: &Texts) -> Vec<Row> {
    let texts = &all.menu_box;
    let settings = button(texts.settings, |own| own.open(Window::Settings));
    let settings = settings.named(texts.open_the_settings);
    let quit = button(texts.quit, |own| own.todo.push(Todo::Quit));
    let buttons = bare(settings).with(quit).loose();
    if !view.settings.records_voice || !view.hears() {
        return vec![buttons];
    }
    let records = label(texts.records).marked(Mark::Runs, all).wrapped().loose();
    vec![records, buttons]
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_app::{Missing, Notice, Problem, Way};
    use dardo_data::Lack;
    use dardo_language::Written;
    use dardo_protocol::Label;
    use dardo_protocol::brain::{End, OrderBegan, Tokens};

    use super::*;
    use crate::testing::samples::{
        self, NOW, allowing, blind, installed, new, on_a_call, order, own, ready, refused, stale, without_claude,
        without_internet, working,
    };

    const BEHIND: &str = "Work behind my windows";

    fn doing(label: Label) -> View {
        View {
            doing: Some(label),
            talk: Talk::LiveStarts,
            ..View::default()
        }
    }

    fn with(settings: Settings) -> View {
        View {
            settings: Arc::new(settings),
            ..ready()
        }
    }

    fn muted() -> View {
        View {
            talk: Talk::Off,
            ..with(Settings {
                live: false,
                ..Settings::default()
            })
        }
    }

    fn broken(fix: Fix) -> View {
        View {
            problem: Some(Problem {
                notice: Notice::new("It does not work", "It does not work, and this is why."),
                fix,
            }),
            ..doing(Label::Listening)
        }
    }

    fn shown(view: &View) -> Page {
        page(view, &own())
    }

    /// What there is only when something is wrong.
    fn wrong(view: &View) -> Vec<Row> {
        let usual = View {
            problem: None,
            claude: None,
            lacks: [].into(),
            asks: false,
            asked: None,
            live_waits: None,
            talk: Talk::LiveStarts,
            ..view.clone()
        };
        let (rows, usual) = (shown(view).0, shown(&usual).0.len());
        let more = rows.len() - usual;
        rows.into_iter().skip(1).take(more).collect()
    }

    #[test]
    fn there_is_only_this() {
        let asked = [
            ["What is on my calendar tomorrow?", "15:01"],
            ["Put the March invoices in one folder", "14:39"],
        ];
        let with = |tokens| View {
            tokens,
            orders: ready().orders[..2].to_vec().into(),
            ..ready()
        };
        let mut words = [&["Listening"][..], &asked.concat(), &[BEHIND]].concat();
        let page = shown(&with(None));
        assert_eq!(page.words(), words);
        for name in ["Mute and unmute", "Live", BEHIND, "Open the settings", "Quit"] {
            assert!(page.has(name), "{name}");
        }
        let used = Tokens {
            input: 1_234_000,
            cached: 1_100_000,
            output: 34_000,
            microdollars: 986_000,
            unpriced: 0,
        };
        words.extend(["Tokens today", "1.2M in, 34k out, about $0.99"]);
        assert_eq!(shown(&with(Some((used, NOW)))).words(), words);
    }

    #[test]
    fn who_reads_spanish_reads_all_of_it_in_spanish() {
        let shown_in = Written::of("es");
        let mut own = own();
        own.clock.language = shown_in;
        let view = |view: View| View { shown_in, ..view };
        let page_of = |view: &View| page(view, &own);
        let new = page_of(&view(new()));
        assert_eq!(
            new.words(),
            ["Arrancando", "Di «abre Notas»", "Trabajar detrás de mis ventanas"]
        );
        for name in ["Silenciar y volver a oír", "Escuchar", "Abrir los ajustes", "Salir"] {
            assert!(new.has(name), "{name}");
        }
        let asks = page_of(&view(installed()));
        assert!(asks.has("Leer, Qué se envía"), "{:?}", asks.words());
        let blind = page_of(&view(blind()));
        assert!(blind.has("Permitir, Ver tu pantalla"), "{:?}", blind.words());
    }

    #[test]
    fn it_begins_with_how_things_are() {
        for (view, light, words) in [
            (ready(), Light::Bright, "Listening"),
            (muted(), Light::Off, "Muted"),
            (on_a_call(), Light::Off, "Can't hear you"),
            (doing(Label::Thinking), Light::Bright, "Thinking"),
            (doing(Label::Working), Light::Bright, "Working"),
            (doing(Label::Asking), Light::Waits, "Waiting for you"),
            (broken(Fix::Again), Light::Waits, "Needs you"),
            (doing(Label::Listening), Light::Off, "Starting"),
            (View::default(), Light::Off, "Starting"),
            (without_internet(), Light::Offline, "No internet"),
        ] {
            let first = &shown(&view).0[0];
            assert_eq!((&*first.words, first.mark), (words, Some(Mark::Dart(light))));
        }
    }

    #[test]
    fn live_is_as_they_left_it_whatever_goes_on() {
        assert!(shown(&ready()).is_on("Live") && !shown(&muted()).is_on("Live"));
        assert!(shown(&on_a_call()).is_on("Live"), "nobody muted it");
        let holds_the_keys = |view: View| View {
            talk: Talk::Held,
            ..view
        };
        assert!(shown(&holds_the_keys(ready())).is_on("Live"));
        assert!(!shown(&holds_the_keys(muted())).is_on("Live"));
        let mut own = own();
        shown(&ready()).turn("Live", true, &mut own);
        shown(&ready()).turn("Live", false, &mut own);
        assert!(matches!(own.wishes()[..], [Wish::Live(true), Wish::Live(false)]));
    }

    #[test]
    fn while_it_waits_for_other_keys_it_says_so_in_place_of_how_it_is() {
        let mut own = own();
        let tip = |own: &Own| page(&ready(), own).0[0].tip.clone();
        assert!(tip(&own).starts_with("Press Control twice to mute"));
        page(&ready(), &own).choose("Mute and unmute", "Other keys…", &mut own);
        let waits = page(&ready(), &own);
        assert_eq!((waits.words()[0], &*tip(&own)), ("Press the keys", ""));
        own.pressed("cmd+space".parse().unwrap(), &Settings::default());
        assert!(page(&ready(), &own).words()[1].contains("Spotlight"));
        waits.press("Cancel", &mut own);
        assert_eq!(page(&ready(), &own).words()[0], "Listening");
        own.keyboard.dictates = true;
        assert!(page(&ready(), &own).words()[1].contains("Control twice"));
    }

    #[test]
    fn it_works_behind_their_windows_or_with_their_mouse() {
        let mut own = own();
        let drives = Settings::default();
        assert!(!shown(&with(drives.clone())).is_on(BEHIND));
        shown(&with(drives.clone())).turn(BEHIND, true, &mut own);
        let behind = Settings {
            drive: false,
            ..own.changed(&drives)
        };
        assert_eq!(behind.mode, Mode::Background);
        assert!(shown(&with(behind.clone())).is_on(BEHIND));
        shown(&with(behind.clone())).turn(BEHIND, false, &mut own);
        let drives = own.changed(&behind);
        assert_eq!((drives.mode, drives.drive), (Mode::Drive, true), "nothing is asked");
    }

    #[test]
    fn it_leads_to_the_settings_and_to_the_end() {
        let mut own = own();
        shown(&ready()).press("Open the settings", &mut own);
        shown(&ready()).press("Quit", &mut own);
        assert!(matches!(own.todo[..], [Todo::Open(Window::Settings), Todo::Quit]));
    }

    #[test]
    fn what_they_asked_for_last_is_there_with_when_and_how_it_went() {
        let ago = |seconds: f64, said: &str, ended| order(said, NOW - seconds, ended);
        let orders = vec![
            ago(60.0, "next tab", End::Done),
            ago(600.0, "find a train", End::Failed),
            ago(90_000.0, "read the mail", End::ByEsc),
            ago(700_000.0, "mute the bell", End::Done),
            ago(700_060.0, "scroll down", End::Done),
        ];
        let view = View {
            orders: Arc::new(orders),
            ..new()
        };
        let read = |view: &View| {
            let rows = shown(view).0.into_iter().filter(|row| row.press.is_some());
            rows.map(|row| (row.words, row.note, row.mark)).collect::<Vec<_>>()
        };
        let failed = Some(Mark::Failed);
        let all = [
            ("next tab", "15:03", None),
            ("find a train", "14:54", failed),
            ("read the mail", "Yesterday", failed),
            ("mute the bell", "Dec 14", None),
            ("scroll down", "Dec 14", None),
        ];
        let row = |(words, note, mark): (&str, &str, _)| (words.to_owned(), note.to_owned(), mark);
        assert_eq!(read(&view), all.map(row));
        let began = OrderBegan {
            at: NOW,
            said: "tidy\nup".into(),
            who: None,
        };
        let goes_on = View {
            goes_on: Some(began),
            ..view
        };
        let mut now = vec![row(("tidy up", "15:04", Some(Mark::Runs)))];
        now.extend(all[..4].iter().copied().map(row));
        assert_eq!(read(&goes_on), now, "the oldest makes room");
    }

    #[test]
    fn a_click_opens_the_history_there() {
        let mut own = own();
        own.search = "photos".into();
        shown(&ready()).open("Put the March invoices in one folder", &mut own);
        assert_eq!((own.order, &*own.search), (Some(ready().orders[1].at), ""));
        assert!(matches!(own.todo[..], [Todo::Open(Window::History)]));
        // The history has it once it is over.
        let view = working();
        let began = view.goes_on.clone().unwrap();
        shown(&view).open(&began.said, &mut own);
        assert_eq!(own.order, Some(began.at));
    }

    #[test]
    fn before_they_ask_for_anything_it_says_what_they_can_say() {
        let rows = shown(&new()).0;
        assert_eq!(&*rows[1].words, "Say “open Notes”");
        assert!(rows[1].press.is_none(), "nothing is behind it");
    }

    #[test]
    fn what_is_missing_comes_with_the_button_that_brings_it() {
        let agreed = |view: View| View { asks: false, ..view };
        let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
        type Does = fn(&Todo) -> bool;
        let claude: Does = |todo| matches!(todo, Todo::Wish(Wish::Claude));
        let allows: Does = |todo| matches!(todo, Todo::Wish(Wish::Agree(true) | Wish::Allow));
        let settings: Does = |todo| matches!(todo, Todo::Wish(Wish::OpenSystemSettings));
        let restarts: Does = |todo| matches!(todo, Todo::Restart);
        let reads: Does = |todo| matches!(todo, Todo::Open(Window::FirstSteps));
        for (view, what_for, button, does) in [
            (
                without_claude(program, false),
                "Think with Claude Code",
                "Install",
                claude,
            ),
            (
                without_claude(sign_in, true),
                "Think with Claude Code",
                "Sign in",
                claude,
            ),
            (installed(), "What is sent", "Read", reads),
            (agreed(installed()), "Hear you", "Allow", allows),
            (blind(), "See your screen", "Allow", allows),
            (refused(), "Hear you", "Allow", settings),
            (stale(), "See your screen", "Restart Dardo", restarts),
        ] {
            let mut own = own();
            let [row] = &wrong(&view)[..] else {
                panic!("{what_for}: one thing at a time");
            };
            assert_eq!(row.words, what_for);
            shown(&view).press(&format!("{button}, {what_for}"), &mut own);
            assert!(
                !own.todo.is_empty() && own.todo.iter().all(does),
                "{what_for}, {button}"
            );
        }
    }

    #[test]
    fn while_macos_asks_or_claude_code_comes_there_is_nothing_to_press() {
        let comes = without_claude(Some(Missing::Program), true);
        assert!(matches!(allowing().asked, Some((Lack::Accessibility, Way::Asks))));
        for (view, what_for) in [
            (comes, "Think with Claude Code"),
            (allowing(), "Click and type for you"),
        ] {
            let [row] = &wrong(&view)[..] else {
                panic!("{what_for}: one thing at a time");
            };
            assert_eq!((&*row.words, row.mark), (what_for, Some(Mark::Runs)));
            assert!(row.controls.is_empty());
        }
    }

    #[test]
    fn a_problem_comes_with_what_puts_it_right() {
        let mut own = own();
        for fix in [Fix::Again, Fix::Models] {
            let page = shown(&broken(fix));
            assert_eq!(page.words()[1], "It does not work, and this is why.");
            page.press("Try again", &mut own);
            assert!(matches!(own.wishes()[..], [Wish::Again]));
        }
        shown(&broken(Fix::OpenSettings)).press("Open System Settings", &mut own);
        assert!(matches!(own.wishes()[..], [Wish::OpenSystemSettings]));
    }

    #[test]
    fn it_says_why_it_cannot_hear_them_and_that_is_all() {
        let waits = View {
            live_waits: Some(Notice::new("Live waits", "The microphone is gone.")),
            ..doing(Label::Listening)
        };
        for (view, why) in [
            (&waits, "The microphone is gone."),
            (&on_a_call(), "Zoom uses the microphone"),
        ] {
            assert_eq!(shown(view).words()[..2], ["Can't hear you", why]);
            let [row] = &wrong(view)[..] else {
                panic!("it goes on by itself");
            };
            assert!(row.controls.is_empty());
        }
        let problem = broken(Fix::Again).problem;
        let words = shown(&View { problem, ..waits });
        assert!(
            !words.words().contains(&"The microphone is gone."),
            "one thing at a time"
        );
    }

    #[test]
    fn it_says_that_it_records_them_for_as_long_as_it_does() {
        let says = |view: &View, records_voice| {
            let view = samples::with(view.clone(), |settings| settings.records_voice = records_voice);
            let mut runs = shown(&view).0.into_iter().filter(|row| row.mark == Some(Mark::Runs));
            runs.next().map(|row| row.words)
        };
        assert_eq!(says(&ready(), true).as_deref(), Some("Recording your voice"));
        for (view, on) in [(ready(), false), (muted(), true), (on_a_call(), true)] {
            assert_eq!(says(&view, on), None, "{:?}", view.talk);
        }
    }
}
