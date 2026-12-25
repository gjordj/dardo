//! `dardo doctor`: what works on this computer, and what to fix, in plain
//! words. A key is named by its variable and never shown.

mod access;
mod app;

use std::future::ready;
use std::path::Path;

use dardo_http::Http;
use dardo_kernel::config::Env;
use dardo_kernel::keyless::{who_listens, who_talks};
use dardo_kernel::model::StreamTiming;
use dardo_kernel::redact::{self, redact};
use dardo_kernel::{Config, Message, Model, Role, Turn};
use dardo_models::accounts::{self, Report};
use futures_util::TryStreamExt;
use tokio::time::Instant;

use self::access::{Access, Computer};
use self::app::App;
use crate::args::Doctor;
use crate::given::{keep_to_the_named, name_a_model};
use crate::live::longer_silence;
use crate::{Failure, runtime, tell};

/// What was found on this computer.
struct Facts {
    planner: Access,
    decider: Access,
    speech: Access,
    live: Access,
    /// The ports of the user's brains; 0 is the one inside the Mac app.
    brains: Vec<u16>,
    /// Who is signed in to which program.
    programs: [String; 2],
    folder: Vec<String>,
    /// What came of one word to the planner. `None`: nobody asked for it.
    ping: Option<Result<String, String>>,
}

pub fn run(args: Doctor, env: Env) -> Result<(), Failure> {
    let mut config = args.settings.load(env)?;
    redact::remember(redact::secrets_in(&config));
    let home = config.env.home();
    // The others have a program for a terminal, with its brain in it and no ear.
    let app = cfg!(target_os = "macos").then(|| App::look(&home));
    let facts = runtime::run(async {
        let http = Http::new();
        let accounts = accounts::check(&config).await;
        // As the program for a terminal does there, which asks before anybody
        // sees the screen.
        if !cfg!(target_os = "macos") {
            name_a_model(&mut config, &http, ready(accounts.plans())).await;
        }
        keep_to_the_named(&mut config);
        if let Some(spec) = who_listens(&config) {
            config.stt = spec.into();
        }
        if let Some(spec) = who_talks(&config) {
            config.live_provider = spec;
        }
        config.notes.extend(longer_silence(&config));
        let brains = dardo_server::answering(&home).await;
        look(&config, &http, accounts, brains, args.ping).await
    })?;
    let report = facts.map(|facts| report(&config, app.as_ref(), &facts));
    for line in report.into_iter().flatten() {
        tell(nameless(&redact(&line), &home));
    }
    Ok(())
}

/// People paste this where others read it, and the name of their folder is
/// often their own.
fn nameless(line: &str, home: &Path) -> String {
    match home.to_str() {
        Some(home) if home.len() > 1 => line.replace(home, "~"),
        _ => line.into(),
    }
}

async fn look(config: &Config, http: &Http, accounts: Report, brains: Vec<u16>, ping: bool) -> Facts {
    let computer = Computer {
        config,
        http,
        accounts: &accounts,
    };
    let planner = computer.planner().await;
    let mut said = None;
    if ping
        && planner.problem.is_none()
        && let Ok(model) = dardo_models::make(&config.provider, config, http)
    {
        said = Some(ask(&*model).await);
    }
    Facts {
        planner,
        decider: computer.decider().await,
        speech: computer.speech().await,
        live: computer.live().await,
        brains,
        folder: dardo_data::report(&config.data_dir),
        ping: said,
        programs: accounts.programs,
    }
}

/// One word from the model, and how long it took.
async fn ask(model: &dyn Model) -> Result<String, String> {
    let timing = StreamTiming::start();
    let turn = Turn {
        messages: &[Message::new(Role::User, "Reply with the single word: ok")],
        images: &[],
        max_tokens: 20,
        timing: &timing,
    };
    let text: Result<String, _> = model.stream(turn).try_collect().await;
    let text = text.map_err(|why| why.to_string().chars().take(160).collect::<String>())?;
    let word: String = text.trim().chars().take(20).collect();
    if word.is_empty() {
        return Err("no text returned within the 20-token ping limit".into());
    }
    let ms = |at: Option<Instant>| (at.unwrap_or_else(Instant::now) - timing.started).as_millis();
    let (first, total) = (ms(timing.first_token()), ms(timing.done()));
    Ok(format!("first token {first} ms, total {total} ms, reply {word:?}"))
}

