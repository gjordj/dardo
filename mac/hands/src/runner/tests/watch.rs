//! Taking hold of a tab of a terminal, and reading it while another one is on.

use dardo_lines::{Nth, Tab as Wanted};
use dardo_protocol::brain::Stands;
use dardo_system::Unanswered;

use super::tab::{bar, has, window};
use super::*;
use crate::watched::Watched;

const TERMINAL: i32 = 701;
const RULE: &str = "────────────────────";

fn claude(above: &str, written: &str, under: &str) -> String {
    format!("{above}\n{RULE}\n❯ {written}\n{RULE}\n  ⏸ manual mode on{under}")
}

/// Notes is in front, and a terminal behind it with two tabs, of which the first is on. Its text is beside the bar, and
/// is that of the second tab once that was pressed.
struct Terminal {
    world: World,
    tabs: Vec<Arc<FakeElement>>,
    texts: [Arc<FakeElement>; 2],
}

fn terminal() -> Terminal {
    let world = world();
    world.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
    world.desk.bring_forward(NOTES);
    let (bar, tabs) = bar(&["web", "✳ api"], 0);
    let texts = ["me@mac ~ %", "Compiling"].map(|text| FakeElement::new("AXTextArea").of(TERMINAL).holding(text));
    let area = FakeElement::new("AXScrollArea").around(&texts[..1]);
    let shows = window("web — 120×40", &[area.clone(), bar]);
    let (first, second, there) = (tabs[0].clone(), tabs[1].clone(), texts.clone());
    let me = Arc::downgrade(&area);
    let _ = area.meanwhile(move || {
        let is_on = usize::from(first.done().is_empty() && !second.done().is_empty());
        let shown = there[is_on].clone() as Handle;
        let _ = me
            .upgrade()
            .unwrap()
            .with("AXChildren", Attribute::Elements(vec![shown]));
    });
    let app = has(&world, TERMINAL, std::slice::from_ref(&shows));
    let _ = app.with("AXFocusedUIElement", Attribute::Element(texts[0].clone()));
    Terminal { world, tabs, texts }
}

impl Terminal {
    fn watch(&mut self, wanted: Option<Wanted>) -> Result<Watched, Refusal> {
        let ticket = self.world.brake.ticket();
        self.world
            .runner
            .watch(wanted.as_ref(), &everywhere(Mode::Drive), &ticket)
    }

    fn shows(&self, text: &str) {
        self.texts[1].set_text(text);
    }
}

trait Shows {
    fn set_text(&self, text: &str);
}

impl Shows for Arc<FakeElement> {
    fn set_text(&self, text: &str) {
        let _ = self.clone().holding(text);
    }
}

fn second() -> Option<Wanted> {
    Some(Wanted::OfTheTerminal(Nth::At(2)))
}

#[test]
fn a_tab_behind_another_shows_for_a_moment_and_is_read_from_then_on() {
    for wanted in [second(), Some(Wanted::Named("api".into()))] {
        let mut terminal = terminal();
        let mut watched = terminal.watch(wanted).unwrap();
        let desk = terminal.world.desk.clone();
        assert_eq!(terminal.tabs[1].done(), ["AXPress"]);
        assert_eq!(terminal.tabs[0].done(), ["AXPress"], "theirs is on again");
        assert_eq!(terminal.world.front(), Some(NOTES));
        assert!(terminal.world.sent.sent().is_empty(), "no mouse and no keys");
        let mut looks = |text: &str| {
            terminal.shows(text);
            let look = watched.look(&*desk, None).unwrap();
            (look.name, look.stands, look.changed)
        };
        let api = |stands, changed| ("✳ api".to_owned(), stands, changed);
        let busy = claude("✻ Moonwalking…", "", " · esc to interrupt");
        let done = claude("⏺ Done.", "", "");
        assert_eq!(looks(&busy), api(Stands::Working, true));
        assert_eq!(looks(&done), api(Stands::Done, true));
        assert_eq!(looks(&done), api(Stands::Done, false));
        assert_eq!(looks("me@mac ~ %"), api(Stands::Done, true));
    }
}

#[test]
fn the_tab_that_is_on_is_taken_without_a_touch() {
    let mut terminal = terminal();
    let mut watched = terminal.watch(None).unwrap();
    let look = watched.look(&*terminal.world.desk, Some("ls")).unwrap();
    assert_eq!((&*look.name, look.stands, look.has_keys), ("web", Stands::Done, true));
    assert_eq!(look.holds, Some(false));
    assert!(terminal.tabs.iter().all(|tab| tab.done().is_empty()));
    let again = terminal.watch(Some(Wanted::Named("web".into()))).unwrap();
    assert!(watched.is(&again));
    let other = terminal.watch(second()).unwrap();
    assert!(!watched.is(&other));
}

#[test]
fn it_is_gone_with_its_tab_and_with_its_app_and_not_when_that_is_busy() {
    let mut terminal = terminal();
    let mut watched = terminal.watch(second()).unwrap();
    let desk = terminal.world.desk.clone();
    let text = terminal.texts[1].clone();
    let _ = text.clone().silent_on("AXValue", Unanswered::NoReply);
    assert_eq!(watched.look(&*desk, None), None);
    let _ = text.clone().silent_on("AXRole", Unanswered::Failed);
    let _ = text.silent_on("AXValue", Unanswered::Failed);
    let look = watched.look(&*desk, None).unwrap();
    assert_eq!((&*look.name, look.stands), ("✳ api", Stands::Gone));
    let mut watched = terminal.watch(None).unwrap();
    desk.quit(TERMINAL);
    assert_eq!(watched.look(&*desk, None).unwrap().stands, Stands::Gone);
}

#[test]
fn a_terminal_that_hides_a_tab_behind_another_is_not_watched_in_vain() {
    let mut terminal = terminal();
    let (first, text) = (terminal.tabs[0].clone(), terminal.texts[1].clone());
    let me = Arc::downgrade(&text);
    let _ = text.meanwhile(move || {
        if !first.done().is_empty() {
            me.upgrade().unwrap().forget();
        }
    });
    let why = terminal.watch(second()).map(drop).unwrap_err().error;
    assert!(why.starts_with(NotDone::NotInBackground.as_str()), "{why}");
}

#[test]
fn only_a_terminal_is_watched() {
    let mut world = world();
    has(&world, NOTES, &[window("Groceries", &[])]);
    let ticket = world.brake.ticket();
    for wanted in [None, second(), Some(Wanted::Named("Groceries".into()))] {
        let came = world.runner.watch(wanted.as_ref(), &everywhere(Mode::Drive), &ticket);
        let why = came.map(drop).unwrap_err().error;
        assert!(why.starts_with(NotDone::NoTab.as_str()), "{why}");
    }
}
