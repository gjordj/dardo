//! What an app says to the brain, and below it what the brain says that only
//! some apps read.
//!
//! A field nobody here knows is ignored: an app may be newer than its brain.
//! `tests/spec.rs` decodes every example of the spec through
//! [`ClientEvent::decode`] and checks that no type lacks a field of its schema.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{BRAIN_TO_CLIENT, CLIENT_TO_BRAIN, Envelope, Mode, NackScope, ev};

// ------------------------------------------------------------------ client -> brain

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Windows,
    Linux,
}

impl Platform {
    const ALL: [Platform; 3] = [Platform::Macos, Platform::Windows, Platform::Linux];

    pub fn parse(name: &str) -> Option<Platform> {
        Platform::ALL.into_iter().find(|platform| platform.as_str() == name)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Platform::Macos => "macos",
            Platform::Windows => "windows",
            Platform::Linux => "linux",
        }
    }

    /// This computer, for a client that names none.
    pub fn host() -> Platform {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_os = "linux") {
            Platform::Linux
        } else {
            Platform::Macos
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Capture {
    Screen,
    App,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SessionCreate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    pub modes: Vec<Mode>,
    pub mode: Mode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_consent: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture: Option<Capture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmations: Option<bool>,
    /// Absent: the brain assumes its own OS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<Platform>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_notes: Option<bool>,
    /// What they say is done at once, though they may go on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultra_fast: Option<bool>,
    /// What they asked to send is sent without a question. Absent: it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sends: Option<bool>,
    /// What they asked to pay is paid without one. Absent: it is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pays: Option<bool>,
    /// A password that they gave is typed without one. Absent: it is not, unless
    /// they said that they want to sign in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signs_in: Option<bool>,
    /// They want to see how much of their plan is used. Absent: nobody looks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<bool>,
}

/// What the user has changed since. What is under way goes on, and what is not
/// here stays as it was.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct SessionUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmations: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultra_fast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sends: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pays: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signs_in: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InputTextAppend {
    pub text: String,
    /// A History replay: the task starts with origin model, never remembered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay: Option<bool>,
    /// The Mac app's on-device transcript of a push to talk the brain could
    /// not transcribe: handled as speech.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoken: Option<bool>,
}

