//! What went wrong, for who makes the app: an issue on GitHub that is written
//! already. They read it there, and send it themselves or not. Everybody can see
//! it, so what they asked for is not in it, nor what was written into an app, nor
//! an address, nor a name in quotes, as of what was clicked. Dardo says in its own
//! words what went wrong, and a name can stand there without quotes.

use std::collections::VecDeque;
use std::env::consts::ARCH;
use std::sync::LazyLock;

use dardo_data::without;
use dardo_kernel::redact::redact;
use dardo_language::Written;
use dardo_lines::verb_of;
use dardo_protocol::brain::{End, Order, OrderLine};
use dardo_stage::brand::NAME;
use dardo_system::{Display, Mapping};
use dardo_text::pattern::{Pattern, group};
use dardo_text::text::{len, prefix, squash};
use dardo_update::REPOSITORY;
use url::Url;

use crate::words::{Came, came, did};

/// Who makes the app reads it.
const ENGLISH: Option<Written> = Some(Written::ENGLISH);

/// In characters. It stands in a list with many others.
const TITLE: usize = 90;
/// Of all that they were told, which stands below a shorter title. Only the count
/// of a long list makes it longer, and the address has to stay short.
const WHOLE: usize = 400;
/// What was done last says the most, and the address has to stay short.
const MOST: usize = 20;
/// Of the texts that were written into apps.
const LAST: usize = 10;
/// In the place of a name, and of a text that was written.
const HIDDEN: &str = "\"…\"";

static QUOTED: LazyLock<Pattern> =
    LazyLock::new(|| Pattern::plain(r#""(?:[^"\\]|\\.)*(?:"|$)|“[^”]*(?:”|$)|«[^»]*(?:»|$)|`[^`]*(?:`|$)"#));
/// What [`without`] puts in the place of a text that was written.
static COUNT: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r"\(\d+ letters?\)"));
/// Of a page, of somebody's mail, or of a file.
static ADDRESS: LazyLock<Pattern> =
    LazyLock::new(|| Pattern::plain(r"[^\s]+(?:://|@)[^\s]+|(?<!\w)~?/[^\s:]+|(?:[\w-]+\.)+[A-Za-z]\w+(?:/[^\s]*)?"));
/// Up to its sign. A dot within a number ends none, and in Chinese and Japanese
/// there is no space behind it.
static SENTENCE: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r".*?(?:[.!?؟।۔](?= )|[。！？])"));
/// French has a space before it, too.
static COLON: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(" ?[:;] "));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// In the words that they were told.
    what: String,
    heading: &'static str,
    /// Each thing that was done, with what came of it.
    steps: Vec<String>,
    /// The one that had the keys.
    app: Option<String>,
}

/// In the words that they were told, and what was tried.
type Failure = (String, Vec<String>);

/// What is known of what went wrong last.
#[derive(Default)]
pub struct Evidence {
    failure: Option<Failure>,
    /// The last one with a card, whose button is about that one alone.
    on_a_card: Option<Failure>,
    written: VecDeque<String>,
}

impl Evidence {
    /// The agent has written this into an app. Who says why something failed may
    /// repeat it.
    pub fn writes(&mut self, text: &str) {
        self.written.truncate(LAST - 1);
        self.written.push_front(text.to_owned());
    }

    /// They were told on a card that this did not work, and what was tried.
    pub fn fails(&mut self, what: &str, tried: &[String]) {
        let failure: Failure = (self.hide(what), tried.iter().map(|step| self.hide(step)).collect());
        self.on_a_card = Some(failure.clone());
        self.failure = Some(failure);
    }

    /// They were told in a line that passes, which has no button.
    pub fn fails_in_passing(&mut self, what: &str) {
        self.failure = Some((self.hide(what), vec![]));
    }

    /// They pressed the button of the card: "this" is what stands on it, whatever
    /// they were told since.
    pub fn is_on_the_card(&mut self) {
        if let Some(card) = &self.on_a_card {
            self.failure = Some(card.clone());
        }
    }

    /// They have deleted it. What was written until then is still hidden, should
    /// the next failure repeat it.
    pub fn forget(&mut self) {
        (self.failure, self.on_a_card) = (None, None);
    }

    /// Something they asked for is over. What failed before that is not what they
    /// mean by "this" any more.
    pub fn ends(&mut self, order: &Order) {
        if acts(order) && order.ended != End::Failed {
            self.failure = None;
        }
    }

