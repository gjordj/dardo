//! What there could be to see, made up.

use std::sync::Arc;
use std::time::Duration;

use dardo_app::{
    Claude, Download, Fix, Missing, Notice, Problem, Release, Settings, Sharing, Talk, Update, Used, Version, View, Way,
};
use dardo_data::Lack;
use dardo_kernel::Config;
use dardo_kernel::config::SpokenShortcut;
use dardo_protocol::brain::{By, End, Limit, Order, OrderBegan, OrderLine, Tokens};
use dardo_protocol::{Label, Mode};
use dardo_voice::Input;

use crate::own::Own;

/// Tuesday, 22 December 2026, 15:04 in Greenwich.
pub const NOW: f64 = 1_797_951_840.0;

/// They said it, and so it ended.
pub fn order(said: &str, at: f64, ended: End) -> Order {
    Order {
        at,
        said: said.into(),
        by: By::Voice,
        who: None,
        app: None,
        did: vec![],
        ended,
        why: None,
        took_ms: 2400,
    }
}

/// Another program asked for it.
pub fn asked_by(who: &str, order: Order) -> Order {
    Order {
        by: By::Typed,
        who: Some(who.into()),
        ..order
    }
}

/// `how` and `after_ms`: what came of the line, and when.
pub fn did(line: &str, on: Option<&str>, how: &str, after_ms: i64) -> OrderLine {
    OrderLine {
        line: line.into(),
        wrote: None,
        on: on.map(String::from),
        how: how.into(),
        after_ms,
        seen: None,
    }
}

/// Somebody who looks at it now.
pub fn own() -> Own {
    let input = |id: &str, name: &str| Input {
        id: id.into(),
        name: name.into(),
    };
    let mut own = Own {
        microphones: vec![
            input("1", "MacBook Pro Microphone"),
            input("2", "Studio Display Microphone"),
        ],
        ..Own::default()
    };
    own.clock.now = NOW;
    own
}

fn sharing() -> Sharing {
    let config = Config {
        provider: "claude-code:claude-opus-5-6".into(),
        decider: "local".into(),
        stt: "cohere:transcribe-2-nano".into(),
        live_provider: "claude-code:claude-opus-5-6".into(),
        ..Config::default()
    };
    Sharing::of(&config, true)
}

fn over() -> Vec<Order> {
    vec![
        order("What is on my calendar tomorrow?", NOW - 140.0, End::Done),
        order("Put the March invoices in one folder", NOW - 1500.0, End::Done),
        failed(),
        order("Mute the notifications until six", NOW - 90_000.0, End::Done),
        order("Rename the holiday photos", NOW - 700_000.0, End::Done),
    ]
}

/// With words that no line has room for.
fn failed() -> Order {
    let said = "Find the cheapest train to Valencia on Friday morning, one that is there before eleven, \
                and put it in my calendar with the seat next to the window";
    Order {
        app: Some("Safari".into()),
        did: vec![
            did("open \"Safari\"", None, "ok", 840),
            did("press cmd+l", None, "ok", 1210),
            did("type (22 letters)", Some("\"Address and search\""), "ok", 1390),
            did(
                "click @\"Friday, 25 December\"",
                None,
                "could not find \"Friday, 25 December\" on screen",
                6020,
            ),
        ],
        why: Some("the page did not load in 30 seconds".into()),
        took_ms: 36_400,
        ..order(said, NOW - 9000.0, End::Failed)
    }
}

/// So many, and the last one with all there is to say of it.
pub fn busy(orders: usize) -> View {
    let last = Order {
        app: Some("Calendar".into()),
        did: vec![
            did("open \"Calendar\"", None, "ok", 910),
            did("click 712 116", Some("\"New Event\""), "ok", 1550),
            did("type (19 letters)", Some("\"Title\""), "ok", 2030),
            did("click 380 240", Some("\"9:30\""), OrderLine::NOTHING_CHANGED, 3200),
            did("click @\"Add\"", None, "error: target_changed", 3350),
            did("press return", None, "ok", 4100),
        ],
        took_ms: 4300,
        ..order("Book the dentist for Monday at 9:30", NOW - 60.0, End::Done)
    };
    let said = [
        "Put the March invoices in one folder",
        "Find the cheapest train to Valencia on Friday morning",
        "Mute the notifications until six",
        "Rename the holiday photos",
        "Add a reminder to call the dentist",
    ];
    let more = said.into_iter().cycle().enumerate().take(orders.saturating_sub(1));
    let more = more.map(|(place, said)| {
        let ended = if place % 7 == 1 { End::ByEsc } else { End::Done };
        order(said, NOW - 9000.0 * (place + 1) as f64, ended)
    });
    View {
        orders: Arc::new([last].into_iter().chain(more).collect()),
        ..new()
    }
}

/// Somebody who has just installed it.
pub fn installed() -> View {
    View {
        settings: Arc::default(),
        asks: true,
        lacks: Lack::ALL.into(),
        ..blind()
    }
}

/// The same, without Claude Code. `None`: it has come.
pub fn without_claude(missing: Option<Missing>, comes: bool) -> View {
    let claude = Claude {
        missing,
        comes,
        trouble: None,
    };
    View {
        claude: Some(claude),
        ..installed()
    }
}

/// It did not come.
pub fn offline() -> View {
    let mut view = without_claude(Some(Missing::Program), false);
    let trouble = view.claude.as_mut().map(|claude| &mut claude.trouble);
    trouble
        .expect("it is missing")
        .replace("This Mac does not reach claude.ai.".into());
    view
}

