//! A session between a brain and a Mac that only pretend.

use std::cell::Cell;
use std::time::Instant;

use dardo_eyes::{Hold, Shot};
use dardo_hands::testing::{FakePoster, FakeWorkspace};
use dardo_hands::{Input, Place, Refusal, Runner, To};
use dardo_kernel::connection::Connection;
use dardo_kernel::job::Job;
use dardo_lines::Button;
use dardo_protocol::brain::{
    self, ClientEvent, ClientState, CommandResult, ConfirmReply, Incoming, InkShape, InputAudioEnd, InputNack,
    InputTextAppend, LiveStart, Paid, Stands, Unread, encode_brain,
};
use dardo_protocol::{NackScope, NotDone, Payment, Say};
use dardo_system::testing::{FakeDesk, FakeElement};
use dardo_system::{Attribute, Display, Element as _, Handle, OwnWindows, Point, Process};
use serde_json::{Value, json};
use tokio::task::yield_now;
use tokio::time::timeout;

use super::*;
use crate::settings::Settings;

const EDITOR: i32 = 10;
const CHAT: i32 = 11;
const TERMINAL: i32 = 12;
/// The pictures have half the pixels of the screen: pixel 10 is at 21.
const SCREEN: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);

struct World {
    session: Rc<Session>,
    brain: Connection,
    eyes: UnboundedSender<Seen>,
    told: UnboundedReceiver<Told>,
    desk: Arc<FakeDesk>,
    hands: Rc<Hands>,
    sent: FakePoster,
    workspace: FakeWorkspace,
    busy: Rc<Cell<bool>>,
    stops: Rc<Cell<Stops>>,
    work: Job<()>,
}

/// An event the brain hears, but for the reports, which come all the time.
fn is_news(event: &ClientEvent) -> bool {
    !matches!(event, ClientEvent::ClientState(_))
}

/// The longest line rests for longer.
async fn soon<T>(what: impl Future<Output = T>) -> T {
    timeout(Duration::from_secs(8), what).await.expect("in time")
}

impl World {
    fn new(change: impl FnOnce(&mut Settings)) -> World {
        let mut settings = Settings {
            mode: Mode::Drive,
            drive: true,
            ..Settings::default()
        };
        change(&mut settings);
        let desk = Arc::new(FakeDesk::new());
        desk.add_display(Display {
            id: 1,
            area: SCREEN,
            scale: 2.0,
        });
        desk.open_app(CHAT, "Chat", "org.example.chat");
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.open_window(1, EDITOR, SCREEN);
        let (sent, workspace) = (FakePoster::default(), FakeWorkspace::default());
        let hands = {
            let (desk, sent, workspace) = (desk.clone(), sent.clone(), workspace.clone());
            let make = move || Runner::new(desk, OwnWindows::default(), Box::new(sent), Box::new(workspace));
            Rc::new(Hands::start(make).unwrap())
        };
        let (app, brain) = Connection::pair();
        let (busy, stops) = (Rc::new(Cell::new(false)), Rc::<Cell<Stops>>::default());
        let devices = Devices {
            desk: desk.clone(),
            hands: hands.clone(),
            heed: Box::new({
                let (busy, stops) = (busy.clone(), stops.clone());
                move |now| {
                    busy.set(now != Stops::Nothing);
                    stops.set(now);
                }
            }),
        };
        let (session, told) = Session::open(Plan::of(&settings), app.told, devices);
        let session = Rc::new(session);
        let (eyes, seen) = unbounded_channel();
        let work = Job::spawn({
            let session = session.clone();
            async move { session.work(app.heard, seen).await }
        });
        World {
            session,
            brain,
            eyes,
            told,
            desk,
            hands,
            sent,
            workspace,
            busy,
            stops,
            work,
        }
    }

    /// The next thing the brain hears that is one.
    async fn until<T>(&mut self, mut find: impl FnMut(Message) -> Option<T>) -> T {
        soon(async {
            loop {
                let message = self.brain.heard.recv().await.expect("the app is there");
                if let Some(found) = find(message) {
                    return found;
                }
            }
        })
        .await
    }

    async fn event(&mut self) -> ClientEvent {
        self.until(|message| event(message).filter(is_news)).await
    }

    async fn state(&mut self, fits: impl Fn(&ClientState) -> bool) -> ClientState {
        self.until(|message| match event(message) {
            Some(ClientEvent::ClientState(state)) if fits(&state) => Some(state),
            _ => None,
        })
        .await
    }

    /// The user does.
    fn wants(&self, mode: Mode) {
        self.session.change(&Plan {
            mode,
            ..Plan::of(&Settings::default())
        });
    }

    /// The brain hears that it does from now on.
    async fn works_in(&mut self, mode: Mode) {
        self.until(|message| match event(message) {
            Some(ClientEvent::SessionUpdate(changed)) => changed.mode.filter(|changed| *changed == mode),
            _ => None,
        })
        .await;
    }

    async fn result(&mut self) -> CommandResult {
        self.until(|message| match event(message) {
            Some(ClientEvent::CommandResults(mut results)) => results.results.pop(),
            _ => None,
        })
        .await
    }

    /// What accessibility lists.
    async fn found(&mut self) -> AxResult {
        self.until(|message| match event(message) {
            Some(ClientEvent::AxResult(found)) => Some(found),
            _ => None,
        })
        .await
    }

    /// What the brain has heard so far, without waiting for the next report.
    async fn so_far(&mut self) -> Vec<Message> {
        for _ in 0..100 {
            yield_now().await;
        }
        std::iter::from_fn(|| self.brain.heard.try_recv().ok()).collect()
    }

    /// The next thing the app hears that is one.
    async fn told<T>(&mut self, mut find: impl FnMut(Told) -> Option<T>) -> T {
        soon(async {
            loop {
                if let Some(found) = find(self.told.recv().await.expect("the session is there")) {
                    return found;
                }
            }
        })
        .await
    }

    fn says(&self, kind: &str, data: Value) {
        let text = encode_brain(kind, "evt_1", "s_1", 0.0, &data).unwrap();
        self.brain.told.send(Message::Text(text)).unwrap();
    }

    fn label(&self, label: Label) {
        self.says(ev::LABEL_UPDATED, json!({"label": label.as_str()}));
    }

    fn line(&self, id: &str, line: &str) {
        self.lines(json!([{"cmd_id": id, "line": line, "frame_seq": 1}]));
    }

    fn lines(&self, lines: Value) {
        self.says(ev::COMMANDS, json!({"cmds": lines}));
    }

    fn task(&self, id: u64, state: &str) {
        self.says(
            ev::TASK_UPDATED,
            json!({"task_id": id, "state": state, "title": "tidy up"}),
        );
    }

    /// As Live does it: each of its replies acts for itself, and then the brain
    /// rests.
    async fn reply(&mut self, line: &str) {
        self.knows(Label::Working).await;
        self.line("c_1", line);
        assert!(self.result().await.ok, "{line}");
        self.knows(Label::Listening).await;
    }

    async fn knows(&self, label: Label) {
        self.label(label);
        while self.session.label.get() != label {
            yield_now().await;
        }
    }

    /// Who gets the keys of a line that does not say it.
    async fn gets_keys(&mut self) -> To {
        self.sent.sent();
        self.reply("press cmd+z").await;
        let sent = self.sent.sent();
        assert!(sent.iter().all(|(_, to)| *to == sent[0].1), "{sent:?}");
        sent[0].1
    }

    fn shows(&self, jpeg: &[u8]) {
        let picture = Mapping {
            width: 200,
            height: 100,
            display: 1,
            area: SCREEN,
        };
        let shot = Shot {
            jpeg: jpeg.into(),
            mapping: picture,
            windows: None,
            changed: Some([0, 0, 200, 100]),
            captured: Instant::now(),
        };
        assert!(self.eyes.send(Seen::Shot(shot)).is_ok());
    }

    /// What the app hears of the text, once the next line is over.
    async fn typed(&mut self) -> Vec<String> {
        self.result().await;
        let told = std::iter::from_fn(|| self.told.try_recv().ok());
        let typed = told.filter_map(|told| match told {
            Told::Types(text) => Some(text),
            Told::Ran(line) => Some(line.written),
            _ => None,
        });
        typed.collect()
    }

    /// The brain has a picture to write lines for.
    async fn seen(&mut self) {
        self.shows(b"a picture");
        self.until(|message| matches!(event(message), Some(ClientEvent::FrameMeta(_))).then_some(()))
            .await;
    }