    /// `orders`: from the last one. `None`: nothing was done yet.
    pub fn report<'a>(&self, mut orders: impl Iterator<Item = &'a Order>) -> Option<Report> {
        let order = orders.find(|order| acts(order) || order.ended == End::Failed);
        let app = order.and_then(|order| order.app.clone());
        let done = |order: &Order| order.did.iter().filter_map(step).collect();
        let (what, heading, steps) = match &self.failure {
            Some((what, tried)) if !tried.is_empty() => (what.clone(), "What I tried", tried.clone()),
            Some((what, _)) => (what.clone(), "What I did", order.map(done).unwrap_or_default()),
            // The words of the user, who saw it.
            None => {
                let order = order?;
                // What it asked them is about their things.
                let why = order.why.as_ref().filter(|_| order.ended == End::Failed);
                let why = why.map(|why| self.hide(why));
                let what = why.unwrap_or_else(|| "It did not do what I asked".into());
                (what, "What it did", done(order))
            }
        };
        Some(Report {
            what,
            heading,
            steps,
            app,
        })
    }

    fn hide(&self, words: &str) -> String {
        hide(&without(words, self.written.iter().cloned().collect()))
    }
}

impl Report {
    /// The page where it is written, to be read and sent. `version`: of the app.
    /// `seen`: see [`sizes`].
    pub fn page(&self, version: &str, macos: &str, seen: &str) -> String {
        let chip = if ARCH == "aarch64" { "Apple silicon" } else { "Intel" };
        let title = title(&self.what);
        let mut lines = match title == self.what {
            true => vec![],
            false => vec![prefix(&self.what, WHOLE).to_owned(), String::new()],
        };
        let first = self.steps.len().saturating_sub(MOST);
        let steps = self.steps[first..].iter().enumerate();
        let steps = steps.map(|(n, step)| format!("{}. {step}", n + 1));
        if !self.steps.is_empty() {
            lines.push(self.heading.to_owned());
            lines.extend(steps);
            lines.push(String::new());
        }
        lines.extend(self.app.as_ref().map(|app| format!("In {app}")));
        let on = format!("macOS {macos}, {chip}");
        lines.extend([format!("{NAME} {version}"), on, seen.to_owned()]);
        let new = [("title", &*title), ("body", &lines.join("\n"))];
        let page = Url::parse_with_params(&format!("{REPOSITORY}/issues/new"), new);
        page.expect("the address of the repository is one").into()
    }
}

/// Of their screen, in points, and of the last picture that came of it, in
/// pixels: what goes wrong with a picture does so at some sizes only. `picture`:
/// none has ever come without it.
pub fn sizes(screen: Option<Display>, picture: Option<Mapping>) -> String {
    let screen = match screen {
        Some(Display { area, scale, .. }) => format!("Screen {} x {} at {scale}x", area.w, area.h),
        None => "No screen".into(),
    };
    let picture = match picture {
        Some(Mapping { width, height, .. }) => format!("picture {width} x {height}"),
        None => "no picture yet".into(),
    };
    format!("{screen}, {picture}")
}

/// Whether anything was done besides talking.
fn acts(order: &Order) -> bool {
    let talks = |line: &OrderLine| {
        matches!(
            verb_of(&line.line).as_deref(),
            Some("say" | "answer" | "done" | "failed" | "messages" | "plan" | "report" | "skip" | "tick")
        )
    };
    !order.did.iter().all(talks)
}

/// `None`: it was to say what went wrong.
fn step(line: &OrderLine) -> Option<String> {
    let verb = verb_of(&line.line)?;
    let without_names = OrderLine {
        // What it opened can be a folder or a page of theirs.
        line: match &*verb {
            "report" => return None,
            "open" => format!("open {HIDDEN}"),
            _ => QUOTED.replace(&line.line, |_| HIDDEN.into()),
        },
        wrote: None,
        on: line.on.as_ref().map(|_| HIDDEN.into()),
        ..line.clone()
    };
    let did = did(&without_names, ENGLISH);
    Some(match came(line, ENGLISH) {
        Came::Done => did,
        Came::NothingChanged => format!("{did}: nothing changed"),
        Came::NotDone(why) => format!("{did}: {}", hide(&why)),
    })
}

