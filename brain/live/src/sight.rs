//! What the model has seen of the screen. It reads a picture longer than words,
//! so it gets the one for the next request while the user still talks.

use std::rc::Rc;

use dardo_kernel::Frame;

use crate::eyes::Eyes;

#[derive(Default)]
pub struct Sight {
    /// The last screenshot in its conversation, and what was on the screen until
    /// then, the newest first. Nothing, if there is none.
    seen: Vec<Rc<Frame>>,
    /// The screen when the user began to talk.
    began: Option<Rc<Frame>>,
    /// The same of the time before, and the screen that their words were about.
    last: Option<(Rc<Frame>, Rc<Frame>)>,
    pays_off: bool,
}

impl Sight {
    /// The user talks. Whether the screenshot of now is likely to be the one
    /// for what they say: that is so when it was the last time. Where a program
    /// writes or a video plays it never is.
    pub async fn is_worth_a_look(&mut self, eyes: &Eyes) -> bool {
        if let Some((began, ended)) = self.last.take() {
            self.pays_off = eyes.is_same(&[began], &ended).await;
        }
        self.began = eyes.look();
        self.pays_off
    }

    /// Their words are there.
    pub fn hears(&mut self, eyes: &Eyes, needs_screen: bool) {
        self.last = self.began.take().zip(eyes.look()).filter(|_| needs_screen);
        self.pays_off &= needs_screen;
    }

    /// Whether the model has a screenshot that shows the same.
    pub async fn has(&self, eyes: &Eyes, now: &Rc<Frame>) -> bool {
        eyes.is_same(&self.seen, now).await
    }

    /// This one is in its conversation now, or none.
    pub fn gets(&mut self, eyes: &Eyes, frame: Option<&Rc<Frame>>) {
        self.seen = frame.map(|frame| eyes.trail(frame)).unwrap_or_default();
    }
}