    /// An editor with a button and a field that has the keys.
    fn describe_editor(&self) -> Arc<FakeElement> {
        let element = |role| FakeElement::new(role).of(EDITOR);
        let area = Rect::new(20.0, 20.0, 40.0, 20.0);
        let save = element("AXButton").titled("Save").placed(area).doing(&["AXPress"]);
        let window = element("AXWindow").placed(SCREEN).around(std::slice::from_ref(&save));
        let app = element("AXApplication")
            .with("AXWindows", Attribute::Elements(vec![window]))
            .with(
                "AXFocusedUIElement",
                Attribute::Element(element("AXTextField").titled("Title")),
            );
        self.desk.describe(EDITOR, app);
        save
    }

    /// An editor with this field, at pixel 10. It does not say whether the
    /// caret is in it.
    fn describe_field(&self, field: Arc<FakeElement>) -> Handle {
        let field = field.of(EDITOR).holding("").writing();
        let field = field.placed(Rect::new(20.0, 20.0, 40.0, 20.0));
        let element = |role| FakeElement::new(role).of(EDITOR).placed(SCREEN);
        let window = element("AXWindow").around(std::slice::from_ref(&field));
        let app = element("AXApplication").around(std::slice::from_ref(&window));
        let windows = Attribute::Elements(vec![window]);
        self.desk.describe(EDITOR, app.with("AXWindows", windows));
        field
    }
}

fn event(message: Message) -> Option<ClientEvent> {
    match message {
        Message::Text(text) => Some(Incoming::parse(&text).unwrap().event),
        Message::Media(_) => None,
    }
}

/// The next thing the app hears that fits.
macro_rules! told {
    ($world:expr, $pattern:pat $(if $fits:expr)? => $value:expr) => {
        $world
            .told(|told| match told {
                $pattern $(if $fits)? => Some($value),
                _ => None,
            })
            .await
    };
}

fn click(at: Point) -> Vec<(Input, To)> {
    let (button, count) = (Button::Left, 1);
    let events = [
        Input::Move(at),
        Input::Down { button, at, count },
        Input::Up { button, at, count },
    ];
    events.map(|event| (event, To::System)).into()
}

#[tokio::test(flavor = "local")]
async fn the_brain_hears_of_the_session_and_gets_each_picture_before_its_details() {
    let mut world = World::new(|_| {});
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1"}));
    let ClientEvent::SessionCreate(asked) = world.event().await else {
        panic!("the session first")
    };
    let found = world.found().await;
    let told = (found.elements.len(), found.truncated);
    assert_eq!(told, (0, Some(true)), "no picture says yet where they are");
    assert_eq!(asked.mode, Mode::Drive);
    world.shows(b"a picture");
    let picture = world.until(|message| match message {
        Message::Media(media) => Some(media),
        Message::Text(text) => {
            assert!(!text.contains(ev::FRAME_META));
            None
        }
    });
    let picture = picture.await;
    let (kind, _, number, jpeg) = media::decode(&picture).unwrap();
    assert_eq!((kind, number, jpeg), (MediaKind::ScreenFrame, 1, &b"a picture"[..]));
    let ClientEvent::FrameMeta(details) = world.event().await else {
        panic!("its details")
    };
    assert_eq!((details.seq, details.display), (1, Some(1)));
    assert_eq!(told!(world, Told::Sees(sees) => sees), Sees::Screen);
}

#[tokio::test(flavor = "local")]
async fn a_line_is_done_and_both_the_brain_and_the_user_hear_of_it() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.label(Label::Working);
    world.line("c_1", "click 10 10");
    let result = world.result().await;
    assert_eq!((&*result.cmd_id, result.ok, result.error), ("c_1", true, None));
    assert!(result.at >= 0.0 && result.at < 60.0, "on the clock of the app");
    let place = Point::new(21.0, 21.0);
    assert_eq!(world.sent.sent(), click(place));
    assert_eq!(told!(world, Told::Acts(at) => at), place);
    assert_eq!(told!(world, Told::Ran(line) => line.written), "click 10 10");
}

#[tokio::test(flavor = "local")]
async fn the_user_sees_what_is_typed_but_no_password() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.desk.type_in_secret(true);
    world.line("c_1", "type \"hunter2\"");
    assert!(world.typed().await.is_empty());
    world.desk.type_in_secret(false);
    world.line("c_2", "type \"Dear Ana\"");
    assert_eq!(world.typed().await, ["Dear Ana"]);
    // It is for an element that is not listed any more.
    world.line("c_3", "type #3 \"hunter2\"");
    assert!(world.typed().await.is_empty(), "nobody knows what it is");
}

/// macOS says it only of the app in front.
#[tokio::test(flavor = "local")]
async fn a_password_for_an_app_behind_is_not_shown_either() {
    let mut world = World::new(|settings| settings.mode = Mode::Background);
    let field = FakeElement::new("AXTextField");
    let password = world.describe_field(field.with("AXSubrole", Attribute::Text("AXSecureTextField".into())));
    world.seen().await;
    world.line("c_1", "click 10 10");
    assert!(world.result().await.ok);
    told!(world, Told::Ran(_) => ());
    world.desk.bring_forward(CHAT);
    world.line("c_2", "type \"hunter2\"");
    assert!(world.typed().await.is_empty());
    assert_eq!(password.value().as_deref(), Some("hunter2"), "it is in the field");
}

#[tokio::test(flavor = "local")]
async fn a_line_that_cannot_be_done_says_why() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.line("c_1", "press #3");
    world.line("c_2", "say \"nothing to do for the app\"");
    world.line("c_3", "open \"Nowhere\"");
    let why = world.result().await.error.unwrap();
    assert!(why.starts_with("bad_command: "), "{why}");
    assert!(world.result().await.ok);
    let refused = world.result().await;
    assert_eq!((&*refused.cmd_id, refused.ok), ("c_3", false));
    world.line("c_4", "press tab");
    let mut ran = async || told!(world, Told::Ran(line) => line.written);
    let ran = [ran().await, ran().await];
    assert_eq!(ran, ["say \"nothing to do for the app\"", "press tab"]);
}

/// macOS shows nobody a picture that goes into the clipboard.
#[tokio::test(flavor = "local")]
async fn they_see_what_a_line_has_copied_of_the_screen() {
    const COPY: &str = "press cmd+ctrl+shift+3";
    let copies = async |world: &mut World, line: &str| {
        let copied = world.workspace.clone();
        world.sent.after(8, move || copied.copies());
        world.line("c_1", line);
        world.result().await;
        let told = std::iter::from_fn(|| world.told.try_recv().ok());
        let mut pictures = told.filter_map(|told| match told {
            Told::Copied(picture) => Some(picture),
            _ => None,
        });
        pictures.next()
    };
    let mut world = World::new(|_| {});
    assert_eq!(copies(&mut world, COPY).await, None, "nobody has seen it yet");
    world.seen().await;
    assert_eq!(copies(&mut world, COPY).await, Some(b"a picture".into()));
    let saved = copies(&mut world, "press cmd+shift+3").await;
    assert_eq!(saved, None, "macOS shows that one itself");
    assert!(world.eyes.send(Seen::Held(Hold::FocusUnknown)).is_ok());
    while world.session.screen.hides.get().is_none() {
        yield_now().await;
    }
    assert_eq!(copies(&mut world, COPY).await, None, "it would be an older one");
    let mut world = World::new(|settings| settings.only_app = Some("Editor".into()));
    world.seen().await;
    assert_eq!(copies(&mut world, COPY).await, None, "there is more on the screen");
}

/// The brain says which line is there to send it: a Return can also begin a new
/// line.
#[tokio::test(flavor = "local")]
async fn what_was_sent_and_is_still_in_its_field_was_not_sent() {
    let mut world = World::new(|_| {});
    let field = FakeElement::new("AXTextArea").of(EDITOR).holding("I'm late");
    let app = FakeElement::new("AXApplication").of(EDITOR);
    let app = app.with("AXFocusedUIElement", Attribute::Element(field));
    world.desk.describe(EDITOR, app);
    world.seen().await;
    world.lines(json!([
        {"cmd_id": "c_1", "line": "press return"},
        {"cmd_id": "c_2", "line": "press return", "sends": true},
    ]));
    let ended = [world.result().await, world.result().await].map(|result| (result.ok, result.error));
    assert_eq!(ended, [(true, None), (false, Some("still_there".into()))]);
}

