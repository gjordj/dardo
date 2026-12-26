//! What the user says and wants, on its way to the brain.

use std::process;

use dardo_protocol::brain::{
    ConfirmReply, DrawEvent, Empty, InputAudioEnd, InputNack, InputTextAppend, LiveStart, MemorySet, Point, RecordSet,
    SessionUpdate,
};
use dardo_protocol::{Mode, NackScope, ev};
use dardo_system::Process;

use super::Session;
use super::plan::Plan;

impl Session {
    /// Something the user typed. `replay`: one from the history, which is
    /// nothing new to remember.
    pub fn ask(&self, text: String, replay: bool) {
        self.append(InputTextAppend {
            text,
            replay: replay.then_some(true),
            spoken: None,
        });
    }

    /// What the user said, when the app recognized it by itself.
    pub fn ask_as_spoken(&self, text: String) {
        self.append(InputTextAppend {
            text,
            replay: None,
            spoken: Some(true),
        });
    }

    fn append(&self, text: InputTextAppend) {
        self.wire.tell(ev::INPUT_TEXT_APPEND, &text);
    }

    /// What the microphone hears, at 24 kHz.
    pub fn hear(&self, sound: &[i16]) {
        self.wire.hear(sound);
    }

    /// The user has let go of the talk keys. What they mean by "this" is
    /// where the pointer is.
    pub fn end_of_speech(&self) {
        let pointer = self.devices.desk.pointer();
        let pointer = Some(Point {
            x: pointer.x,
            y: pointer.y,
        });
        self.wire.tell(ev::INPUT_AUDIO_END, &InputAudioEnd { pointer });
    }

    /// `speaks`: the model answers with its voice.
    pub fn start_live(&self, speaks: bool) {
        let live = LiveStart {
            provider: None,
            speak: Some(speaks),
        };
        self.wire.tell(ev::LIVE_START, &live);
    }

    pub fn stop_live(&self) {
        self.wire.tell(ev::LIVE_STOP, &Empty {});
    }

    /// They muted it, and no tab of a terminal is watched for them any more.
    pub fn stop_watching(&self) {
        if !self.watched.borrow().is_empty() {
            self.wire.tell(ev::WATCH_STOP, &Empty {});
        }
    }

    /// What the brain knows about the user.
    pub fn remember(&self, text: String) {
        self.wire.tell(ev::MEMORY_SET, &MemorySet { text });
    }

    /// Whether they want it kept what they ask for and what came of it. The
    /// brain writes it, and drops what there is when they do not.
    pub fn record(&self, on: bool) {
        self.wire.tell(ev::RECORD_SET, &RecordSet { on });
    }

    /// Something happened to the drawings that are on the screen.
    pub fn drawings_changed(&self, event: &DrawEvent) {
        self.wire.tell(ev::DRAW_EVENT, event);
    }

    /// What the user says to the question there is.
    pub fn answer(&self, approved: bool) {
        let Some(confirm_id) = self.question_ends() else { return };
        self.wire
            .tell(ev::CONFIRM_REPLY, &ConfirmReply { confirm_id, approved });
    }

    /// They want it so from now on, see [`Plan::can_become`].
    pub fn change(&self, plan: &Plan) {
        self.update(SessionUpdate {
            confirmations: Some(plan.ask_first),
            ultra_fast: Some(plan.ultra_fast),
            sends: Some(plan.sends),
            pays: Some(plan.pays),
            signs_in: Some(plan.signs_in),
            limits: Some(plan.limits),
            ..SessionUpdate::default()
        });
        self.works_in(plan.mode);
    }

    fn update(&self, changed: SessionUpdate) {
        self.wire.tell(ev::SESSION_UPDATE, &changed);
    }

    /// What it does with their mouse goes on behind their windows at once, in the
    /// app where it was. What it does behind them stays there until it is through:
    /// its keys would go to the app that they have in front.
    fn works_in(&self, mode: Mode) {
        self.wanted.set(mode);
        if mode == Mode::Background && self.goes_on() {
            let desk = &self.devices.desk;
            self.devices
                .hands
                .stay(desk.front().and_then(|app| desk.process(app.pid)));
        }
        if mode == Mode::Background || !self.is_behind() {
            self.moves();
        }
    }

    /// From now on it works where they want it.
    pub(super) fn moves(&self) {
        let mode = self.wanted.get();
        if self.worker.mode.replace(mode) != mode {
            self.heed();
            self.update(SessionUpdate {
                mode: Some(mode),
                ..SessionUpdate::default()
            });
        }
    }

    fn goes_on(&self) -> bool {
        !self.label.get().is_rest() || !self.worker.is_idle() || self.task.borrow().is_some()
    }

    /// It is at something in an app that stays behind their windows.
    fn is_behind(&self) -> bool {
        let is_theirs = |app: Process| app.pid != process::id() as i32;
        self.task.borrow().is_some() || self.devices.hands.work().app().is_some_and(is_theirs)
    }

    /// The user takes over from the agent, or, with Esc, stops everything.
    pub fn stop(&self, scope: NackScope) {
        let stopped = InputNack {
            scope,
            cmd_ids: vec![],
            released: self.held(),
        };
        self.wire.tell(ev::INPUT_NACK, &stopped);
        self.stopping.set(!self.label.get().is_rest());
        self.rest();
    }

    /// Nothing of the session goes on and nothing stays held.
    pub async fn close(&self) {
        self.worker.stop();
        self.devices.hands.let_go().await;
    }
}