/// Without the names in quotes, the texts that were written and the addresses in
/// it.
fn hide(words: &str) -> String {
    let words = QUOTED.replace(&squash(&redact(words)), |_| HIDDEN.into());
    // In between: quotes can be around one, and an address can have one in it.
    let words = COUNT.replace(&words, |_| HIDDEN.into());
    ADDRESS.replace(&words, |_| HIDDEN.into())
}

/// All of it where that is short, or else its first sentence, or what that says
/// before a ":".
fn title(what: &str) -> String {
    /// In characters. "Not verified" and "Lo siento." say nothing alone.
    const SAYS_ENOUGH: usize = 13;
    if len(what) <= TITLE {
        return what.into();
    }
    let sentence = SENTENCE.at_start(what).map_or(what, |found| group(&found, 0));
    let can_be_one = |words: &&str| (SAYS_ENOUGH..=TITLE).contains(&len(words));
    let short = [sentence, COLON.split(sentence)[0]].into_iter().find(can_be_one);
    short.map_or_else(|| cut(what), str::to_owned)
}

/// After the last word that leaves room for the "…".
fn cut(what: &str) -> String {
    let words = what.match_indices(' ').map(|(end, _)| &what[..end]);
    let words = words.map(|words| words.trim_end_matches([',', ';', ':', '-', '.']));
    let last = words.take_while(|words| len(words) < TITLE).last();
    format!("{}…", last.unwrap_or(prefix(what, TITLE - 1)))
}

#[cfg(test)]
mod tests {
    use dardo_protocol::brain::By;
    use dardo_system::Rect;

    use super::*;

    const SEEN: &str = "Screen 1512 x 982 at 2x, picture 1280 x 831";

    fn order(ended: End, did: &[(&str, &str)]) -> Order {
        let line = |(line, how): &(&str, &str)| OrderLine {
            line: (*line).into(),
            wrote: None,
            on: None,
            how: (*how).into(),
            after_ms: 400,
            seen: Some("/home/ana/.dardo/pictures/2026-12-23 00.41.07.123.jpg".into()),
        };
        Order {
            at: 0.0,
            said: "send the invoice to Ana".into(),
            by: By::Voice,
            who: None,
            app: Some("Mail".into()),
            did: did.iter().map(line).collect(),
            ended,
            why: None,
            took_ms: 900,
        }
    }

    /// The title and the lines of what is written there.
    fn written(report: &Report) -> (String, Vec<String>) {
        let page = Url::parse(&report.page("0.4.59", "27.0", SEEN)).unwrap();
        assert!(
            page.as_str().starts_with(&format!("{REPOSITORY}/issues/new?")),
            "{page}"
        );
        let mut parts = page.query_pairs().map(|(_, part)| part.into_owned());
        let title = parts.next().unwrap();
        (title, parts.next().unwrap().lines().map(String::from).collect())
    }

    fn fails(what: &str, tried: &[&str]) -> Evidence {
        let mut evidence = Evidence::default();
        evidence.fails(what, &tried.iter().map(|&tried| tried.into()).collect::<Vec<_>>());
        evidence
    }

    #[test]
    fn it_says_what_was_tried_and_where() {
        let evidence = fails(
            "I could not copy the links.",
            &["Open it: it is gone", "Load it again: the same"],
        );
        let last = order(End::Failed, &[("press cmd+r", "ok")]);
        let report = evidence.report([&last].into_iter()).unwrap();
        let (title, lines) = written(&report);
        assert_eq!(title, "I could not copy the links.");
        let is_apple = cfg!(target_arch = "aarch64");
        let chip = if is_apple {
            "macOS 27.0, Apple silicon"
        } else {
            "macOS 27.0, Intel"
        };
        let app = format!("{NAME} 0.4.59");
        let [opened, loaded] = ["1. Open it: it is gone", "2. Load it again: the same"];
        assert_eq!(
            lines,
            ["What I tried", opened, loaded, "", "In Mail", &*app, chip, SEEN]
        );
        // Nobody knows more.
        let (title, lines) = written(&fails("No network.", &[]).report([].into_iter()).unwrap());
        assert_eq!((&*title, lines), ("No network.", vec![app, chip.into(), SEEN.into()]));
    }

    #[test]
    fn it_says_how_large_the_screen_and_its_picture_are() {
        let area = Rect::new(0.0, 0.0, 1512.0, 982.0);
        let (id, scale) = (1, 2.0);
        let screen = Some(Display { id, area, scale });
        let picture = Mapping {
            width: 1280,
            height: 831,
            display: id,
            area,
        };
        assert_eq!(sizes(screen, Some(picture)), SEEN);
        assert_eq!(sizes(screen, None), "Screen 1512 x 982 at 2x, no picture yet");
        assert_eq!(sizes(None, None), "No screen, no picture yet");
    }