/// The program there keeps it for later. Whoever says that it was sent asks
/// first.
#[tokio::test(flavor = "local")]
async fn the_brain_can_ask_whether_a_program_has_read_what_was_sent() {
    let mut world = World::new(|_| {});
    let line = "─".repeat(40);
    let shows = |above: &str, boxed: &str| Attribute::Text(format!("{above}\n{line}\n❯ {boxed}\n{line}\n  ⏸ manual"));
    let field = FakeElement::new("AXTextArea").of(TERMINAL).writing();
    let field = field.with("AXValue", shows("⏺ 1", "hi"));
    let app = FakeElement::new("AXApplication").of(TERMINAL);
    let app = app.with("AXFocusedUIElement", Attribute::Element(field.clone()));
    world.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
    world.desk.describe(TERMINAL, app);
    world.seen().await;
    world.line("c_1", "press tab");
    assert_eq!(world.result().await.observed, None);
    world.line("c_2", "press return");
    let observed = world.result().await.observed.unwrap();
    assert_eq!(Value::Object(observed), json!({"unread": true}));
    for (above, boxed, unread, read) in [
        ("⏺ 1", "hi", Some(Unread::Sending), None),
        ("⏺ 1\n❯ hi\n  ⎿  Queued · ctrl+x", "", Some(Unread::Queued), None),
        ("⏺ 1\n❯ hi\n⏺ Hello!", "", None, Some(true)),
    ] {
        field.set("AXValue", shows(above, boxed));
        world.says(ev::AX_QUERY, json!({"query_id": "ax_1", "unread": true}));
        let found = world.found().await;
        assert_eq!(
            (found.unread, found.read, found.elements),
            (unread, read, vec![]),
            "{above}"
        );
    }
}

/// Never what is written there, and nothing once they have ended it.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_how_a_tab_of_a_terminal_stands() {
    let mut world = World::new(|_| {});
    let text = FakeElement::new("AXTextArea").of(TERMINAL).holding("me@mac ~ %");
    let shows = FakeElement::new("AXWindow")
        .of(TERMINAL)
        .titled("api")
        .around(std::slice::from_ref(&text));
    let app = FakeElement::new("AXApplication").of(TERMINAL);
    let app = app
        .with("AXMainWindow", Attribute::Element(shows))
        .with("AXFocusedUIElement", Attribute::Element(text.clone()));
    world.desk.open_app(TERMINAL, "Terminal", "com.apple.Terminal");
    world.desk.describe(TERMINAL, app);
    let watched = |found: AxResult| {
        found
            .watched
            .map(|it| (it.id, it.name, it.stands, it.changed, it.has_keys))
    };
    let is = |id: &str, stands, changed| Some((id.to_owned(), "api".to_owned(), stands, changed, Some(true)));
    world.session.stop_watching();
    for (watch, shows, came) in [
        (
            json!({"id": "w_1", "starts": ""}),
            "me@mac ~ %",
            is("w_1", Stands::Done, Some(true)),
        ),
        (
            json!({"id": "w_2", "starts": "tab \"api\""}),
            "me@mac ~ %",
            is("w_1", Stands::Done, None),
        ),
        (
            json!({"id": "w_1"}),
            "Overwrite it? [y/N]",
            is("w_1", Stands::Asks, Some(true)),
        ),
    ] {
        let _ = text.clone().holding(shows);
        world.says(ev::AX_QUERY, json!({"query_id": "ax_1", "watch": watch}));
        let found = world.found().await;
        assert_eq!(found.query_id, "ax_1");
        assert_eq!(watched(found), came, "{watch}");
    }
    world.session.stop_watching();
    world.says(
        ev::AX_QUERY,
        json!({"query_id": "ax_2", "watch": {"id": "w_1", "ends": true}}),
    );
    world.says(
        ev::AX_QUERY,
        json!({"query_id": "ax_3", "watch": {"id": "w_3", "starts": "tab 7"}}),
    );
    assert_eq!(
        world.event().await,
        ClientEvent::WatchStop,
        "only while something is watched"
    );
    let found = world.found().await;
    assert_eq!((&*found.query_id, found.watched), ("ax_3", None));
    assert!(found.unwatched.unwrap().starts_with(NotDone::NoTab.as_str()));
}

#[tokio::test(flavor = "local")]
async fn when_the_user_takes_over_everything_lets_go_until_the_brain_has_stopped() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.label(Label::Working);
    world.line("c_1", "hold shift");
    assert!(world.result().await.ok);
    assert!(world.busy.get());
    world.line("c_2", "wait 10000");
    world.line("c_3", "press tab");
    while world.session.worker.is_idle() {
        yield_now().await;
    }
    world.session.stop(NackScope::UserInput);
    // They come from the plan that has not stopped yet.
    world.line("c_4", "press tab");
    world.says(
        ev::CONFIRM_REQUEST,
        json!({"confirm_id": "ask_1", "summary": "Send it", "countdown_s": 60.0}),
    );
    let stopped = world.event().await;
    let expected = InputNack {
        scope: NackScope::UserInput,
        cmd_ids: vec![],
        released: vec!["shift".into()],
    };
    assert_eq!(stopped, ClientEvent::InputNack(expected));
    let refused = world.result().await;
    assert_eq!(
        (&*refused.cmd_id, refused.error.as_deref()),
        ("c_4", Some("interrupted"))
    );
    assert!(!world.busy.get());
    world.state(|state| state.held.is_empty()).await;
    world.label(Label::Paused);
    let asks = told!(
        world,
        news @ (Told::Asks { .. } | Told::Label { label: Label::Paused, .. }) => matches!(news, Told::Asks { .. })
    );
    assert!(!asks, "nobody waits for that answer");
    // At rest there is nothing to wait for.
    world.session.stop(NackScope::Escape);
    world.label(Label::Working);
    world.line("c_5", "press tab");
    let result = world.result().await;
    assert_eq!(
        (&*result.cmd_id, result.ok),
        ("c_5", true),
        "nothing is left of the others"
    );
    let shift = |input: &Input| matches!(input, Input::KeyUp(_));
    assert_eq!(world.sent.sent().iter().filter(|(input, _)| shift(input)).count(), 2);
}

#[tokio::test(flavor = "local")]
async fn a_brain_at_rest_wants_nothing_held_and_no_line() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.label(Label::Working);
    world.line("c_1", "hold shift");
    assert!(world.result().await.ok);
    world.line("c_2", "wait 10000");
    world.label(Label::Listening);
    world.state(|state| state.held.is_empty()).await;
    world.line("c_3", "press tab");
    assert_eq!(world.result().await.cmd_id, "c_3");
    assert!(!world.busy.get());
}

#[tokio::test(flavor = "local")]
async fn the_user_can_interrupt_only_what_would_get_in_their_way() {
    for (mode, expected) in [
        (Mode::Drive, true),
        (Mode::DryRun, true),
        (Mode::Background, false),
        (Mode::Guide, false),
    ] {
        let mut world = World::new(|settings| settings.mode = mode);
        world.label(Label::Thinking);
        told!(world, Told::Label { label: Label::Thinking, .. } => ());
        assert_eq!(world.busy.get(), expected, "{mode:?}");
        world.label(Label::Asking);
        told!(world, Told::Label { label: Label::Asking, .. } => ());
        assert!(!world.busy.get(), "they answer with the same mouse");
        if mode == Mode::Drive {
            world.line("c_1", "hold shift");
            told!(world, Told::Ran(_) => ());
            assert!(world.busy.get(), "their click would be another one");
        }
    }
}

/// That is so after each sentence of theirs, and they use their Mac all the while.
#[tokio::test(flavor = "local")]
async fn while_the_model_thinks_about_what_they_said_they_interrupt_nothing() {
    let mut world = World::new(|_| {});
    let thinks = |label: Label| json!({"label": label.as_str(), "thinks": true});
    world.says(ev::LABEL_UPDATED, thinks(Label::Listening));
    let told = told!(world, Told::Label { label, thinks } => (label, thinks));
    assert_eq!((told, world.busy.get()), ((Label::Listening, true), false));
    world.label(Label::Working);
    let told = told!(world, Told::Label { label, thinks } => (label, thinks));
    assert_eq!((told, world.busy.get()), ((Label::Working, false), true));
    // What a job thinks about they can interrupt, as ever.
    world.says(ev::LABEL_UPDATED, thinks(Label::Thinking));
    let told = told!(world, Told::Label { label, thinks } => (label, thinks));
    assert_eq!((told, world.busy.get()), ((Label::Thinking, false), true));
}

