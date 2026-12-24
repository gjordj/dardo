//! What they asked for lately, for whoever looks at it.

use std::path::Path;
use std::slice;

use dardo_data::{By, Did, End, Entry, Moment, Record, Times};
use dardo_system::Handle;

use super::*;
use crate::ports::Mac;

const BROWSER: i32 = 40;

/// As the brain tells it.
pub(super) fn over(at: f64, said: &str, ended: &str) -> Value {
    json!({"at": at, "said": said, "by": "voice", "did": [], "ended": ended, "took_ms": 900})
}

fn said(world: &World) -> Vec<String> {
    let orders = world.view().orders;
    orders.iter().map(|order| order.said.clone()).collect()
}

fn is_on_disk(folder: &Path, words: &str) -> bool {
    fs::read_dir(folder).unwrap().any(|file| {
        let file = file.unwrap().path();
        match file.is_dir() {
            true => is_on_disk(&file, words),
            false => String::from_utf8_lossy(&fs::read(&file).unwrap()).contains(words),
        }
    })
}

/// The brain wrote this down before the app began. `who`: the program that asked.
pub(super) fn record(world: &World, who: Option<&str>, said: &[&str]) {
    let record = Record::in_folder(&world.data());
    record.keep(true);
    for said in said {
        record.add(Entry {
            at: Moment::now(),
            said: said.to_string(),
            by: By::Voice,
            who: who.map(str::to_owned),
            app: None,
            did: vec![Did::ran("press tab", None, 400)],
            ended: End::Done,
            why: None,
            ms: Times::default(),
            talk_ms: None,
            changed: None,
        });
    }
}

#[tokio::test(flavor = "local")]
async fn what_they_asked_for_is_there_once_it_is_over_and_not_on_the_disk() {
    let world = World::ready().await;
    assert!(!world.view().keeps_anything());
    world.say("order.ended", over(20.0, "next tab", "done")).await;
    world.say("order.ended", over(10.0, "tidy up the desk", "failed")).await;
    world
        .say("order.ended", over(30.0, "and then she said", "silent"))
        .await;
    let as_they_said_them = ["next tab", "tidy up the desk"];
    assert_eq!(said(&world), as_they_said_them);
    // Another session says once more that they want no record.
    world.another_session().await;
    assert_eq!(said(&world), as_they_said_them);
    assert!(!is_on_disk(world.home.path(), "tidy up"));
    assert!(world.view().keeps_anything());
    world.wish(Wish::Forget).await;
    assert!(said(&world).is_empty() && !world.view().keeps_anything());
}

#[tokio::test(flavor = "local")]
async fn what_goes_on_is_there_until_it_is_over_or_its_session_is() {
    let world = World::ready().await;
    let goes_on = || world.view().goes_on.map(|order| order.said);
    world.say("order.began", json!({"at": 20.0, "said": "next tab"})).await;
    assert_eq!((goes_on().as_deref(), said(&world).len()), (Some("next tab"), 0));
    world.say("order.ended", over(20.0, "next tab", "done")).await;
    assert_eq!((goes_on(), said(&world).len()), (None, 1));
    world
        .say("order.began", json!({"at": 30.0, "said": "tidy up the desk"}))
        .await;
    assert!(goes_on().is_some());
    world.another_session().await;
    assert_eq!(goes_on(), None, "nobody works for it");
}

/// A bar with these tabs, of which the last one is on.
fn has(bar: &Arc<FakeElement>, tabs: &[Arc<FakeElement>]) {
    for (i, tab) in tabs.iter().enumerate() {
        let is_on = i + 1 == tabs.len();
        let _ = tab.clone().with("AXValue", Attribute::Flag(is_on));
    }
    let _ = bar.clone().around(tabs);
}

/// They have a mail in a browser, and a link opens in a tab beside it. The answer is
/// what has its tabs, and what closes that one.
fn browses(mac: &FakeMac) -> (Handle, impl FnMut() + Send + 'static) {
    let [mail, page] = ["Inbox", "News"].map(|name| {
        let tab = FakeElement::new("AXRadioButton").of(BROWSER).titled(name);
        tab.doing(&["AXPress"])
    });
    let bar = FakeElement::new("AXTabGroup");
    has(&bar, slice::from_ref(&mail));
    let window = FakeElement::new("AXWindow").of(BROWSER).around(slice::from_ref(&bar));
    let window = window.taking(&["AXMain"]).doing(&["AXRaise"]);
    let app = FakeElement::new("AXApplication").of(BROWSER);
    let app = app.with("AXMainWindow", Attribute::Element(window.clone()));
    let app = app.with("AXWindows", Attribute::Elements(vec![window]));
    mac.desk.open_app(BROWSER, "Browser", "org.example.browser");
    mac.desk.open_window(5, BROWSER, Rect::new(0.0, 0.0, 400.0, 200.0));
    mac.desk.describe(BROWSER, app);
    mac.workspace.browses_with("/Applications/Browser.app");
    mac.workspace.opens_in(BROWSER, "Browser");
    let (opens, closes, both) = (bar.clone(), bar.clone(), [mail.clone(), page]);
    mac.workspace.loads(move |_| has(&opens, &both));
    (bar, move || has(&closes, slice::from_ref(&mail)))
}