/// They said yes, and macOS asks them for the second of three.
pub fn allowing() -> View {
    View {
        asks: false,
        lacks: [Lack::Accessibility, Lack::Screen].into(),
        asked: Some((Lack::Accessibility, Way::Asks)),
        ..installed()
    }
}

/// They did not let it hear them.
pub fn refused() -> View {
    View {
        lacks: Lack::ALL.into(),
        asked: Some((Lack::Microphone, Way::Settings)),
        ..allowing()
    }
}

/// Only a new start sees whether it may look at the screen now.
pub fn stale() -> View {
    View {
        lacks: [Lack::Screen].into(),
        asked: Some((Lack::Screen, Way::Restart)),
        ..allowing()
    }
}

/// Nothing goes on, and nothing did.
pub fn new() -> View {
    View {
        version: "1.2.3",
        settings: Arc::new(Settings {
            agreed: Some(["Anthropic".into()].into()),
            ..Settings::default()
        }),
        sharing: Some(sharing()),
        doing: Some(Label::Listening),
        talk: Talk::LiveStarts,
        ..View::default()
    }
}

/// It hears them, and waits for what they say.
pub fn ready() -> View {
    View {
        orders: Arc::new(over()),
        talk: Talk::Live {
            with: "Claude".into(),
            fps: Some(1.0),
        },
        ..new()
    }
}

/// It hears them, and nothing comes of it yet.
pub fn without_internet() -> View {
    View {
        is_offline: true,
        ..ready()
    }
}

/// One that is newer than this program will be for long.
pub fn release() -> Release {
    let page = "https://github.com/manurueda/dardo/releases/tag/v9.0.1";
    Release {
        version: Version::read("9.0.1").expect("a version"),
        page: page.parse().expect("an address"),
    }
}

/// Somebody has looked for a newer one, and this came of it.
pub fn with_news(update: Update) -> View {
    View {
        update: Some(update),
        ..ready()
    }
}

/// All of it as it is, but with other settings.
pub fn with(mut view: View, change: impl FnOnce(&mut Settings)) -> View {
    change(Arc::make_mut(&mut view.settings));
    view
}

/// Who mutes it with keys of their own.
pub fn with_keys(keys: &str) -> View {
    with(ready(), |settings| {
        settings.talk = Some(keys.parse().expect("a shortcut"));
    })
}

/// Their own words, the last one at the end.
pub fn with_words(words: &[&str]) -> View {
    with(ready(), |settings| {
        settings.words = words.iter().map(|word| word.to_string()).collect();
    })
}

/// What they say, and what it stands for, the last one at the end.
pub fn with_shortcuts(shortcuts: &[(&str, &str)]) -> View {
    let shortcuts = shortcuts.iter().map(|&(says, means)| SpokenShortcut {
        says: says.into(),
        means: means.into(),
    });
    with(ready(), |settings| settings.shortcuts = shortcuts.collect())
}

/// Somebody who wants to know what the speech model makes of what they say.
pub fn recorded() -> View {
    View {
        recorded: Duration::from_secs(14 * 60 + 20),
        tokens: Some((
            Tokens {
                input: 1_234_000,
                cached: 1_100_000,
                output: 34_000,
                microdollars: 986_000,
                unpriced: 0,
            },
            NOW,
        )),
        ..with(ready(), |settings| settings.records_voice = true)
    }
}

/// So many percent of the week that their plan has, and they want to see it. It begins
/// anew on Monday at seven.
pub fn used_up(percent: u32) -> View {
    let limit = Limit {
        hours: 168,
        percent,
        until: NOW + 5.0 * 86_400.0 + 57_360.0,
    };
    View {
        used: Used::So(limit),
        ..with(ready(), |settings| settings.shows_limits = true)
    }
}

/// They turned that off.
pub fn muted() -> View {
    View {
        talk: Talk::Off,
        ..with(ready(), |settings| settings.live = false)
    }
}

/// They talk to somebody else.
pub fn on_a_call() -> View {
    View {
        talk: Talk::Waits("Zoom uses the microphone".into()),
        ..ready()
    }
}

/// It cannot hear them before it has what it hears with.
pub fn loading() -> View {
    View {
        download: Some(Download {
            spec: "cohere:transcribe-2-nano".into(),
            share: Ok(0.62),
        }),
        ..new()
    }
}

pub fn working() -> View {
    let began = OrderBegan {
        at: NOW - 4.0,
        said: "Tell Ana that I am late".into(),
        who: None,
    };
    View {
        doing: Some(Label::Working),
        goes_on: Some(began),
        ..ready()
    }
}

/// It works behind their windows.
pub fn behind() -> View {
    with(ready(), |settings| settings.mode = Mode::Background)
}

pub fn broken() -> View {
    View {
        problem: Some(Problem {
            notice: Notice::new(
                "Claude Code is not signed in",
                "Claude Code is not signed in. Run claude in Terminal once and sign in.",
            ),
            fix: Fix::Models,
        }),
        talk: Talk::LiveStarts,
        ..ready()
    }
}

pub fn blind() -> View {
    View {
        problem: Some(Problem {
            notice: Notice::new("Allow Screen Recording", Lack::Screen.fix()),
            fix: Fix::Allow(Lack::Screen),
        }),
        lacks: [Lack::Screen].into(),
        ..new()
    }
}