#[tokio::test(flavor = "local")]
async fn a_question_waits_for_the_user() {
    let mut world = World::new(|_| {});
    world.seen().await;
    let ask = |id: &str| json!({"confirm_id": id, "cmd_id": "c_1", "summary": "Send it", "countdown_s": 60.0});
    world.label(Label::Asking);
    world.says(ev::CONFIRM_REQUEST, ask("ask_1"));
    let asked = told!(world, Told::Asks { about, by_itself, pays, .. } => (about, by_itself, pays));
    assert_eq!(asked, ("Send it".into(), false, None));
    world.session.answer(true);
    world.session.answer(false);
    let expected = ConfirmReply {
        confirm_id: "ask_1".into(),
        approved: true,
    };
    assert_eq!(world.event().await, ClientEvent::ConfirmReply(expected));
    // They told the brain, and it goes on.
    world.says(ev::CONFIRM_REQUEST, ask("ask_2"));
    world.label(Label::Working);
    told!(world, Told::Answered => ());
    // It does not wait for ever.
    world.says(ev::CONFIRM_REQUEST, ask("ask_3"));
    world.label(Label::Listening);
    told!(world, Told::NeverMind => ());
    world.so_far().await;
    world.session.answer(true);
    world.session.remember("the next thing".into());
    let next = world.until(|message| {
        event(message).filter(|event| !matches!(event, ClientEvent::ClientState(_) | ClientEvent::CommandResults(_)))
    });
    assert!(matches!(next.await, ClientEvent::MemorySet(_)));
}

/// Whoever looks for their card needs longer. What goes by itself has its count.
#[tokio::test(flavor = "local")]
async fn a_question_about_money_has_no_end() {
    let mut world = World::new(|_| {});
    world.seen().await;
    let coffee = Payment {
        amount: Some("18,40 €".into()),
        to: Some("Tostado".into()),
        what: None,
    };
    for (n, (more, seconds, pays)) in [
        (json!({}), Some(60), None),
        (json!({"pays": true}), None, Some(Payment::default())),
        (json!({"pays": true, "payment": coffee}), None, Some(coffee.clone())),
        (
            json!({"pays": true, "payment": coffee, "by_itself": true}),
            Some(60),
            Some(coffee.clone()),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut asked = json!({"confirm_id": format!("ask_{n}"), "summary": "Pay it", "countdown_s": 60.0});
        let what = more.as_object().unwrap().clone();
        asked.as_object_mut().unwrap().extend(what);
        world.says(ev::CONFIRM_REQUEST, asked);
        let (within, says) = told!(world, Told::Asks { within, pays, .. } => (within, pays));
        assert_eq!(within.map(|within| within.as_secs()), seconds, "{more}");
        assert_eq!(says, pays, "{more}");
    }
}

/// They do it with their own mouse, for as long as they need.
#[tokio::test(flavor = "local")]
async fn what_only_they_can_do_waits_and_stops_at_nothing_that_they_do() {
    let mut world = World::new(|settings| settings.mode = Mode::Drive);
    world.seen().await;
    world.label(Label::Working);
    world.line("c_1", "circle 10 20 24 @theirs keep");
    let ring = told!(world, Told::Shows(showing) => showing);
    assert!(ring.done.send(Ok(())).is_ok() && world.result().await.ok);
    world.label(Label::Asking);
    let theirs = json!({"confirm_id": "ask_1", "summary": "Tick the box", "countdown_s": 180.0, "theirs": true});
    world.says(ev::CONFIRM_REQUEST, theirs);
    let asked = told!(world, Told::Asks { about, is_theirs, within, .. } => (about, is_theirs, within));
    assert_eq!(asked, ("Tick the box".into(), true, None));
    assert!(!world.busy.get(), "it is their mouse now");
    // The brain has seen it.
    world.label(Label::Working);
    told!(world, Told::Answered => ());
}

/// Their hand is on its way from the box when it goes on, or from the button of the card.
#[tokio::test(flavor = "local", start_paused = true)]
async fn for_two_seconds_after_what_only_they_could_do_the_pointer_alone_stops_nothing() {
    for (is_theirs, then) in [(true, Stops::AllButMotion), (false, Stops::All)] {
        for they_press in [false, true] {
            let what = format!("theirs: {is_theirs}, with a button: {they_press}");
            let mut world = World::new(|_| {});
            world.label(Label::Asking);
            let question =
                json!({"confirm_id": "ask_1", "summary": "Tick the box", "countdown_s": 180.0, "theirs": is_theirs});
            world.says(ev::CONFIRM_REQUEST, question);
            told!(world, Told::Asks { .. } => ());
            assert_eq!(world.stops.get(), Stops::Nothing, "{what}");
            if they_press {
                world.session.answer(true);
            }
            world.label(Label::Working);
            told!(world, Told::Label { label: Label::Working, .. } => ());
            assert_eq!(world.stops.get(), then, "{what}");
            sleep(Duration::from_millis(1900)).await;
            assert_eq!(world.stops.get(), then, "{what}");
            sleep(Duration::from_millis(700)).await;
            assert_eq!(world.stops.get(), Stops::All, "{what}");
        }
    }
}

/// Each payment has one end, and only the one whose card is there can have it.
#[tokio::test(flavor = "local")]
async fn what_comes_of_a_payment_is_told_once() {
    let mut world = World::new(|_| {});
    world.seen().await;
    let asks = |id: &str| json!({"confirm_id": id, "summary": "Pay $5?", "countdown_s": 60.0, "pays": true});
    world.says(ev::CONFIRM_REQUEST, asks("ask_1"));
    told!(world, Told::Asks { .. } => ());
    // They said "yes", and that is no yes to money.
    world.says(ev::CONFIRM_REQUEST, asks("ask_1"));
    told!(world, Told::SaysTooLittle => ());
    world.says(ev::PAYMENT_BEGAN, json!({"confirm_id": "ask_1"}));
    told!(world, Told::Pays => ());
    // Of any other question this tells that it is answered.
    world.label(Label::Working);
    let is_known = |told: &Told| match told {
        Told::Label { label, .. } => *label == Label::Working,
        told => matches!(told, Told::Answered),
    };
    let next = told!(world, told if is_known(&told) => told);
    assert!(matches!(next, Told::Label { .. }));
    world.says(ev::PAYMENT_SEEN, json!({"confirm_id": "ask_1"}));
    told!(world, Told::SeesThePage => ());
    let ends = |id: &str, ended: &str| json!({"confirm_id": id, "ended": ended});
    world.says(ev::PAYMENT_ENDED, ends("ask_1", "paid"));
    let came = told!(world, Told::Paid(ended, why) => (ended, why));
    assert_eq!(came, (Paid::Yes, None));

    world.says(ev::CONFIRM_REQUEST, asks("ask_2"));
    told!(world, Told::Asks { .. } => ());
    world.says(ev::PAYMENT_SEEN, json!({"confirm_id": "ask_1"}));
    world.says(ev::PAYMENT_ENDED, ends("ask_1", "unknown"));
    let mut declined = ends("ask_2", "not paid");
    declined["why"] = json!("The card was declined.");
    world.says(ev::PAYMENT_ENDED, declined);
    let came = told!(world, Told::Paid(ended, why) => (ended, why));
    assert_eq!(came, (Paid::No, Some("The card was declined.".into())));
}

#[tokio::test(flavor = "local")]
async fn what_the_agent_shows_is_there_when_the_app_says_so() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.line("c_1", "circle 10 20 30");
    let showing = told!(world, Told::Shows(showing) => showing);
    assert_eq!(showing.line.to_string(), "circle 10 20 30");
    assert_eq!(showing.on.picture.unwrap().width, 200);
    assert!(showing.done.send(Err(Refusal::new(NotDone::DrawLimit))).is_ok());
    assert_eq!(world.result().await.error.as_deref(), Some("draw_limit"));
    world.line("c_2", "circle 10 20 30");
    drop(told!(world, Told::Shows(showing) => showing));
    assert_eq!(world.result().await.error.as_deref(), Some("interrupted"));
}