    #[test]
    fn without_a_reason_it_says_what_was_done() {
        let did = [
            ("open \"Budget of Ana\"", "ok"),
            ("click @\"Ana\"", "could not find \"Ana\" on screen"),
            ("type (9 letters)", "error: no_echo"),
            ("press cmd+w", "nothing changed"),
            ("report", "ok"),
        ];
        let done = order(End::Done, &did);
        let (title, lines) = written(&Evidence::default().report([&done].into_iter()).unwrap());
        assert_eq!(title, "It did not do what I asked");
        assert_eq!(
            lines[..5],
            [
                "What it did",
                "1. Opened …",
                "2. Clicked \"…\": could not find \"…\" on screen",
                "3. Typed 9 hidden letters: the terminal does not show the text",
                "4. Pressed cmd+w: nothing changed",
            ]
        );
        let evidence = fails("It took too long.", &[]);
        let (title, lines) = written(&evidence.report([&done].into_iter()).unwrap());
        assert_eq!(
            (&*title, &*lines[0], &*lines[1]),
            ("It took too long.", "What I did", "1. Opened …")
        );
    }

    #[test]
    fn nothing_of_the_user_is_in_it() {
        let mut evidence = Evidence::default();
        evidence.writes("see you at eight");
        // It stands in an address, too.
        evidence.writes("ana");
        let what = "I wrote see you at eight to \"Ana\" and «Luis», and ana@example.com did not get it.";
        let tried = "Open https://example.com/a?b=1, notes.example.com/x and /Users/ana/Budget.xlsx: gone";
        evidence.fails(what, &[tried.into(), "Write see you at eight: nothing".into()]);
        let (title, lines) = written(&evidence.report([].into_iter()).unwrap());
        assert_eq!(title, "I wrote \"…\" to \"…\" and \"…\", and \"…\" did not get it.");
        assert_eq!(
            lines[1..3],
            ["1. Open \"…\" \"…\" and \"…\": gone", "2. Write \"…\": nothing"]
        );
        // Also of one that failed before the app started.
        let failed = Order {
            why: Some("It is not in \"Budget\"".into()),
            ..order(End::Failed, &[])
        };
        let (title, lines) = written(&Evidence::default().report([&failed].into_iter()).unwrap());
        assert_eq!((&*title, &*lines[0]), ("It is not in \"…\"", "In Mail"));
        let asked = Order {
            why: Some("Shall I tell Ana that Luis is late?".into()),
            ..order(End::Asked, &[("click 1 2", "ok")])
        };
        let (title, lines) = written(&Evidence::default().report([&asked].into_iter()).unwrap());
        assert_eq!(title, "It did not do what I asked");
        // Nor where a picture is of what was opened.
        let says = |what: &str| lines.iter().any(|line| line.contains(what));
        assert!(!says("Ana") && !says("pictures"), "{lines:?}");
    }

    #[test]
    fn it_is_about_the_last_thing_that_was_done() {
        let talked = order(End::Done, &[("say (12 letters)", "ok"), ("done", "ok")]);
        let (pressed, typed) = (
            order(End::Done, &[("press cmd+w", "ok")]),
            order(End::Done, &[("type (3 letters)", "ok")]),
        );
        let step = |evidence: &Evidence, orders: &[&Order]| {
            let report = evidence.report(orders.iter().copied())?;
            Some(written(&report).1[1].clone())
        };
        let nobody = Evidence::default();
        assert_eq!(
            step(&nobody, &[&talked, &pressed, &typed]).as_deref(),
            Some("1. Pressed cmd+w")
        );
        assert_eq!(nobody.report([&talked].into_iter()), None, "nothing was done");
        // What failed is it until something else goes well.
        let mut evidence = fails("It is gone.", &["Look: no"]);
        evidence.ends(&order(End::Failed, &[("press cmd+f", "ok")]));
        evidence.ends(&talked);
        assert_eq!(step(&evidence, &[&typed]).as_deref(), Some("1. Look: no"));
        evidence.ends(&pressed);
        assert_eq!(step(&evidence, &[&pressed]).as_deref(), Some("1. Pressed cmd+w"));
    }