fn report(config: &Config, app: Option<&App>, facts: &Facts) -> Vec<String> {
    let parts = [
        vec![format!("dardo {} doctor", env!("CARGO_PKG_VERSION"))],
        app.map(App::lines).unwrap_or_default(),
        picks(config, facts),
        surroundings(app, facts),
        ping(config, facts),
        notes(config, app, facts),
        to_do(config, app, facts),
    ];
    let parts: Vec<_> = parts.into_iter().filter(|lines| !lines.is_empty()).collect();
    parts.join(&String::new())
}

fn picks(config: &Config, facts: &Facts) -> Vec<String> {
    let line = |job, spec, access: &Access| format!("  {job:<16} {spec}, {}", access.state);
    vec![
        "What the settings pick:".into(),
        line("Model", &config.provider, &facts.planner),
        line("Safety checker", &config.decider, &facts.decider),
        line("Push to talk", &config.stt, &facts.speech),
        line("Live", &config.live_provider, &facts.live),
    ]
}

fn surroundings(app: Option<&App>, facts: &Facts) -> Vec<String> {
    let brain = |port: &u16| match port {
        0 => "inside the Mac app".into(),
        port => format!("on 127.0.0.1:{port}"),
    };
    let brains: Vec<_> = facts.brains.iter().map(brain).collect();
    let mut lines = vec![
        match (&brains[..], app) {
            ([], Some(_)) => "Brain: not running (Dardo.app starts one by itself; by hand: dardo serve)".into(),
            ([], None) => "Brain: part of this program (for a front end of your own: dardo serve)".into(),
            (brains, _) => format!("Brain: running {}", brains.join(", ")),
        },
        "Agent CLIs signed in on this computer (their own status command only):".into(),
    ];
    lines.extend(facts.programs.iter().map(|line| format!("  {line}")));
    lines.extend_from_slice(&facts.folder);
    lines
}

fn ping(config: &Config, facts: &Facts) -> Vec<String> {
    let said = match &facts.ping {
        Some(Ok(reply)) => format!("ok, {reply}"),
        Some(Err(why)) => format!("FAIL, {why}"),
        None => return vec![],
    };
    vec![
        "Ping (a tiny text request, provider charges may apply):".into(),
        format!("  {}: {said}", config.provider),
    ]
}

/// Why nobody can talk to it.
fn voice(config: &Config, facts: &Facts) -> impl Iterator<Item = String> {
    let jobs = [
        stopped("speech-to-text", &config.stt, &facts.speech),
        stopped("Live model", &config.live_provider, &facts.live),
    ];
    jobs.into_iter().flatten()
}

fn stopped(what: &str, spec: &str, access: &Access) -> Option<String> {
    let problem = access.problem.as_ref()?;
    Some(format!("The {what} {spec} {problem}"))
}

/// What is good to know and needs no fix.
fn notes(config: &Config, app: Option<&App>, facts: &Facts) -> Vec<String> {
    let voice = voice(config, facts)
        .filter(|_| app.is_none())
        .map(|problem| format!("{problem} Only a front end of your own has a use for it: here you write."));
    let app = app
        .and_then(App::model)
        .map(|model| format!("This is about a brain you start in this terminal. Dardo.app uses {model}, and no keys."));
    let checker = facts.decider.problem.as_ref().map(|problem| {
        let spec = &config.decider;
        format!("The safety checker {spec} {problem} Until then Dardo uses the offline 'local' checker or asks you.")
    });
    let notes = app.into_iter().chain(config.notes.iter().cloned());
    let notes = notes.chain(checker).chain(voice);
    notes.map(|note| format!("Note: {note}")).collect()
}