/// The words of a text that could not be typed come that way.
#[tokio::test(flavor = "local")]
async fn words_on_a_card_need_no_picture() {
    let mut world = World::new(|_| {});
    assert!(world.eyes.send(Seen::Held(Hold::NoBounds)).is_ok());
    world.lines(json!([{"cmd_id": "c_1", "line": "answer \"llego tarde\""}]));
    let showing = told!(world, Told::Shows(showing) => showing);
    assert_eq!(showing.line.to_string(), "answer \"llego tarde\"");
    assert!(showing.done.send(Ok(())).is_ok());
    assert!(world.result().await.ok);
}

/// The keys bring it up, and by then their line is done.
#[tokio::test(flavor = "local")]
async fn what_an_app_asks_after_the_last_line_is_told_at_once() {
    let question = || {
        let text = FakeElement::new("AXStaticText").holding("Save the changes?");
        FakeElement::new("AXSheet").around(&[text])
    };
    let editor = |on_it: &[Arc<FakeElement>]| {
        let window = FakeElement::new("AXWindow").around(on_it);
        FakeElement::new("AXApplication").with("AXFocusedWindow", Attribute::Element(window))
    };
    let mut world = World::new(|_| {});
    world.desk.describe(EDITOR, editor(&[]));
    world.seen().await;
    world.task(1, "active");
    world.state(|state| state.app_asks.is_none()).await;
    let desk = world.desk.clone();
    world
        .sent
        .after(4, move || desk.describe(EDITOR, editor(&[question()])));
    world.line("c_1", "press cmd+s");
    assert!(world.result().await.ok);
    world.shows(b"with the question");
    let state = world.state(|state| state.app_asks.is_some()).await;
    assert_eq!(state.app_asks.unwrap(), "Save the changes?");
    // Nobody may see what is on the screen.
    assert!(world.eyes.send(Seen::Held(Hold::FocusUnknown)).is_ok());
    let hidden = world.state(|state| state.frames_held.is_some()).await;
    assert_eq!(hidden.app_asks, None);
    world.shows(b"once more");
    world.state(|state| state.app_asks.is_some()).await;
    // It may be the answer.
    world.line("c_2", "press return");
    world.state(|state| state.app_asks.is_none()).await;
    world.state(|state| state.app_asks.is_some()).await;
    world.task(1, "done");
    world.task(2, "active");
    world.state(|state| state.app_asks.is_none()).await;
    world.line("c_3", "press tab");
    assert!(world.result().await.ok);
    world.shows(b"it stands there still");
    sleep(Duration::from_millis(200)).await;
    let states = world.so_far().await.into_iter().filter_map(event);
    let asks = |event| matches!(event, ClientEvent::ClientState(state) if state.app_asks.is_some());
    assert!(!states.into_iter().any(asks), "it was there before");
}

#[tokio::test(flavor = "local")]
async fn while_something_is_hidden_the_brain_knows_why() {
    let mut world = World::new(|_| {});
    world.describe_editor();
    world.seen().await;
    let why = Hold::NoBounds;
    world.so_far().await;
    assert!(world.eyes.send(Seen::Held(why)).is_ok());
    let mut states = world.so_far().await.into_iter().filter_map(event);
    let Some(ClientEvent::ClientState(state)) = states.next_back() else {
        panic!("it hears so at once")
    };
    assert_eq!(state.frames_held.as_deref(), Some(why.reason()));
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1"}));
    let found = world.found().await;
    let told = (found.elements.len(), found.truncated);
    assert_eq!(told, (0, Some(true)), "it would see some of it there");
    assert_eq!(
        told!(world, Told::Sees(sees) if sees != Sees::Screen => sees),
        Sees::Hidden(why)
    );
    world.shows(b"the next one");
    // A picture that comes before it knows would count for nothing.
    let first = world.until(|message| match message {
        Message::Media(_) => Some("a picture"),
        message => match event(message) {
            Some(ClientEvent::ClientState(state)) if state.frames_held.is_none() => Some("a state"),
            _ => None,
        },
    });
    assert_eq!(first.await, "a state");
    assert_eq!(told!(world, Told::Sees(sees) => sees), Sees::Screen);
}

#[tokio::test(flavor = "local")]
async fn in_the_only_app_the_brain_gets_its_elements_and_can_use_them() {
    let mut world = World::new(|settings| {
        settings.mode = Mode::Background;
        settings.only_app = Some("Editor".into());
    });
    let save = world.describe_editor();
    let process = Process {
        pid: EDITOR,
        started: 2,
    };
    let editor = world.desk.apps().pop().unwrap();
    assert!(world.eyes.send(Seen::Bound(editor, process)).is_ok());
    world.shows(b"a picture");
    let table = world.until(|message| match event(message) {
        Some(ClientEvent::AxElements(table)) => Some(table),
        _ => None,
    });
    let table = table.await;
    assert_eq!((&*table.table, table.frame_seq), ("e1", 1));
    let elements = table.elements.unwrap();
    let button = elements
        .iter()
        .find(|element| element.title.as_deref() == Some("Save"))
        .unwrap();
    let element = json!({"table": "e1", "n": button.n});
    world.lines(json!([{"cmd_id": "c_1", "line": format!("press #{}", button.n.unwrap()), "element": element}]));
    let result = world.result().await;
    assert_eq!((result.ok, result.error), (true, None));
    assert_eq!(save.done(), ["AXPress"]);
    assert_eq!(told!(world, Told::Acts(at) => at), Point::new(40.0, 30.0));
    save.forget();
    world.lines(json!([{"cmd_id": "c_2", "line": format!("box #{}", button.n.unwrap()), "element": element}]));
    assert_eq!(world.result().await.error.as_deref(), Some("stale_target"));
    // Another program than the one in the pictures has its name now.
    let editor = world.desk.apps().pop().unwrap();
    let ended = Process { started: 1, ..process };
    assert!(world.eyes.send(Seen::Bound(editor, ended)).is_ok());
    world.so_far().await;
    world.line("c_3", "press tab");
    assert_eq!(world.result().await.error.as_deref(), Some("no_target_app"));
}

#[tokio::test(flavor = "local")]
async fn no_elements_leave_once_something_is_hidden() {
    let mut world = World::new(|settings| settings.only_app = Some("Editor".into()));
    world.describe_editor();
    let process = Process {
        pid: EDITOR,
        started: 2,
    };
    let editor = world.desk.apps().pop().unwrap();
    assert!(world.eyes.send(Seen::Bound(editor, process)).is_ok());
    world.shows(b"a picture");
    assert!(world.eyes.send(Seen::Held(Hold::NoBounds)).is_ok());
    // The second report comes long after the elements were read.
    for _ in 0..3 {
        let next = world.until(|message| match event(message)? {
            ClientEvent::ClientState(_) => Some("a report"),
            ClientEvent::AxElements(_) => Some("elements"),
            _ => None,
        });
        assert_eq!(next.await, "a report");
    }
}

#[tokio::test(flavor = "local")]
async fn the_brain_hears_what_has_the_keys_and_what_accessibility_lists() {
    let mut world = World::new(|_| {});
    world.describe_editor();
    world.seen().await;
    world.line("c_1", "press tab");
    let after = |state: &ClientState| state.ax_focus.as_ref().is_some_and(|focus| focus.after_cmd.is_some());
    let state = world.state(after).await;
    let focus = state.ax_focus.unwrap();
    assert_eq!(
        (&*focus.role, &*focus.title, focus.after_cmd.as_deref()),
        ("AXTextField", "Title", Some("c_1"))
    );
    assert_eq!(state.frontmost_app.as_deref(), Some("Editor"));
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1"}));
    let found = world.found().await;
    assert_eq!(found.query_id, "ax_1");
    assert!(
        found
            .elements
            .iter()
            .any(|element| element.title.as_deref() == Some("Save"))
    );
}

/// Of some of them nobody can say which is the only one of its name.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_whether_a_list_holds_all_there_is() {
    let mut world = World::new(|_| {});
    let later = || {
        let later = FakeElement::new("AXButton").titled("Later");
        later.placed(Rect::new(20.0, 60.0, 40.0, 20.0))
    };
    let others: Vec<_> = (0..300).map(|_| later()).collect();
    let _ = world.describe_editor().around(&others);
    world.seen().await;
    for (asks, told) in [
        (json!({"query_id": "ax_1"}), (300, Some(true))),
        (json!({"query_id": "ax_1", "front": true}), (301, None)),
    ] {
        world.says(ev::AX_QUERY, asks);
        let found = world.found().await;
        assert_eq!((found.elements.len(), found.truncated), told);
    }
}

