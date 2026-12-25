//! What goes to the app, in the order it was said.

use std::cell::Cell;

use dardo_kernel::SessionClock;
use dardo_kernel::connection::Message;
use dardo_protocol::brain::{LiveActivity, Speaker, encode_brain};
use dardo_protocol::media::{MediaKind, encode};
use dardo_protocol::{ErrorEvent, Label, LabelUpdated, Say, ev};
use serde::Serialize;
use tokio::sync::mpsc::UnboundedSender;

pub struct Wire {
    session: String,
    clock: SessionClock,
    out: UnboundedSender<Message>,
    sent: Cell<u64>,
    played: Cell<u32>,
    label: Cell<Label>,
    /// The model of the conversation does, whether or not something acts.
    thinks: Cell<bool>,
}

impl Wire {
    pub fn new(session: String, clock: SessionClock, out: UnboundedSender<Message>) -> Wire {
        Wire {
            session,
            clock,
            out,
            sent: Cell::new(0),
            played: Cell::new(0),
            label: Cell::new(Label::Listening),
            thinks: Cell::default(),
        }
    }

    pub fn session(&self) -> &str {
        &self.session
    }

    pub fn tell(&self, event: &str, data: &impl Serialize) {
        let n = self.sent.get() + 1;
        self.sent.set(n);
        let text = encode_brain(event, &format!("evt_{n}"), &self.session, self.clock.now(), data)
            .expect("the brain sends its own events");
        // Nobody listens once the app is gone, and the session ends with it.
        let _ = self.out.send(Message::Text(text));
    }

    /// A piece of the model's voice.
    pub fn play(&self, sound: &[u8]) {
        let n = self.played.get() + 1;
        self.played.set(n);
        let media = encode(MediaKind::VoiceOut, self.clock.now(), n, sound);
        let _ = self.out.send(Message::Media(media));
    }

    /// A few words for the user.
    pub fn say(&self, text: impl Into<String>) {
        self.tell(ev::SAY, &Say { text: text.into() });
    }

    pub fn error(&self, code: &str, message: impl Into<String>) {
        let error = ErrorEvent {
            code: code.into(),
            message: message.into(),
            speech_fallback: None,
            tried: None,
        };
        self.tell(ev::ERROR, &error);
    }

    /// The user talks until it is known what they said.
    pub fn talks(&self, who: Speaker, active: bool) {
        let activity = LiveActivity {
            who,
            active,
            interrupted: None,
        };
        self.tell(ev::LIVE_ACTIVITY, &activity);
    }

    pub fn label(&self) -> Label {
        self.label.get()
    }

    /// The app hears it only when it is another one.
    pub fn show(&self, label: Label) {
        let shown = self.shown();
        self.label.set(label);
        self.tell_another(shown);
    }

    /// Whether the model thinks about what they said in the conversation. The app hears that
    /// only while nothing acts, and in one with the label: between two lines it does not seem
    /// to rest.
    pub fn thinks(&self, thinks: bool) {
        let shown = self.shown();
        self.thinks.set(thinks);
        self.tell_another(shown);
    }

    fn shown(&self) -> (Label, bool) {
        let label = self.label.get();
        (label, label.is_rest() && self.thinks.get())
    }

    fn tell_another(&self, before: (Label, bool)) {
        if self.shown() != before {
            self.tell_label();
        }
    }

    pub fn tell_label(&self) {
        let (label, thinks) = self.shown();
        let label = LabelUpdated {
            label: label.as_str().into(),
            thinks: thinks.then_some(true),
            detail: None,
        };
        self.tell(ev::LABEL_UPDATED, &label);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    #[tokio::test]
    async fn that_it_thinks_goes_out_with_a_label_at_rest() {
        let (out, mut app) = unbounded_channel();
        let wire = Wire::new("s_1".into(), SessionClock::start(), out);
        let mut hears = |labels: &[Value]| {
            let mut heard = vec![];
            while let Ok(Message::Text(text)) = app.try_recv() {
                let mut event: Value = serde_json::from_str(&text).unwrap();
                heard.push(event["data"].take());
            }
            assert_eq!(heard, labels);
        };
        wire.thinks(false);
        hears(&[]);
        wire.thinks(true);
        wire.thinks(true);
        let thinks = json!({"label": "Listening", "thinks": true});
        hears(std::slice::from_ref(&thinks));
        wire.show(Label::Working);
        wire.thinks(false);
        wire.thinks(true);
        wire.show(Label::Listening);
        hears(&[json!({"label": "Working"}), thinks]);
        wire.show(Label::Asking);
        wire.thinks(false);
        wire.show(Label::Paused);
        hears(&[json!({"label": "Waiting for you"}), json!({"label": "Paused"})]);
        wire.thinks(true);
        wire.thinks(false);
        hears(&[json!({"label": "Paused", "thinks": true}), json!({"label": "Paused"})]);
    }

    #[tokio::test]
    async fn events_go_out_in_order_and_a_label_only_when_it_changes() {
        let (out, mut app) = unbounded_channel();
        let wire = Wire::new("s_1".into(), SessionClock::start(), out);
        wire.show(Label::Listening);
        wire.show(Label::Asking);
        wire.show(Label::Asking);
        wire.say("hi");
        wire.error("audio", "No speech heard");
        let mut heard = vec![];
        while let Ok(Message::Text(text)) = app.try_recv() {
            let event: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(event["session"], "s_1");
            heard.push((event["id"].clone(), event["type"].clone(), event["data"].clone()));
        }
        assert_eq!(
            heard,
            [
                (
                    json!("evt_1"),
                    json!("computer.label.updated"),
                    json!({"label": "Waiting for you"})
                ),
                (json!("evt_2"), json!("say"), json!({"text": "hi"})),
                (
                    json!("evt_3"),
                    json!("error"),
                    json!({"code": "audio", "message": "No speech heard"})
                ),
            ]
        );
        assert_eq!(wire.label(), Label::Asking);
    }

    #[test]
    fn talking_to_an_app_that_left_is_harmless() {
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        runtime.block_on(async {
            let wire = Wire::new("s_1".into(), SessionClock::start(), unbounded_channel().0);
            wire.show(Label::Paused);
        });
    }
}
