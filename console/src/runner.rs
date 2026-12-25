//! The program: from what the user typed to the end of what they asked for.

use std::env;
use std::mem;
use std::time::Duration;

use dardo_kernel::config::Env;
use dardo_kernel::recipient::recipients;
use dardo_protocol::brain::Platform;
use dardo_protocol::{BrainEvent, ErrorEvent, Mode, Origin};

use crate::args::{Args, HELP};
use crate::backend::Backends;
use crate::consent::Sharing;
use crate::fakes;
use crate::link::Link;
use crate::privacy::{CaptureScope, TargetBinding, private_display};
use crate::session::{Client, Terms, UserMonitor};
use crate::terminal::{Console, Terminal};

/// How long it can take until Esc is noticed.
const LOOK_EVERY: Duration = Duration::from_millis(20);

/// Every system gives the main display this number.
const MAIN_DISPLAY: u32 = 1;

/// What people type into a terminal to leave a program.
const LEAVES: [&str; 3] = ["exit", "quit", "salir"];

/// What the program of one system adds.
pub struct System {
    /// As the brain is told of it, with its version.
    pub name: &'static str,
    pub platform: Platform,
    /// What is so on the desktop that it runs on.
    pub words: fn(&Env) -> Words,
    /// Its screen, elements and hands, for the app the user picked.
    pub open: fn(&Args) -> Result<Opened, String>,
}

/// For the user to read before their yes.
pub struct Words {
    /// The one of several screens that it sees.
    pub which_screen: &'static str,
    /// With one app: that they pick its window themselves.
    pub which_window: Option<&'static str>,
    /// What else they have to allow, or it cannot use their mouse and keyboard.
    pub to_allow: Option<&'static str>,
    pub how_to_stop: &'static str,
}

impl Words {
    /// Where it sees the main screen, and their keys.
    pub const USUAL: Words = Words {
        which_screen: "Of several screens it only sees the main one.",
        which_window: None,
        to_allow: None,
        how_to_stop: "Esc twice stops it.",
    };
}

pub struct Opened {
    pub backends: Backends,
    /// The app instance `--private` names.
    pub target: Option<TargetBinding>,
    pub user: UserMonitor,
}

pub fn main(system: &System) -> ! {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            Console::default().tell(HELP.trim_end());
            dardo::leave(0)
        }
        // What the brain can do besides, such as `dardo doctor`.
        Some(command) if command == "--version" || !command.starts_with('-') => dardo::main(),
        _ => {}
    }
    let args = match Args::read(&args) {
        Ok(args) => args,
        Err(why) => {
            eprintln!("error: {why}");
            dardo::leave(2)
        }
    };
    let stays = args.text.is_none();
    let mut terminal = Console::default();
    let Err(why) = run(system, args, &Env::from_process(), &mut terminal) else {
        dardo::leave(0)
    };
    eprintln!("error: {why}");
    if stays {
        // Its window closes with it, and nobody could read this.
        terminal.ask("Press Enter to close.");
    }
    dardo::leave(1)
}

/// An error is a sentence for the user.
pub fn run(system: &System, args: Args, env: &Env, terminal: &mut dyn Terminal) -> Result<(), String> {
    terminal.begin();
    let done = work(system, args, env, terminal);
    terminal.leave();
    done
}

fn work(system: &System, mut args: Args, env: &Env, terminal: &mut dyn Terminal) -> Result<(), String> {
    if let Some(why) = terminal.unheard() {
        // Without a task it could only ask them for one.
        if args.text.is_none() {
            return Err(why.into());
        }
        terminal.tell(why);
    }
    // Nobody listens or talks here.
    let settings = mem::take(&mut args.settings)
        .with("stt", "off")
        .with("live_provider", "off");
    let config = settings
        .settle_on_what_works(env.clone())
        .map_err(|why| why.to_string())?;
    for note in &config.notes {
        terminal.tell(&format!("note: {note}"));
    }
    if args.fake {
        terminal.tell("This is a screen that is none: nothing here is seen or touched.");
    } else {
        let sharing = Sharing {
            what: shared(&args),
            whom: recipients([config.provider.as_str(), &config.decider], &config),
            hands: args.mode == Mode::Drive,
        };
        let words = (system.words)(env);
        let which = match args.private {
            None => Some(words.which_screen),
            Some(_) => words.which_window,
        };
        let (sees, uses) = (sharing.sees(), sharing.uses());
        let all = [
            Some(sees.as_str()),
            which,
            uses.as_deref(),
            words.to_allow.filter(|_| sharing.hands),
            Some(words.how_to_stop),
        ];
        all.into_iter().flatten().for_each(|words| terminal.tell(words));
        sharing.settle(env, args.yes, terminal)?;
    }
    let opened = match args.fake {
        true => fake(&args),
        false => (system.open)(&args)?,
    };
    let terms = Terms {
        client: system.name.into(),
        platform: system.platform,
        mode: args.mode,
        scope: scope(&args, &opened)?,
        max_width: args.max_width,
        answers: terminal.is_there(),
        // The default is for programs that announce nothing.
        asks_first: config.confirmations && config.named.contains("confirmations"),
        tongue: *config.tongue.lock(),
    };
    if args.mode == Mode::DryRun {
        terminal.tell("This is a dry run: it tells what it would do, and does not click or type.");
    }
    let link = Link::start(config).map_err(|why| format!("the brain did not start: {why}"))?;
    let mut client = Client::new(terms, link, opened.backends, opened.user);
    match args.text {
        Some(text) => finish(&mut client, &text, terminal)?,
        None => converse(&mut client, terminal),
    }
}