#[tokio::test(flavor = "local")]
async fn the_brain_learns_what_has_the_keys_when_no_picture_leaves_either() {
    let mut world = World::new(|_| {});
    world.describe_editor();
    world.seen().await;
    assert!(world.eyes.send(Seen::Held(Hold::NoBounds)).is_ok());
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1", "focus": true}));
    let found = world.found().await;
    let [field] = &found.elements[..] else {
        panic!("one thing has them: {:?}", found.elements)
    };
    assert_eq!((&*field.role, field.title.as_deref()), ("AXTextField", Some("Title")));
    assert_eq!(field.app.as_deref(), Some("org.example.editor"));
}

#[tokio::test(flavor = "local")]
async fn the_brain_learns_what_a_click_would_press() {
    let mut world = World::new(|_| {});
    world.describe_editor();
    world.seen().await;
    // Lines are checked side by side, so it asks about several at once.
    for (question, x) in [("ax_1", 20), ("ax_2", 150)] {
        let at = json!({"x": x, "y": 15, "frame_seq": 1});
        world.says(ev::AX_QUERY, json!({"query_id": question, "at": at}));
    }
    let (save, nothing) = (world.found().await, world.found().await);
    assert_eq!((&*save.query_id, save.elements.len()), ("ax_1", 1));
    assert_eq!(save.elements[0].title.as_deref(), Some("Save"));
    assert_eq!((&*nothing.query_id, nothing.elements.len()), ("ax_2", 0));
}

/// The brain asks for that while the user looks for their card.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_when_a_button_is_gone() {
    type Happens = fn(&World, &FakeElement);
    let ends: [(Happens, bool); 4] = [
        (|_, _| {}, true),
        // Another app is in front of it.
        (|world, _| world.desk.open_window(2, CHAT, SCREEN), true),
        // Its page has closed.
        (|_, button| button.forget(), false),
        // Its app has ended.
        (|world, _| world.desk.quit(EDITOR), false),
    ];
    for (n, (happens, is_there)) in ends.into_iter().enumerate() {
        for has_the_keys in [false, true] {
            let mut world = World::new(|_| {});
            let button = world.describe_editor();
            let mut asks = json!({"query_id": "ax_1", "keeps": true, "at": {"x": 20, "y": 15, "frame_seq": 1}});
            if has_the_keys {
                let app = FakeElement::new("AXApplication").of(EDITOR);
                let app = app.with("AXFocusedUIElement", Attribute::Element(button.clone()));
                world.desk.describe(EDITOR, app);
                asks = json!({"query_id": "ax_1", "keeps": true, "focus": true});
            }
            world.seen().await;
            world.says(ev::AX_QUERY, asks);
            let found = world.found().await.elements;
            assert_eq!(found[0].title.as_deref(), Some("Save"));
            happens(&world, &button);
            world.says(ev::AX_QUERY, json!({"query_id": "ax_2", "kept": true}));
            let kept = world.found().await;
            assert_eq!(
                (&*kept.query_id, kept.elements.len()),
                ("ax_2", usize::from(is_there)),
                "{n}, {has_the_keys}"
            );
        }
    }
}

/// It may be back in a moment, and that is no reason to give up a payment.
#[tokio::test(flavor = "local")]
async fn an_app_that_is_busy_does_not_say_that_a_button_is_gone() {
    let mut world = World::new(|_| {});
    let button = world.describe_editor();
    world.seen().await;
    let at = json!({"x": 20, "y": 15, "frame_seq": 1});
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1", "keeps": true, "at": at}));
    assert_eq!(world.found().await.elements.len(), 1);
    let _ = button.silent_on("AXRole", Unanswered::NoReply);
    world.says(ev::AX_QUERY, json!({"query_id": "ax_2", "kept": true}));
    world.says(ev::AX_QUERY, json!({"query_id": "ax_3", "opens": "Nothing"}));
    assert_eq!(world.found().await.query_id, "ax_3");
}

#[tokio::test(flavor = "local")]
async fn the_brain_finds_what_is_open_over_the_app_unless_it_works_in_that_app_alone() {
    let everywhere = (None, vec!["Mute", "Save"], "Mute");
    let in_editor = (Some("Editor".to_string()), vec!["Save"], "Save");
    for (only_app, listed, pressed) in [everywhere, in_editor] {
        let mut world = World::new(|settings| settings.only_app = only_app);
        world.describe_editor();
        let mute = FakeElement::new("AXButton").titled("Mute");
        let mute = mute.placed(Rect::new(20.0, 20.0, 40.0, 20.0));
        let area = Rect::new(10.0, 10.0, 100.0, 100.0);
        let panel = FakeElement::new("AXWindow").of(CHAT).placed(area).around(&[mute]);
        let chat = FakeElement::new("AXApplication").of(CHAT).placed(area);
        let chat = chat.around(std::slice::from_ref(&panel));
        let windows = Attribute::Elements(vec![panel]);
        world.desk.describe(CHAT, chat.with("AXWindows", windows));
        world.desk.float_window(2, CHAT, area);
        world.seen().await;
        let titles = |found: AxResult| -> Vec<_> { found.elements.into_iter().filter_map(|it| it.title).collect() };
        for asks in [json!({"query_id": "ax_1"}), json!({"query_id": "ax_1", "front": true})] {
            world.says(ev::AX_QUERY, asks);
            assert_eq!(titles(world.found().await), listed);
        }
        let at = json!({"x": 20, "y": 15, "frame_seq": 1});
        world.says(ev::AX_QUERY, json!({"query_id": "ax_2", "at": at}));
        assert_eq!(titles(world.found().await), [pressed]);
    }
}

#[tokio::test(flavor = "local")]
async fn what_was_found_stays_here_when_something_was_hidden_meanwhile() {
    let mut world = World::new(|_| {});
    // It takes a moment to look through these.
    let parts: Vec<_> = (0..3000).map(|_| FakeElement::new("AXGroup")).collect();
    let _ = world.describe_editor().around(&parts);
    world.seen().await;
    world.says(ev::AX_QUERY, json!({"query_id": "ax_1"}));
    // It has begun to look.
    yield_now().await;
    assert!(world.eyes.send(Seen::Held(Hold::NoBounds)).is_ok());
    assert_eq!(world.found().await.elements, []);
}

#[tokio::test(flavor = "local")]
async fn only_the_user_hears_the_name_of_another_app() {
    let mut world = World::new(|settings| settings.only_app = Some("Editor".into()));
    world.desk.open_window(2, CHAT, SCREEN);
    world.seen().await;
    world.line("c_1", "click 10 10");
    let why = world.result().await.error.unwrap();
    assert!(!why.contains("Chat"), "{why}");
    assert_eq!(told!(world, Told::Blocked(note) => note), "Blocked by Chat");
}

/// Nobody sees them, so it asks before it chooses one.
#[tokio::test(flavor = "local")]
async fn the_brain_learns_which_commands_are_in_the_closed_menus() {
    let mut world = World::new(|_| {});
    let item = |title: &str| {
        let item = FakeElement::new("AXMenuItem").of(EDITOR).titled(title);
        item.doing(&["AXPress"])
    };
    let menu = |title: &str, items: &[Arc<FakeElement>]| {
        let menu = FakeElement::new("AXMenu").of(EDITOR).around(items);
        item(title).around(&[menu])
    };
    let save = item("Save").with("AXMenuItemCmdChar", Attribute::Text("S".into()));
    let menus = [
        menu("Apple", &[]),
        menu("Editor", &[]),
        menu("File", std::slice::from_ref(&save)),
    ];
    let bar = FakeElement::new("AXMenuBar").of(EDITOR).around(&menus);
    let app = FakeElement::new("AXApplication").of(EDITOR);
    world
        .desk
        .describe(EDITOR, app.with("AXMenuBar", Attribute::Element(bar)));
    world.seen().await;
    for asks in [
        json!({"query_id": "ax_1", "menus": true}),
        json!({"query_id": "ax_1", "chooses": "File > Save"}),
    ] {
        world.says(ev::AX_QUERY, asks);
        let found = world.found().await;
        let [command] = &found.elements[..] else {
            panic!("there is one: {:?}", found.elements)
        };
        assert_eq!((&*command.role, command.enabled), ("AXMenuItem", Some(true)));
        assert_eq!(found.truncated, None, "that is all of them");
        let told = [&command.ancestor, &command.title, &command.keys].map(|it| it.as_deref().unwrap());
        assert_eq!(told, ["File", "Save", "cmd+s"]);
    }
    world.says(ev::AX_QUERY, json!({"query_id": "ax_2", "chooses": "File > Print"}));
    assert_eq!(world.found().await.elements, []);
    world.line("c_1", "choose \"File > Save\"");
    assert_eq!(world.result().await.error, None);
    assert_eq!(save.done(), ["AXPress"]);
    // They may be the names of pages.
    assert!(world.eyes.send(Seen::Held(Hold::NoBounds)).is_ok());
    world.state(|state| state.frames_held.is_some()).await;
    world.says(ev::AX_QUERY, json!({"query_id": "ax_3", "menus": true}));
    let found = world.found().await;
    assert_eq!((found.elements.len(), found.truncated), (0, Some(true)));
}