    /// A line passes while they read the card.
    #[test]
    fn the_button_of_a_card_is_about_what_stands_on_it() {
        let title = |evidence: &Evidence| evidence.report([].into_iter()).map(|report| written(&report).0);
        let mut evidence = fails("It is gone.", &["Look: no"]);
        evidence.fails_in_passing("The microphone stopped.");
        assert_eq!(title(&evidence).as_deref(), Some("The microphone stopped."));
        evidence.is_on_the_card();
        assert_eq!(title(&evidence).as_deref(), Some("It is gone."));
        evidence.forget();
        evidence.is_on_the_card();
        assert_eq!(title(&evidence), None, "they have deleted it");
    }

    /// Everybody reads it in a list, and has to see there what is wrong.
    #[test]
    fn its_title_is_one_short_sentence_and_all_of_it_stands_below() {
        let mut evidence = Evidence::default();
        evidence.writes("weather");
        evidence.writes("calendar");
        let what = "I couldn't add any plugin: the weather and calendar extensions failed to install, so both \
                    services still need your sign-in.";
        evidence.fails(what, &["Open the list: it is empty".into()]);
        let (title, lines) = written(&evidence.report([].into_iter()).unwrap());
        assert_eq!(title, "I couldn't add any plugin");
        let all = "I couldn't add any plugin: the \"…\" and \"…\" extensions failed to install, so both services \
                   still need your sign-in.";
        assert_eq!(lines[..4], [all, "", "What I tried", "1. Open the list: it is empty"]);
    }

    #[test]
    fn only_a_sentence_that_is_too_long_for_a_title_is_made_shorter() {
        // Each has five letters, and a space before the next.
        let trains = |n: usize| vec!["train"; n].join(" ");
        let japanese = format!("カレンダーを開けませんでした。{}", "もう一度試しました。".repeat(9));
        for (what, short) in [
            (
                "I could not open the note. It was moved to another folder while I was reading it, and nobody knows \
                 to which one.",
                "I could not open the note.",
            ),
            (&*japanese, "カレンダーを開けませんでした。"),
            (
                "I found no train at 17.30 to Vienna; all that the page shows for that day are those of the morning, \
                 and two at night.",
                "I found no train at 17.30 to Vienna",
            ),
            (
                "Je n’ai pas trouvé le train : la page des départs ne montre que ceux du matin, et rien pour le soir \
                 ni pour la nuit.",
                "Je n’ai pas trouvé le train",
            ),
            // Two words before the ":" say nothing.
            (
                "Not verified: the note for Nora says that the train leaves at nine in the evening, although her mail \
                 says at eight.",
                "Not verified: the note for Nora says that the train leaves at nine in the evening…",
            ),
            // Nor does this.
            (
                "Lo siento. La página de los trenes no se abre, y en lo que ya había leído de ella no hay ninguno para \
                 esta tarde.",
                "Lo siento. La página de los trenes no se abre, y en lo que ya había leído de ella no hay…",
            ),
            (&trains(16), &format!("{}…", trains(15))),
        ] {
            let (title, lines) = written(&fails(what, &["Look: no"]).report([].into_iter()).unwrap());
            assert_eq!(title, short);
            assert_eq!(lines[..3], [what, "", "What I tried"]);
        }
        let just_fits = format!("{}.", trains(15));
        let (title, lines) = written(&fails(&just_fits, &["Look: no"]).report([].into_iter()).unwrap());
        assert_eq!((title.chars().count(), title), (TITLE, just_fits));
        assert_eq!(lines[0], "What I tried", "it stands there once");
    }

    #[test]
    fn it_never_gets_too_long_for_an_address() {
        let long = "é".repeat(500);
        let evidence = fails(&long, &[&*long; 5]);
        let (title, lines) = written(&evidence.report([].into_iter()).unwrap());
        assert_eq!(title, format!("{}…", "é".repeat(TITLE - 1)));
        assert_eq!(lines[0].chars().count(), WHOLE);
        let lines: Vec<String> = (0..90).map(|n| format!("press f{n}")).collect();
        let did: Vec<(&str, &str)> = lines.iter().map(|line| (&**line, "ok")).collect();
        let lines = written(
            &Evidence::default()
                .report([&order(End::Done, &did)].into_iter())
                .unwrap(),
        )
        .1;
        assert_eq!((&*lines[1], &*lines[MOST]), ("1. Pressed f70", "20. Pressed f89"));
    }
}