fn to_do(config: &Config, app: Option<&App>, facts: &Facts) -> Vec<String> {
    let mut fixes = app.map(App::fixes).unwrap_or_default();
    fixes.extend(stopped("configured model", &config.provider, &facts.planner));
    if app.is_some() {
        fixes.extend(voice(config, facts));
    }
    if let Some(Err(_)) = facts.ping {
        let spec = &config.provider;
        fixes.push(format!(
            "Check the ping result above for {spec}. Verify the model name and access."
        ));
    }
    if !fixes.is_empty() {
        let numbered = (1..).zip(&fixes).map(|(i, fix)| format!("  {i}. {fix}"));
        return [format!("To fix ({}):", fixes.len())]
            .into_iter()
            .chain(numbered)
            .collect();
    }
    let is_coming = facts.speech.is_coming || facts.live.is_coming;
    let next = match app {
        None => "Write down what you want done: dardo",
        Some(app) if app.is_here() && is_coming => "The speech model is on its way: once it is here, say “open Notes”.",
        Some(app) if app.is_here() => "Open Dardo.app and say “open Notes”.",
        Some(_) if !facts.brains.is_empty() => "The brain is running.",
        Some(_) => "Start the brain with: dardo serve",
    };
    vec![format!("All good. {next}")]
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use dardo_data::Lack;
    use dardo_http::testing::{Answer, StubServer};
    use dardo_kernel::ModelError;
    use dardo_kernel::testing::{Reply, ScriptedModel};

    use super::access::testing::{accounts, config};
    use super::app::testing::{app, nowhere};
    use super::*;

    /// All is well.
    fn facts() -> Facts {
        Facts {
            planner: Access::ready("Claude Code at /bin/x, signed in"),
            decider: Access::ready("needs no key"),
            speech: Access::ready("downloaded"),
            live: Access::ready("Claude Code at /bin/x, signed in"),
            brains: vec![8765],
            programs: accounts(false, false).programs,
            folder: vec!["Data folder: /nowhere (not created yet)".into()],
            ping: None,
        }
    }

    #[test]
    fn a_computer_where_all_is_well() {
        let words = report(&config(&[]), Some(&nowhere()), &facts()).join("\n");
        let expected = format!(
            "dardo {} doctor

Dardo.app: not found in /Applications or ~/Applications.

What the settings pick:
  Model            claude-code:claude-sonnet-5-6, Claude Code at /bin/x, signed in
  Safety checker   local, needs no key
  Push to talk     cohere:transcribe-2-nano, downloaded
  Live             claude-code:claude-sonnet-5-6, Claude Code at /bin/x, signed in

Brain: running on 127.0.0.1:8765
Agent CLIs signed in on this computer (their own status command only):
  one
  two
Data folder: /nowhere (not created yet)

All good. The brain is running.",
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(words, expected);
    }

    /// The sections that messages of any program name, as in "(README: Models)".
    fn sections_named_in(folder: &Path) -> Vec<String> {
        let mut named = vec![];
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                named.extend(sections_named_in(&path));
            } else if path.extension().is_some_and(|it| it == "rs") {
                let code = fs::read_to_string(&path).unwrap();
                let named_here = code.split(concat!("(README", ": ")).skip(1);
                // A long message goes on in the next line of the code.
                let whole = |rest: &str| rest.split(')').next().unwrap().replace('\\', "");
                named.extend(named_here.map(|rest| whole(rest).split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
        named
    }

    #[test]
    fn a_section_of_the_readme_that_a_message_names_is_there() {
        let whole = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let readme = fs::read_to_string(whole.join("README.md")).unwrap();
        let titles: Vec<&str> = readme.lines().filter(|line| line.starts_with('#')).collect();
        let is_there = |section: &str| {
            titles
                .iter()
                .any(|title| title.trim_start_matches('#').trim() == section)
        };
        let named: Vec<String> = ["brain", "console", "linux", "mac", "windows"]
            .iter()
            .flat_map(|folder| sections_named_in(&whole.join(folder)))
            .collect();
        assert!(
            !named.is_empty(),
            "no message names one: this test looks in the wrong place"
        );
        for section in named {
            assert!(is_there(&section), "the README has no {section:?}");
        }
    }

    #[test]
    fn nobody_is_named() {
        for (home, line, expected) in [
            (
                "/Users/dana",
                "claude at /Users/dana/.local/bin/claude",
                "claude at ~/.local/bin/claude",
            ),
            (
                r"C:\Users\dana",
                r"Data folder: C:\Users\dana\.dardo",
                r"Data folder: ~\.dardo",
            ),
            // Where there is none, a `/` or a `.` is not a name.
            ("/", "/usr/bin/codex", "/usr/bin/codex"),
            (".", "v0.3.0", "v0.3.0"),
        ] {
            assert_eq!(nameless(line, Path::new(home)), expected);
        }
    }

    #[test]
    fn what_stops_a_job_is_a_numbered_fix() {
        let facts = Facts {
            planner: Access::stopped("x", "needs A_KEY."),
            speech: Access::stopped("x", "is not downloaded."),
            live: Access::stopped("x", "cannot run."),
            ping: Some(Err("model unavailable".into())),
            ..facts()
        };
        let report = report(&config(&[]), Some(&nowhere()), &facts).join("\n");
        let (_, end) = report.split_once("\n\nPing ").unwrap();
        assert_eq!(
            end,
            "(a tiny text request, provider charges may apply):
  claude-code:claude-sonnet-5-6: FAIL, model unavailable

To fix (4):
  1. The configured model claude-code:claude-sonnet-5-6 needs A_KEY.
  2. The speech-to-text cohere:transcribe-2-nano is not downloaded.
  3. The Live model claude-code:claude-sonnet-5-6 cannot run.
  4. Check the ping result above for claude-code:claude-sonnet-5-6. Verify the model name and access."
        );
    }

    /// On Windows and Linux.
    #[test]
    fn a_terminal_needs_no_voice_and_has_its_brain() {
        let facts = Facts {
            speech: Access::stopped("x", "is not downloaded."),
            brains: vec![],
            ..facts()
        };
        let report = report(&config(&[]), None, &facts).join("\n");
        assert!(report.contains("\nBrain: part of this program ("), "{report}");
        let end = "

Note: The speech-to-text cohere:transcribe-2-nano is not downloaded. Only a front end of your own has a use for it: \
                   here you write.

All good. Write down what you want done: dardo";
        assert!(report.ends_with(end), "{report}");
    }

    #[test]
    fn the_brain_of_the_app_has_no_address() {
        let lines = |brains| surroundings(Some(&nowhere()), &Facts { brains, ..facts() });
        assert_eq!(
            lines(vec![0, 8767])[0],
            "Brain: running inside the Mac app, on 127.0.0.1:8767"
        );
        assert!(lines(vec![])[0].starts_with("Brain: not running ("));
    }

    #[test]
    fn what_needs_no_fix_is_a_note() {
        let mut config = config(&[]);
        config.notes = vec!["it runs here".into()];
        config.decider = "openai:gpt-6-luna".into();
        let facts = Facts {
            decider: Access::stopped("x", "needs OPENAI_API_KEY, which is not set."),
            ..facts()
        };
        let report = report(&config, Some(&nowhere()), &facts).join("\n");
        let end = "

Note: it runs here
Note: The safety checker openai:gpt-6-luna needs OPENAI_API_KEY, which is not set. Until then Dardo uses the offline \
                   'local' checker or asks you.

All good. The brain is running.";
        assert!(report.ends_with(end), "{report}");
    }

    #[test]
    fn a_screen_that_never_came_is_not_all_good() {
        let app = app(|check| check.no_picture = true);
        let report = report(&config(&[]), Some(&app), &facts()).join("\n");
        let to_fix = "\n\nTo fix (1):\n  1. macOS lets Dardo see the screen, but no picture came ";
        assert!(report.contains(to_fix) && !report.contains("All good"), "{report}");
    }

    #[test]
    fn the_app_comes_first_and_uses_no_keys() {
        for (lacks, end) in [
            (vec![Lack::Screen], "To fix (1):\n  1. Dardo cannot see the screen. "),
            (vec![], "All good. Open Dardo.app and say “open Notes”."),
        ] {
            let app = app(|check| check.lacks = lacks.into_iter().collect());
            let report = report(&config(&[]), Some(&app), &facts()).join("\n");
            let (_, after) = report.split_once(" doctor\n\nDardo.app's own permissions ").unwrap();
            let (_, after) = after
                .split_once("\n\nNote: This is about a brain you start in this terminal. ")
                .unwrap();
            let own = "Dardo.app uses openai:gpt-6-luna, and no keys.\n\n";
            assert!(after.starts_with(&format!("{own}{end}")), "{after}");
        }
    }

    #[test]
    fn a_speech_model_on_its_way_is_nothing_to_fix() {
        for (speech, live) in [(true, false), (false, true)] {
            let access = |is_coming| match is_coming {
                true => Access::coming("on its way"),
                false => Access::ready("downloaded"),
            };
            let facts = Facts {
                speech: access(speech),
                live: access(live),
                ..facts()
            };
            let report = report(&config(&[]), Some(&app(|_| {})), &facts).join("\n");
            assert!(report.contains(", on its way\n"), "{report}");
            let end = "\n\nAll good. The speech model is on its way: once it is here, say “open Notes”.";
            assert!(report.ends_with(end), "{report}");
        }
    }

    /// The whole way, on a computer with a key for voice.
    #[tokio::test]
    async fn a_selected_server_that_cannot_run_a_turn_is_the_one_thing_to_fix() {
        let models = Answer::ok(r#"{"object": "list", "data": [{"id": "m"}]}"#);
        for (answer, end) in [
            (
                None,
                "\n\nTo fix (1):\n  1. The configured model lmstudio:fixture runs on LM Studio, ",
            ),
            (Some(models), "\n\nAll good. The brain is running."),
        ] {
            let server = StubServer::start(answer);
            let mut config = config(&[("OPENAI_API_KEY", "x"), ("DARDO_LMSTUDIO_BASE_URL", &server.url("/v1"))]);
            (config.provider, config.decider) = ("lmstudio:fixture".into(), "local".into());
            config.stt = "openai:whisper-1".into();
            let facts = look(&config, &Http::new(), accounts(false, false), vec![1], false).await;
            let report = report(&config, Some(&nowhere()), &facts).join("\n");
            assert!(report.contains(end), "{report}");
        }
    }

    #[test]
    fn says_how_to_start_a_brain() {
        let facts = Facts {
            brains: vec![],
            ..facts()
        };
        let report = report(&config(&[]), Some(&nowhere()), &facts).join("\n");
        assert!(report.contains("\nBrain: not running ("), "{report}");
        assert!(
            report.ends_with("\nAll good. Start the brain with: dardo serve"),
            "{report}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_ping_needs_a_word_back() {
        let ms = Duration::from_millis;
        let ok = Reply {
            deltas: vec!["o".into(), "k\n".into()],
            before_first: ms(300),
            between: ms(10),
            ..Reply::default()
        };
        let nothing = "no text returned within the 20-token ping limit";
        for (reply, expected) in [
            (ok, Ok("first token 300 ms, total 310 ms, reply \"ok\"")),
            (Reply::from("  "), Err(nothing)),
            (Reply::default(), Err(nothing)),
            (
                Reply::from(ModelError::other("model unavailable")),
                Err("model unavailable"),
            ),
        ] {
            let model = ScriptedModel::new([reply]);
            let answer = ask(&*model).await;
            assert_eq!(answer.as_deref().map_err(String::as_str), expected);
            assert_eq!(model.prompt(0), "Reply with the single word: ok");
        }
    }

    #[tokio::test]
    async fn only_who_asks_for_a_ping_pays_for_one() {
        let word = r#"data: {"choices": [{"delta": {"content": "ok"}}]}"#;
        let server = StubServer::start([Answer::ok(format!("{word}\n\ndata: [DONE]\n\n"))]);
        let mut config = config(&[("DARDO_OPENAI_COMPATIBLE_BASE_URL", &server.url("/v1"))]);
        config.provider = "openai-compatible:m".into();
        let quiet = look(&config, &Http::new(), accounts(false, false), vec![], false).await;
        assert!(quiet.ping.is_none());
        assert!(server.requests().is_empty());
        let facts = look(&config, &Http::new(), accounts(false, false), vec![], true).await;
        assert_eq!(server.requests()[0].json()["model"], "m");
        let line = &ping(&config, &facts)[1];
        assert!(line.starts_with("  openai-compatible:m: ok, first token "), "{line}");
    }
}