/// Before it begins with that, while a model reads the rest of a request.
#[tokio::test(flavor = "local")]
async fn the_brain_learns_which_app_a_name_would_open() {
    let everywhere = (None, ["Chat", "Editor"].map(Some));
    let in_editor = (Some("Editor".to_string()), [None, Some("Editor")]);
    for (only_app, [chat, editor]) in [everywhere, in_editor] {
        let mut world = World::new(|settings| settings.only_app = only_app);
        for app in ["Chat", "Editor"] {
            let path = format!("/Applications/{app}.app").into();
            world.workspace.knows(&app.to_lowercase(), Place::App(path));
        }
        let downloads = Place::Folder("/Users/me/Downloads".into());
        world.workspace.knows("downloads", downloads);
        for (name, title) in [("chat", chat), ("editor", editor), ("Downloads", None), ("Roma", None)] {
            world.says(ev::AX_QUERY, json!({"query_id": name, "opens": name}));
            let found = world.found().await;
            assert_eq!(found.query_id, name);
            let titles: Vec<_> = found
                .elements
                .iter()
                .map(|app| (&*app.role, app.title.as_deref()))
                .collect();
            assert_eq!(
                titles,
                Vec::from_iter(title.map(|title| ("AXApplication", Some(title))))
            );
        }
        assert!(world.workspace.opened().is_empty() && !world.hands.work().is_acting());
    }
}

#[tokio::test(flavor = "local")]
async fn the_brain_hears_which_app_it_opened() {
    let mut world = World::new(|_| {});
    let path = "/Applications/Chat.app";
    world.workspace.knows("chat", Place::App(path.into()));
    world.workspace.opens_in(CHAT, "Chat");
    world.desk.open_window(2, CHAT, SCREEN);
    world.desk.bring_forward(CHAT);
    world.line("c_1", "open \"Chat\"");
    let result = world.result().await;
    assert_eq!((result.ok, result.error.clone()), (true, None));
    assert_eq!(result.observed.unwrap()["opened_app"], "Chat");
}

/// No app is called so. Then the model neither waits for it nor opens it again.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_that_it_was_open_already() {
    let mut world = World::new(|_| {});
    let window = FakeElement::new("AXWindow").titled("Plan – Figma");
    let app = FakeElement::new("AXApplication")
        .of(CHAT)
        .around(std::slice::from_ref(&window));
    world
        .desk
        .describe(CHAT, app.with("AXMainWindow", Attribute::Element(window)));
    world.desk.bring_forward(CHAT);
    world.line("c_1", "open \"Figma\"");
    let result = world.result().await;
    assert_eq!((result.ok, result.error), (true, None));
    let observed = json!({"opened_app": "Chat", "was_open": true});
    assert_eq!(result.observed.map(Value::Object), Some(observed));
}

/// A page may write that so that nobody can read it in a picture.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_what_a_list_says_after_a_pick() {
    let mut world = World::new(|_| {});
    let list = FakeElement::new("AXPopUpButton").of(EDITOR).holding("Choose one");
    let app = FakeElement::new("AXApplication").of(EDITOR);
    let app = app.with("AXFocusedUIElement", Attribute::Element(list.clone()));
    world.desk.describe(EDITOR, app);
    world.desk.float_window(7, EDITOR, SCREEN);
    let desk = world.desk.clone();
    world.sent.after(1, move || {
        desk.close_window(7);
        drop(list.clone().holding("France"));
    });
    world.line("c_1", "press return");
    let result = world.result().await;
    assert_eq!((result.ok, result.error), (true, None));
    assert_eq!(result.observed.map(Value::Object), Some(json!({"chosen": "France"})));
}

/// Else it opens it again, and the user does not learn why they do not see it.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_that_an_app_stays_behind_in_background() {
    let mut world = World::new(|settings| settings.mode = Mode::Background);
    world
        .workspace
        .knows("chat", Place::App("/Applications/Chat.app".into()));
    world.workspace.opens_in(CHAT, "Chat");
    world.desk.open_window(2, CHAT, SCREEN);
    for (front, observed) in [(EDITOR, Some(json!({"stayed_behind": true}))), (CHAT, None)] {
        world.desk.bring_forward(front);
        world.line("c_1", "open \"Chat\"");
        let result = world.result().await;
        assert_eq!((result.ok, result.observed.map(Value::Object)), (true, observed));
    }
}

/// Its windows are like those of any other app.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_that_a_window_of_dardo_is_in_front() {
    let us = std::process::id() as i32;
    let mut world = World::new(|_| {});
    world.desk.open_app(us, "Dardo", "org.example.dardo");
    world.desk.open_window(2, us, SCREEN);
    let settings = FakeElement::new("AXWindow").of(us).titled("Settings");
    let root = FakeElement::new("AXApplication").of(us);
    let root = root.with("AXFocusedUIElement", Attribute::Element(settings));
    world.desk.describe(us, root);
    world.seen().await;
    let state = world.state(|state| state.ax_focus.is_some()).await;
    assert_eq!(state.frontmost_app.as_deref(), Some("Dardo"));
    let focus = state.ax_focus.unwrap();
    assert_eq!((&*focus.title, focus.takes_text), ("Settings", Some(false)));
}

/// The brain asks the user before it changes something there.
#[tokio::test(flavor = "local")]
async fn a_line_acts_in_a_window_of_dardo_only_if_it_was_checked_for_it() {
    let us = std::process::id() as i32;
    let mut world = World::new(|_| {});
    world.desk.open_app(us, "Dardo", "org.example.dardo");
    world.desk.open_window(2, us, SCREEN);
    world.seen().await;
    world.lines(json!([
        {"cmd_id": "c_1", "line": "click 10 10", "frame_seq": 1},
        {"cmd_id": "c_2", "line": "click 10 10", "frame_seq": 1, "own": false},
        {"cmd_id": "c_3", "line": "click 10 10", "frame_seq": 1, "own": true},
    ]));
    for error in [Some("stale_target"), Some("stale_target"), None] {
        assert_eq!(world.result().await.error.as_deref(), error);
    }
    assert_eq!(world.sent.sent(), click(Point::new(21.0, 21.0)), "once");
}

/// The model chooses among the names that are there when nobody has that one.
#[tokio::test(flavor = "local")]
async fn the_brain_hears_whose_tab_it_went_to_and_which_there_are() {
    let mut world = World::new(|_| {});
    let window = FakeElement::new("AXWindow").titled("Ana");
    let window = window.taking(&["AXMain"]).doing(&["AXRaise"]);
    let app = FakeElement::new("AXApplication")
        .of(CHAT)
        .around(std::slice::from_ref(&window));
    world
        .desk
        .describe(CHAT, app.with("AXMainWindow", Attribute::Element(window)));
    world.desk.bring_forward(CHAT);
    world.line("c_1", "tab \"ana\"");
    let result = world.result().await;
    assert_eq!((result.ok, result.error), (true, None));
    assert_eq!(result.observed.unwrap()["opened_app"], "Chat");
    world.line("c_2", "tab \"Audio\"");
    let error = world.result().await.error;
    assert_eq!(error.as_deref(), Some("no_tab: Chat: \"Ana\""));
}