/// Push to talk was released.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InputAudioEnd {
    /// Where the user points then, in global points: a spoken "click" lands
    /// there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<Point>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Empty {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CommandResult {
    pub cmd_id: String,
    pub ok: bool,
    pub at: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed: Option<Map<String, Value>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CommandResults {
    pub results: Vec<CommandResult>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InputNack {
    pub scope: NackScope,
    pub cmd_ids: Vec<String>,
    pub released: Vec<String>,
}

/// A task id: the brain's own integer, or a string a client echoes back.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(untagged)]
pub enum TaskId {
    Int(i64),
    Str(String),
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TaskAction {
    pub task_id: TaskId,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ConfirmReply {
    pub confirm_id: String,
    pub approved: bool,
}

/// Global points where an app says it, and pixels of a frame where the brain
/// does.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The focused element of the target app: what Space or Return would press.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AxFocus {
    pub role: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Whether what is typed goes into a text there. `None`: the client cannot
    /// tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes_text: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_cmd: Option<String>,
    /// As in `AxElement`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Hidden>,
}

/// Whether something is in a field of which nobody is told what: the number of a
/// card, its date or its code, or a code that was sent to the user.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Hidden {
    Filled,
    Empty,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ClientState {
    pub held: Vec<String>,
    /// The target's name when it is frontmost, else null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontmost_app: Option<String>,
    /// The bundle id of the app that `ax_focus` is in (macOS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontmost_bundle: Option<String>,
    pub pointer: Point,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_consent: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ax_focus: Option<AxFocus>,
    /// Why the client holds its frames: a password field it cannot hide, or no
    /// Accessibility access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frames_held: Option<String>,
    /// What an app asks the user now and did not ask before the agent began, in
    /// its first words. `None`: nothing, or the client cannot tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_asks: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct FrameMeta {
    pub seq: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// The part of the screens the frame shows: `x, y, w, h` in global points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<[f64; 4]>,
    /// What changed since the frame before: nothing when it is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_rect: Option<Vec<i64>>,
    /// How many windows of the only app the frame shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<u32>,
    /// When the pixels were captured, on the client clock of `ts` and a
    /// command result's `at` (never later than `ts`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LiveStart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Spoken replies are opt-in: anything but true keeps the voice silent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speak: Option<bool>,
}

/// One row of the accessibility table. Role and names are untrusted app text.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct AxElement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancestor: Option<String>,
    /// Title and text of the dialog, sheet or alert around the element.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<String>,
    /// The open menu, popover, sheet or dialog the element sits in, on top
    /// of the app ("menu", "popover", "sheet" or "dialog"); listed first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// The app it belongs to, when the client knows it: its bundle id, and on
    /// Windows and Linux the file name of its program, without ".exe".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// Of what has the keys, or is under a click: as in `AxFocus`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes_text: Option<bool>,
    /// Only of a command in a closed menu: the keys that do the same, as `press`
    /// takes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<String>,
    /// Of a control that has texts in it: the first one. A row that says
    /// "Deliveries" and below that "12 Elm Street" may be called by both, and
    /// people call it by this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_text: Option<String>,
    /// With it there is no `value`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Hidden>,
    /// Of a field that takes a text: a web page has it, and can call it what it
    /// likes. `None`: none has it, or the client cannot tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_page: Option<bool>,
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AxElements {
    pub table: String,
    pub frame_seq: u64,
    pub frame: [u32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elements: Option<Vec<AxElement>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchanged: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct AxResult {
    pub query_id: String,
    pub elements: Vec<AxElement>,
    /// There is more than that, so one in it may not be the only one of its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<Unread>,
    /// The app sees that it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watched: Option<Watched>,
    /// Nobody watches what the brain asked for, and this is why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwatched: Option<String>,
}

/// A tab or a window of a terminal that somebody watches, as it is now. Never what
/// is written there.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct Watched {
    /// That of the query, or of an older one that watches the same.
    pub id: String,
    /// What it is called now.
    pub name: String,
    pub stands: Stands,
    /// It shows something else than when the brain asked last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<bool>,
    /// What is typed now would go there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_keys: Option<bool>,
    /// The text that the brain asked about is written there, and nothing else is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<bool>,
}

/// How far a program in a terminal is, by what it shows.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Stands {
    Working,
    /// It waits for the next order.
    Done,
    /// It asks the user something.
    Asks,
    /// Something went wrong, and it does not go on.
    Failed,
    /// Nobody can tell from what is there.
    #[default]
    Unclear,
    /// There is no such tab or window any more.
    Gone,
}

/// Why a program in a terminal has not read what was sent to it.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Unread {
    /// The key is on its way there: it is read any moment, or waits then.
    Sending,
    /// It waits until the program is through with what it is at.
    Queued,
    /// The same, and no key hurries it: the program compacts its conversation.
    Compacting,
    /// It answered a question there, and that still stands.
    Asking,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MemorySet {
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct RecordSet {
    pub on: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DrawKind {
    Cleared,
    Dismissed,
    Moved,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DrawBy {
    User,
    Client,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DrawEvent {
    pub kind: DrawKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DrawBy>,
}

/// A decoded client event, as the brain receives it.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    SessionCreate(SessionCreate),
    SessionUpdate(SessionUpdate),
    InputTextAppend(InputTextAppend),
    InputAudioEnd(InputAudioEnd),
    CommandResults(CommandResults),
    InputNack(InputNack),
    TaskActivate(TaskAction),
    TaskDismiss(TaskAction),
    TaskFinish(TaskAction),
    ConfirmReply(ConfirmReply),
    ClientState(ClientState),
    FrameMeta(FrameMeta),
    LiveStart(LiveStart),
    LiveStop,
    WatchStop,
    AxResult(AxResult),
    AxElements(AxElements),
    MemorySet(MemorySet),
    RecordSet(RecordSet),
    DrawEvent(DrawEvent),
}

/// One received text frame: the envelope's fields and the decoded event.
#[derive(Debug, Clone, PartialEq)]
pub struct Incoming {
    pub id: Option<String>,
    pub session: Option<String>,
    pub ts: f64,
    pub event: ClientEvent,
}

impl ClientEvent {
    /// Decode the `data` of a client event named `kind`. A brain-to-client
    /// name or an unknown name is an error.
    pub fn decode(kind: &str, data: Value) -> Result<ClientEvent, String> {
        fn d<T: serde::de::DeserializeOwned>(kind: &str, data: Value) -> Result<T, String> {
            serde_json::from_value(data).map_err(|e| format!("bad {kind} data: {e}"))
        }
        Ok(match kind {
            ev::SESSION_CREATE => ClientEvent::SessionCreate(d(kind, data)?),
            ev::SESSION_UPDATE => ClientEvent::SessionUpdate(d(kind, data)?),
            ev::INPUT_TEXT_APPEND => ClientEvent::InputTextAppend(d(kind, data)?),
            ev::INPUT_AUDIO_END => ClientEvent::InputAudioEnd(d(kind, data)?),
            ev::COMMAND_RESULTS => ClientEvent::CommandResults(d(kind, data)?),
            ev::INPUT_NACK => ClientEvent::InputNack(d(kind, data)?),
            ev::TASK_ACTIVATE => ClientEvent::TaskActivate(d(kind, data)?),
            ev::TASK_DISMISS => ClientEvent::TaskDismiss(d(kind, data)?),
            ev::TASK_FINISH => ClientEvent::TaskFinish(d(kind, data)?),
            ev::CONFIRM_REPLY => ClientEvent::ConfirmReply(d(kind, data)?),
            ev::CLIENT_STATE => ClientEvent::ClientState(d(kind, data)?),
            ev::FRAME_META => ClientEvent::FrameMeta(d(kind, data)?),
            ev::LIVE_START => ClientEvent::LiveStart(d(kind, data)?),
            ev::LIVE_STOP => d::<Empty>(kind, data).map(|_| ClientEvent::LiveStop)?,
            ev::WATCH_STOP => d::<Empty>(kind, data).map(|_| ClientEvent::WatchStop)?,
            ev::AX_RESULT => ClientEvent::AxResult(d(kind, data)?),
            ev::AX_ELEMENTS => ClientEvent::AxElements(d(kind, data)?),
            ev::MEMORY_SET => ClientEvent::MemorySet(d(kind, data)?),
            ev::RECORD_SET => ClientEvent::RecordSet(d(kind, data)?),
            ev::DRAW_EVENT => ClientEvent::DrawEvent(d(kind, data)?),
            other if BRAIN_TO_CLIENT.contains(&other) => return Err(format!("{other} goes brain to client")),
            other => return Err(format!("unknown event {other}")),
        })
    }

    /// The event name on the wire.
    pub fn kind(&self) -> &'static str {
        match self {
            ClientEvent::SessionCreate(_) => ev::SESSION_CREATE,
            ClientEvent::SessionUpdate(_) => ev::SESSION_UPDATE,
            ClientEvent::InputTextAppend(_) => ev::INPUT_TEXT_APPEND,
            ClientEvent::InputAudioEnd(_) => ev::INPUT_AUDIO_END,
            ClientEvent::CommandResults(_) => ev::COMMAND_RESULTS,
            ClientEvent::InputNack(_) => ev::INPUT_NACK,
            ClientEvent::TaskActivate(_) => ev::TASK_ACTIVATE,
            ClientEvent::TaskDismiss(_) => ev::TASK_DISMISS,
            ClientEvent::TaskFinish(_) => ev::TASK_FINISH,
            ClientEvent::ConfirmReply(_) => ev::CONFIRM_REPLY,
            ClientEvent::ClientState(_) => ev::CLIENT_STATE,
            ClientEvent::FrameMeta(_) => ev::FRAME_META,
            ClientEvent::LiveStart(_) => ev::LIVE_START,
            ClientEvent::LiveStop => ev::LIVE_STOP,
            ClientEvent::WatchStop => ev::WATCH_STOP,
            ClientEvent::AxResult(_) => ev::AX_RESULT,
            ClientEvent::AxElements(_) => ev::AX_ELEMENTS,
            ClientEvent::MemorySet(_) => ev::MEMORY_SET,
            ClientEvent::RecordSet(_) => ev::RECORD_SET,
            ClientEvent::DrawEvent(_) => ev::DRAW_EVENT,
        }
    }
}

impl Incoming {
    /// Parse one client text frame.
    pub fn parse(text: &str) -> Result<Incoming, String> {
        let env: Envelope = serde_json::from_str(text).map_err(|e| format!("bad envelope: {e}"))?;
        if !CLIENT_TO_BRAIN.contains(&env.kind.as_str()) {
            return Err(format!("not a client event: {}", env.kind));
        }
        let event = ClientEvent::decode(&env.kind, env.data)?;
        Ok(Incoming {
            id: env.id,
            session: env.session,
            ts: env.ts,
            event,
        })
    }
}

// ------------------------------------------------------------------ brain -> client

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SafetyOutcome {
    Allow,
    Confirm,
    Block,
}

/// `computer.safety.started` and `computer.safety.finished`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct SafetyEvent {
    pub cmd_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<SafetyOutcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Only on `computer.safety.started` for a line that acts at a point:
    /// where it will act, in pixels of frame `frame_seq` (feedback only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_seq: Option<u32>,
    /// Only on a second `computer.safety.finished` for a line that sent a
    /// target but was not sent after all: the overlay goes back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<bool>,
}

/// Latency of one command, in milliseconds per stage.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ClockReport {
    pub cmd_id: String,
    #[serde(default)]
    pub obs: Option<f64>,
    #[serde(default)]
    pub net: Option<f64>,
    #[serde(default)]
    pub inf: Option<f64>,
    #[serde(default)]
    pub line: Option<f64>,
    #[serde(default)]
    pub disp: Option<f64>,
    #[serde(default)]
    pub app: Option<f64>,
    #[serde(default)]
    pub fb: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum InkShape {
    Circle,
    Rect,
}

/// Where the brain looks, in pixels of the last frame. The app shows it for a moment.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InkDraw {
    pub shape: InkShape,
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
    pub ttl_ms: u64,
}

/// So many parts of a list fit well on the screen. The user is asked about no more of them at once, to see all that they
/// say yes to.
pub const SEEN_AT_ONCE: usize = 12;

/// What the agent is going to do for a longer request, part by part. Each one takes the place of the one before, and no
/// part leaves it while the work goes on.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanUpdated {
    /// A step of a written procedure has its number before its words, which [`numbered`] tells apart. Another one has the
    /// number of its place among those that are not `added`.
    pub steps: Vec<String>,
    /// So many of them are over, from the first one, and the agent is at the next one. [`PlanUpdated::state`] tells which
    /// of them are done.
    pub done: usize,
    /// Those that came later, mostly because the user asked for more, by their place, from 0. They have no number, and the
    /// others keep theirs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<usize>,
    /// Those that nobody does, and why. It can be one whose turn has not come.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<StepWhy>,
    /// Those that did not work, and what was tried.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<StepWhy>,
    /// The next one waits for a word of the user.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waits: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct StepWhy {
    /// Its place, from 0.
    pub step: usize,
    /// In a few words for the user. Empty: nobody has said it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

/// How far a step is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState<'a> {
    ToCome,
    /// It is the turn of this one.
    Now,
    /// The same, and it waits for a word of the user.
    Waits,
    Done,
    /// Nobody does it, for this reason.
    Skipped(&'a str),
    /// It did not work, and this was tried.
    Failed(&'a str),
}

impl PlanUpdated {
    /// The question that comes next can be about all of it, and says only how many parts it has. So the user has to see
    /// it, also where no other list is shown.
    pub fn is_asked_about(&self) -> bool {
        self.waits && self.done == 0
    }

    /// Of the step at this place, from 0.
    pub fn state(&self, place: usize) -> StepState<'_> {
        let is_it = |step: &&StepWhy| step.step == place;
        if let Some(step) = self.skipped.iter().find(is_it) {
            return StepState::Skipped(&step.why);
        }
        if let Some(step) = self.failed.iter().find(is_it) {
            return StepState::Failed(&step.why);
        }
        match place.cmp(&self.done) {
            Ordering::Less => StepState::Done,
            Ordering::Equal if self.waits => StepState::Waits,
            Ordering::Equal => StepState::Now,
            Ordering::Greater => StepState::ToCome,
        }
    }
}

/// What stands behind an amount.
const UNITS: [&str; 9] = ["g", "kg", "ml", "l", "mm", "cm", "m", "km", "h"];

/// The number of a step and its words: "7. Count the till" is the seventh of its procedure, and "11.3 Lock it" the
/// third part of the eleventh. `None`: it has no number, as "3 tickets for Ana", "10.30 dentist" and "2.5 kg of flour".
pub fn numbered(step: &str) -> Option<(&str, &str)> {
    let (first, words) = step.split_once(char::is_whitespace)?;
    let (number, words) = (first.trim_end_matches(['.', ')', ':']), words.trim());
    let is_short = |part: &str| (1..=2).contains(&part.len()) && part.bytes().all(|c| c.is_ascii_digit());
    let is_amount = || words.split(' ').next().is_some_and(|word| UNITS.contains(&word));
    let is_of_a_step = match number.rsplit_once('.') {
        // Two digits after a dot are the minutes, but in "1.10." a mark comes behind them.
        Some((_, last)) => first.ends_with(['.', ')']) || last.len() == 1 && !is_amount(),
        None => number.len() < first.len(),
    };
    (is_of_a_step && number.split('.').all(is_short) && !words.is_empty()).then_some((number, words))
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct LiveState {
    pub on: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The user said that nobody is to listen any more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    User,
    Agent,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LiveTranscript {
    pub role: Speaker,
    pub text: String,
    #[serde(rename = "final", default, skip_serializing_if = "Option::is_none")]
    pub is_final: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LiveActivity {
    pub who: Speaker,
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted: Option<bool>,
}

/// What models read and wrote.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tokens {
    pub input: u64,
    /// The part of `input` that a model had kept of earlier requests.
    pub cached: u64,
    pub output: u64,
    /// What that would cost at the prices of the API, in millionths of a dollar.
    #[serde(default)]
    pub microdollars: u64,
    /// The part of `input` and `output` that is not in `microdollars`: nobody
    /// here knows the prices of those models.
    #[serde(default)]
    pub unpriced: u64,
}

/// How much is used of the plan that the model runs on.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Limits {
    /// When that was so, in seconds since 1970.
    pub at: f64,
    /// Those that hold for this model. None: there is no such plan.
    pub all: Vec<Limit>,
}

/// So much can be used until it begins anew.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Limit {
    /// How long it lasts: 5, or the 168 of a week.
    pub hours: u32,
    /// How much of it is used. At 100 the model answers no more.
    pub percent: u32,
    /// When it begins anew, in seconds since 1970.
    pub until: f64,
}

/// Something that the user asked for goes on. It comes again when its words
/// change.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct OrderBegan {
    /// [`Order::at`]: by that it is known again once it is over.
    pub at: f64,
    /// As [`Order::said`], and never empty.
    pub said: String,
    /// As [`Order::who`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
}

/// Something that the user asked for, once it is over.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Order {
    /// When they had said it, or typed it, in seconds since 1970.
    pub at: f64,
    /// In their words, as they were understood. Empty: they said none, or
    /// nobody could read them.
    pub said: String,
    pub by: By,
    /// The other program that asked for it, by the name it gives itself. `None`:
    /// the user did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    /// The app in front then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// What was done for it, one after another.
    pub did: Vec<OrderLine>,
    pub ended: End,
    /// Why it ended so, when somebody said it, or what it asked them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    pub took_ms: i64,
}