/// The line that opens it, only to read.
fn to_read() -> Value {
    json!({"cmd_id": "c1", "line": "open \"https://news.example.com\"", "frame_seq": 1, "to_read": true})
}

async fn has_closed(bar: &Handle) {
    let closes = async {
        while bar.children().len() > 1 {
            sleep(Duration::from_millis(1)).await;
        }
    };
    timeout(Duration::from_secs(8), closes).await.expect("it closes");
}

#[tokio::test(flavor = "local")]
async fn what_it_opened_to_read_closes_once_all_that_they_asked_for_is_over() {
    let world = World::ready().await;
    let (bar, closes) = browses(&world.mac);
    // The keys of cmd+w, down and up.
    world.mac.sent.after(4, closes);
    world
        .say("order.began", json!({"at": 10.0, "said": "find a train"}))
        .await;
    assert!(world.does(to_read()).await);
    world.say("order.began", json!({"at": 20.0, "said": "next tab"})).await;
    world.say("order.ended", over(20.0, "next tab", "done")).await;
    assert_eq!(bar.children().len(), 2, "the other one goes on");
    world.brain().say("order.ended", over(10.0, "find a train", "done"));
    // It comes to rest at the same time, and wants no line any more.
    world.label("listening").await;
    has_closed(&bar).await;
}

/// They take the mouse at that very moment, and do nothing with it.
#[tokio::test(flavor = "local")]
async fn a_tab_that_they_kept_from_closing_closes_after_what_they_say_next() {
    let world = World::ready().await;
    let (bar, closes) = browses(&world.mac);
    assert!(world.does(to_read()).await);
    let brake = world.mac.hands().brake();
    let (pulled, mut is_pulled) = unbounded_channel();
    world.mac.sent.after(1, move || {
        brake.pull();
        pulled.send(()).unwrap();
    });
    world.say("order.ended", over(10.0, "find a train", "done")).await;
    timeout(Duration::from_secs(8), is_pulled.recv())
        .await
        .expect("it begins");
    assert_eq!(bar.children().len(), 2);
    world.mac.sent.after(4, closes);
    world.say("order.ended", over(20.0, "next tab", "done")).await;
    has_closed(&bar).await;
}

/// Nobody said it, so they read it where their own words would be.
#[tokio::test(flavor = "local")]
async fn what_another_program_asks_for_is_told_beside_the_arrow_with_its_name() {
    let world = World::ready().await;
    world.say("order.began", json!({"at": 20.0, "said": "next tab"})).await;
    assert_eq!(world.scene().bubble, None, "they know what they said");
    let asked = json!({"at": 30.0, "said": "open the budget", "who": "Claude Code"});
    world.say("order.began", asked).await;
    assert_eq!(world.scene().bubble.as_deref(), Some("Claude Code: open the budget"));
}

#[tokio::test(flavor = "local")]
async fn with_a_record_they_are_there_again_after_a_new_start() {
    let mut world = World::new();
    world.settings.record = true;
    record(&world, None, &["tidy up the desk", "next tab"]);
    assert!(is_on_disk(world.home.path(), "tidy up"), "a test finds it where it is");
    world.start();
    world.until(|view| view.orders.len() == 2).await;
    world.until(|view| view.doing.is_some()).await;
    let after_these = 9e9;
    world.say("order.ended", over(after_these, "scroll down", "done")).await;
    assert_eq!(said(&world), ["scroll down", "next tab", "tidy up the desk"]);
    world.change(|settings| settings.record = false).await;
    assert!(said(&world).is_empty(), "the record is deleted, and what came from it");
    assert!(!is_on_disk(world.home.path(), "tidy up"));
}

/// One is there, and goes with the first session, which waits for their yes.
#[tokio::test(flavor = "local")]
async fn nobody_reads_a_record_that_they_do_not_want() {
    let mut world = World::new();
    world.settings.agreed = None;
    record(&world, None, &["tidy up the desk"]);
    world.start();
    world.until(|view| view.asks).await;
    sleep(Duration::from_millis(100)).await;
    settle().await;
    assert!(said(&world).is_empty() && is_on_disk(world.home.path(), "tidy up"));
}