#[tokio::test(flavor = "local")]
async fn the_app_hears_where_the_agent_looks_and_where_it_would_act() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.says(
        ev::SAFETY_STARTED,
        json!({"cmd_id": "c_1", "target": {"x": 10, "y": 10}, "frame_seq": 1}),
    );
    assert_eq!(told!(world, Told::Plans(at) => at), Point::new(21.0, 21.0));
    let finished = |data| world.says(ev::SAFETY_FINISHED, data);
    finished(json!({"cmd_id": "c_1", "outcome": "allow", "reason": "fine"}));
    finished(json!({"cmd_id": "c_1", "outcome": "block", "reason": "it pays"}));
    finished(json!({"cmd_id": "c_1", "withdrawn": true}));
    let ink = json!({"shape": "rect", "x": 10, "y": 20, "w": 30, "h": 40, "ttl_ms": 1200});
    world.says(ev::INK_DRAW, ink);
    assert_eq!(told!(world, Told::GivesUp(why) => why).as_deref(), Some("it pays"));
    assert_eq!(told!(world, Told::GivesUp(why) => why), None);
    let (area, time) = told!(world, Told::Looked(InkShape::Rect, area, time) => (area, time));
    assert_eq!((area, time.as_millis()), (Rect::new(21.0, 41.0, 60.0, 80.0), 1200));
}

/// The user goes on in another app while it works in the editor behind.
#[tokio::test(flavor = "local")]
async fn the_lines_of_a_task_go_on_from_each_other_and_from_no_others() {
    let mut world = World::new(|settings| settings.mode = Mode::Background);
    for (app, field) in [(EDITOR, "Note"), (CHAT, "Message")] {
        let element = |role| FakeElement::new(role).of(app);
        let caret = Attribute::Element(element("AXTextArea").titled(field));
        world
            .desk
            .describe(app, element("AXApplication").with("AXFocusedUIElement", caret));
    }
    world.desk.open_window(2, CHAT, Rect::new(200.0, 0.0, 200.0, 200.0));
    world.seen().await;
    world.task(1, "active");
    world.reply("click 10 10").await;
    world.desk.bring_forward(CHAT);
    // News of it, one for later, and one that was closed.
    for (id, state) in [(1, "active"), (2, "queued"), (3, "done")] {
        world.task(id, state);
    }
    world.says(ev::LIVE_ACTIVITY, json!({"who": "agent", "active": false}));
    assert_eq!(world.gets_keys().await, To::Process(EDITOR));
    world.task(1, "done");
    // The brain judges the next line by what it hears of the caret.
    world
        .state(|state| state.ax_focus.as_ref().is_some_and(|focus| focus.title == "Message"))
        .await;
    assert_eq!(world.gets_keys().await, To::Process(CHAT));
    // Another program that acts line by line begins no task.
    world.reply("click 10 10").await;
    assert_eq!(world.gets_keys().await, To::Process(EDITOR));
    world.task(4, "active");
    assert_eq!(world.gets_keys().await, To::Process(CHAT));
}

#[tokio::test(flavor = "local")]
async fn they_get_their_mouse_back_while_it_works() {
    let mut world = World::new(|_| {});
    world.describe_editor();
    world.seen().await;
    world.reply("click 10 10").await;
    world.knows(Label::Working).await;
    assert!(world.busy.get());
    world.wants(Mode::Background);
    assert!(!world.busy.get(), "they can touch the mouse at once");
    world.works_in(Mode::Background).await;
    world.desk.bring_forward(CHAT);
    assert_eq!(world.gets_keys().await, To::Process(EDITOR), "it goes on where it was");
}

#[tokio::test(flavor = "local")]
async fn what_works_behind_their_windows_stays_there_until_it_is_through() {
    let mut world = World::new(|settings| settings.mode = Mode::Background);
    world.describe_editor();
    world.seen().await;
    world.desk.bring_forward(CHAT);
    let through = json!({"who": "agent", "active": false});
    for is_task in [false, true] {
        if is_task {
            world.task(1, "active");
        }
        world.reply("click 10 10").await;
        world.wants(Mode::Drive);
        assert_eq!(
            world.gets_keys().await,
            To::Process(EDITOR),
            "not in what they have in front"
        );
        world.says(ev::LIVE_ACTIVITY, through.clone());
        if is_task {
            assert_eq!(world.gets_keys().await, To::Process(EDITOR), "it goes on beside Live");
            world.task(1, "done");
        }
        world.works_in(Mode::Drive).await;
        assert_eq!(world.gets_keys().await, To::System);
        world.wants(Mode::Background);
        world.works_in(Mode::Background).await;
        world.says(ev::LIVE_ACTIVITY, through.clone());
    }
}

#[tokio::test(flavor = "local")]
async fn what_live_does_goes_on_until_they_say_something_new() {
    let mut world = World::new(|settings| settings.mode = Mode::Background);
    let field = world.describe_field(FakeElement::new("AXTextField"));
    world
        .workspace
        .knows("editor", Place::App("/Applications/Editor.app".into()));
    world.workspace.opens_in(EDITOR, "Editor");
    world.seen().await;
    world.desk.bring_forward(CHAT);
    let hears = |world: &World, activity: &[Value]| {
        activity.iter().for_each(|it| world.says(ev::LIVE_ACTIVITY, it.clone()));
    };
    let talks = [true, false].map(|active| json!({"who": "user", "active": active}));
    world.reply("open \"Editor\"").await;
    assert_eq!(world.gets_keys().await, To::Process(EDITOR));
    world.reply("click 10 10").await;
    world.reply("type \"Dear \"").await;
    // It asked for the name, and they say it.
    hears(&world, &talks);
    world.reply("type \"Ana\"").await;
    // They cut it off.
    hears(&world, &[json!({"who": "agent", "active": false, "interrupted": true})]);
    hears(&world, &talks);
    world.reply("type \" Maria\"").await;
    assert_eq!(field.value().as_deref(), Some("Dear Ana Maria"));
    hears(&world, &[json!({"who": "agent", "active": false})]);
    hears(&world, &talks);
    assert_eq!(world.gets_keys().await, To::Process(CHAT));
}

#[tokio::test(flavor = "local")]
async fn what_the_user_says_and_wants_gets_to_the_brain() {
    let mut world = World::new(|_| {});
    world.desk.point(Point::new(5.0, 6.0));
    let session = world.session.clone();
    session.ask("open Notes".into(), false);
    session.ask("open Notes".into(), true);
    session.ask_as_spoken("open Notes".into());
    session.end_of_speech();
    session.start_live(true);
    session.stop_live();
    session.stop(NackScope::Escape);
    let mut heard = vec![];
    while heard.len() < 8 {
        heard.push(world.event().await);
    }
    let text = |replay, spoken| {
        ClientEvent::InputTextAppend(InputTextAppend {
            text: "open Notes".into(),
            replay,
            spoken,
        })
    };
    assert_eq!(
        heard[1..4],
        [text(None, None), text(Some(true), None), text(None, Some(true))]
    );
    let pointer = Some(brain::Point { x: 5.0, y: 6.0 });
    assert_eq!(heard[4], ClientEvent::InputAudioEnd(InputAudioEnd { pointer }));
    let live = LiveStart {
        provider: None,
        speak: Some(true),
    };
    assert_eq!(heard[5..7], [ClientEvent::LiveStart(live), ClientEvent::LiveStop]);
    assert!(matches!(&heard[7], ClientEvent::InputNack(stopped) if stopped.scope == NackScope::Escape));
}

#[tokio::test(flavor = "local")]
async fn the_app_hears_the_voice_and_when_the_brain_is_gone() {
    let mut world = World::new(|_| {});
    let sound = media::encode(MediaKind::VoiceOut, 0.0, 1, &[1, 0, 254, 255]);
    world.brain.told.send(Message::Media(sound)).unwrap();
    world.brain.told.send(Message::Text("nonsense".into())).unwrap();
    world.says(ev::SAY, json!(Say { text: "hello".into() }));
    assert_eq!(told!(world, Told::Voice(samples) => samples), [1, -2]);
    assert_eq!(told!(world, Told::Says(text) => text), "hello");
    world.brain.told = unbounded_channel().0;
    told!(world, Told::Ended => ());
    soon(&mut world.work).await;
}

#[tokio::test(flavor = "local")]
async fn a_session_that_closes_leaves_nothing_held() {
    let mut world = World::new(|_| {});
    world.seen().await;
    world.line("c_1", "hold shift");
    assert!(world.result().await.ok);
    soon(world.session.close()).await;
    assert!(world.hands.work().held().is_empty());
}