/// How an order came.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Voice,
    Typed,
    /// One from before: they chose it, or it had to wait for another one.
    Again,
}

/// How it ended.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum End {
    Done,
    /// It ended with a question for them.
    Asked,
    /// Nothing was said or done: it was for somebody else.
    Silent,
    /// They said more before it was over.
    #[serde(rename = "went on")]
    WentOn,
    Failed,
    #[serde(rename = "stopped by Esc")]
    ByEsc,
    #[serde(rename = "stopped by voice")]
    ByVoice,
    /// With the mouse, the keyboard or a button.
    #[serde(rename = "stopped by hand")]
    ByHand,
    /// Nobody said why: the app closed, or Live ended.
    Stopped,
}

impl End {
    pub fn is_stop(self) -> bool {
        matches!(self, End::ByEsc | End::ByVoice | End::ByHand | End::Stopped)
    }
}

/// A line of the model, and what came of it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct OrderLine {
    /// What was typed is only counted.
    pub line: String,
    /// As the model wrote it, when it named by its words what was found at these
    /// pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote: Option<String>,
    /// What it acted on, as its app calls it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// [`OrderLine::OK`], or [`OrderLine::NOTHING_CHANGED`]. Anything else is
    /// why it did not run.
    pub how: String,
    /// When that was known, after [`Order::at`].
    pub after_ms: i64,
    /// The path of a small picture, a JPEG, of the screen with what it opened.
    /// Only while the brain keeps a record, which it goes with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<String>,
}