fn converse(client: &mut Client, terminal: &mut dyn Terminal) -> Result<(), String> {
    let mut is_there = false;
    while let Some(text) = terminal.ask("\nWhat should Dardo do?") {
        is_there = true;
        let text = without_keys(&text);
        if text.is_empty() {
            continue;
        }
        if LEAVES.contains(&text.to_lowercase().as_str()) {
            break;
        }
        if let Err(why) = finish(client, &text, terminal)? {
            terminal.tell(&why);
        }
    }
    match is_there {
        true => Ok(()),
        false => Err("nobody is here to ask: say what to do with --text \"...\"".into()),
    }
}

/// One task, to its end. What went wrong with it is the inner error; the
/// outer one ends the session.
fn finish(client: &mut Client, text: &str, terminal: &mut dyn Terminal) -> Result<Result<(), String>, String> {
    client.ask(text)?;
    // It takes a while until something happens. Whoever sees nothing clicks, and
    // that stops it.
    terminal.tell("Thinking…");
    let mut began = false;
    let mut trouble = None;
    let mut question = Question::default();
    loop {
        let event = client.pump(LOOK_EVERY);
        let words = client.words();
        words.iter().for_each(|words| terminal.tell(words));
        let event = event?;
        question.heed(client, terminal, !words.is_empty())?;
        match event {
            // Refused before it was a task.
            Some(BrainEvent::Error(error)) if !began => return Ok(Err(error.message)),
            Some(BrainEvent::Error(error)) => trouble = Some(error),
            Some(BrainEvent::TaskUpdated(task)) if task.origin == Some(Origin::User) => match task.state.as_str() {
                "done" => {
                    // Of what needed no model it is the line again, which they have read.
                    let note = last_note(task.notes).filter(|note| !note.starts_with("instant: "));
                    terminal.tell(&note.unwrap_or("Done".into()));
                    return Ok(Ok(()));
                }
                "stopped" => {
                    let why = trouble.map(|error| what_went_wrong(error, last_note(task.notes)));
                    return Ok(Err(why.unwrap_or("Stopped".into())));
                }
                _ => began = true,
            },
            _ => {}
        }
    }
}

/// The line that waits for the user, as it stands in the terminal.
#[derive(Default)]
struct Question {
    name: String,
    line: String,
}

impl Question {
    /// Shows what waits for them, and passes on what they type. `told`: other
    /// words stand below it by now.
    fn heed(&mut self, client: &mut Client, terminal: &mut dyn Terminal, told: bool) -> Result<(), String> {
        let Some(stands) = client.standing() else {
            *self = Question::default();
            return Ok(());
        };
        if self.name != stands.name {
            // They have not read it yet, and it can be of the agent.
            terminal.forget();
        }
        if told || self.line != stands.line {
            terminal.show(&stands.line);
        }
        (self.name, self.line) = (stands.name, stands.line);
        if let Some(words) = terminal.typed() {
            self.line.clear();
            client.answer(&without_keys(&words))?;
        }
        Ok(())
    }
}

/// The first Esc may have stopped it, and the second is in what they type next.
fn without_keys(typed: &str) -> String {
    let words: String = typed.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    words.trim().into()
}

fn last_note(notes: Option<Vec<String>>) -> Option<String> {
    notes?.pop()
}

/// With all that was tried, each on a line. `note`: tells also what the agent
/// claimed.
fn what_went_wrong(error: ErrorEvent, note: Option<String>) -> String {
    let tried = error.tried.unwrap_or_default();
    let tried = tried.iter().map(|tried| format!("\n  x {tried}"));
    let what = note.unwrap_or(error.message);
    [what].into_iter().chain(tried).collect()
}

/// The part of the screen others see.
fn shared(args: &Args) -> String {
    match &args.private {
        Some(app) => format!("the windows of {app} and nothing else of your screen"),
        None => "your whole screen".into(),
    }
}

fn scope(args: &Args, opened: &Opened) -> Result<CaptureScope, String> {
    let (Some(binding), Some(name)) = (opened.target, args.private.clone()) else {
        return Ok(CaptureScope::FullScreen { display: MAIN_DISPLAY });
    };
    let capture = &opened.backends.capture;
    let display = match &capture.displays()[..] {
        // It may come to have a window.
        [_] => Some(MAIN_DISPLAY),
        displays => private_display(binding, displays, &capture.windows()),
    };
    let display = display.ok_or_else(|| format!("no display shows a window of {name}"))?;
    Ok(CaptureScope::Private { display, binding, name })
}

fn fake(args: &Args) -> Opened {
    let app = TargetBinding {
        pid: 4242,
        start_time: 1,
    };
    let target = args.private.as_ref().map(|_| app);
    let (backends, _) = fakes::backends(target);
    Opened {
        backends,
        target,
        user: Box::new(|| Ok(vec![])),
    }
}

#[cfg(test)]
mod tests;