impl OrderLine {
    /// It ran.
    pub const OK: &str = "ok";
    /// It ran, and the screen was the same after it.
    pub const NOTHING_CHANGED: &str = "nothing changed";
}

/// They let the payment go that this question was about, and the brain is about to
/// press what pays.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PaymentBegan {
    pub confirm_id: String,
}

/// What pays was pressed, and the brain sees the page since then. Whatever covers that page can
/// go: they, too, may have to do something there.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PaymentSeen {
    pub confirm_id: String,
}

/// What became of the payment that this question was about. It comes once for each
/// that waited for them, whatever happened.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PaymentEnded {
    pub confirm_id: String,
    pub ended: Paid,
    /// Why nothing was paid, or that nobody can tell, in a few words for the user. `None`:
    /// they said no, or stopped it in time, or nobody was asked to look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Whether the money went out.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paid {
    /// The page says that it has the order. A click that went well is no reason to say
    /// so.
    #[serde(rename = "paid")]
    Yes,
    #[serde(rename = "not paid")]
    No,
    /// It was pressed, and nobody can tell what came of that.
    #[serde(rename = "unknown")]
    Unknown,
}

/// One brain envelope as JSON text: brain frames always carry id, session and ts.
pub fn encode_brain(kind: &str, id: &str, session: &str, ts: f64, data: &impl Serialize) -> Result<String, String> {
    if !BRAIN_TO_CLIENT.contains(&kind) {
        return Err(format!("not a brain event: {kind}"));
    }
    let env = Envelope {
        kind: kind.to_string(),
        id: Some(id.to_string()),
        session: Some(session.to_string()),
        ts,
        data: serde_json::to_value(data).map_err(|e| e.to_string())?,
    };
    serde_json::to_string(&env).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platform_reads_back_from_its_name() {
        for platform in Platform::ALL {
            assert_eq!(Platform::parse(platform.as_str()), Some(platform));
            assert_eq!(serde_json::to_value(platform).unwrap(), platform.as_str());
        }
        assert_eq!(Platform::parse("MacOS"), None);
    }

    #[test]
    fn a_step_of_a_procedure_has_a_number_before_its_words() {
        for (step, read) in [
            ("7. Count the till", Some(("7", "Count the till"))),
            ("12) Lock it", Some(("12", "Lock it"))),
            ("11.3 Lock it", Some(("11.3", "Lock it"))),
            ("11.3.  Lock it ", Some(("11.3", "Lock it"))),
            ("11.3.2 Lock it", Some(("11.3.2", "Lock it"))),
            ("1.10. Lock it", Some(("1.10", "Lock it"))),
            ("10.30 dentist", None),
            ("18.00: dinner with Ana", None),
            ("24.12.25 Lock it", None),
            ("2.5 kg of flour", None),
            ("3 tickets for Ana", None),
            ("10:30 at the station", None),
            ("1.000 stamps", None),
            ("Count the till", None),
            ("7.", None),
            ("7. ", None),
            ("", None),
        ] {
            assert_eq!(numbered(step), read, "{step:?}");
        }
    }

    #[test]
    fn a_step_is_done_only_when_nothing_else_is_said_of_it() {
        let why = |step, why: &str| StepWhy { step, why: why.into() };
        let mut plan = PlanUpdated {
            steps: [
                "1. Lock up",
                "2. Count the till",
                "3. Lights off",
                "4. Water the plants",
                "5. Go",
            ]
            .map(String::from)
            .into(),
            done: 2,
            skipped: vec![why(3, "you said no")],
            failed: vec![why(1, "the drawer is stuck")],
            ..PlanUpdated::default()
        };
        let states = |plan: &PlanUpdated| {
            (0..5)
                .map(|place| format!("{:?}", plan.state(place)))
                .collect::<Vec<_>>()
        };
        let [failed, skipped] = ["Failed(\"the drawer is stuck\")", "Skipped(\"you said no\")"];
        assert_eq!(states(&plan), ["Done", failed, "Now", skipped, "ToCome"]);
        plan.waits = true;
        assert_eq!(states(&plan)[2], "Waits");
        plan.done = 5;
        assert_eq!(states(&plan), ["Done", failed, "Done", skipped, "Done"]);
    }

    /// Whether a picture is from before a click hangs on it.
    #[test]
    fn a_moment_comes_in_as_it_was_sent() {
        let sent = 9.493397142970935;
        let read: FrameMeta = serde_json::from_str(&format!(r#"{{"seq": 1, "captured": {sent:?}}}"#)).unwrap();
        assert_eq!(read.captured, Some(sent));
    }
}
