//! What an app asks because of the last lines, until the model at work knows it.

use std::cell::RefCell;

use freefall_kernel::Frame;
use freefall_kernel::job::wait_until;
use tokio::sync::Notify;

#[derive(Default)]
pub struct AppQuestions {
    /// As the app said last.
    now: RefCell<Option<String>>,
    /// All of it since somebody began, with the newest picture when the app first
    /// said it: that one shows it. One that was answered can be there for a moment
    /// more.
    said: RefCell<Vec<(String, u64)>>,
    /// What the model saw or heard of since it began. `None`: everything was
    /// stopped, and nobody goes on.
    known: RefCell<Option<Vec<String>>>,
    news: Notify,
}

impl AppQuestions {
    /// The app says so. `newest`: the picture that came last.
    pub fn update(&self, now: Option<String>, newest: Option<&Frame>) {
        let mut said = self.said.borrow_mut();
        if let Some(asks) = now.as_ref().filter(|&asks| said.iter().all(|(said, _)| said != asks)) {
            said.push((asks.clone(), newest.map_or(0, |frame| frame.seq)));
        }
        self.now.replace(now);
        self.news.notify_waiters();
    }

    /// Lines come next, for something new. What is asked until then is nothing
    /// that they brought up.
    pub fn begin(&self) {
        self.now.take();
        self.said.take();
        self.known.replace(Some(vec![]));
    }

    pub fn end(&self) {
        self.known.take();
    }

    /// What was not asked yet on that picture.
    pub fn since(&self, frame: &Frame) -> Option<String> {
        let (asks, said) = (self.now.borrow().clone()?, self.said.borrow());
        let is_new = said
            .iter()
            .any(|(said, shown_on)| *said == asks && *shown_on > frame.seq);
        is_new.then_some(asks)
    }

    /// The model sees the screen, and what is asked there.
    pub fn shown(&self) {
        self.take();
    }

    /// Something that the model does not know, once there is that. It is told once:
    /// an app that asks and asks the same is for the user to see. `is_ours`: whether
    /// it is for whoever waits here.
    pub async fn next(&self, is_ours: impl Fn() -> bool) -> String {
        wait_until(&self.news, || is_ours().then(|| self.take())?).await
    }

    fn take(&self) -> Option<String> {
        let asks = self.now.borrow().clone()?;
        let mut known = self.known.borrow_mut();
        let known = known.as_mut().filter(|known| !known.contains(&asks))?;
        known.push(asks.clone());
        Some(asks)
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;

    use super::*;

    #[test]
    fn a_question_is_told_once_to_whoever_brought_it_up() {
        let questions = AppQuestions::default();
        let next = || questions.next(|| true).now_or_never();
        let asks = |words: &str| questions.update(Some(words.into()), None);
        asks("Save it?");
        assert_eq!(next(), None, "nobody has begun");
        questions.begin();
        assert_eq!(next(), None, "it was there before");
        asks("Save it?");
        assert_eq!(
            questions.next(|| false).now_or_never(),
            None,
            "somebody else is at work"
        );
        assert_eq!(next().unwrap(), "Save it?");
        // The app says it with each report, and again after the next line.
        asks("Save it?");
        questions.update(None, None);
        asks("Save it?");
        assert_eq!(next(), None);
        asks("Replace it?");
        questions.shown();
        assert_eq!(next(), None, "it was on the picture");
        asks("Delete it?");
        questions.end();
        assert_eq!(next(), None, "they said stop");
        questions.begin();
        asks("Save it?");
        assert_eq!(next().unwrap(), "Save it?", "that is another way");
    }

    #[test]
    fn it_is_on_the_picture_that_came_just_before_it() {
        let frame = |seq| {
            let mut frame = Frame::new(vec![], 1, 1, 0.0);
            frame.seq = seq;
            frame
        };
        let questions = AppQuestions::default();
        let says = |asks: Option<&str>, newest| questions.update(asks.map(str::to_owned), Some(&frame(newest)));
        says(Some("Save it?"), 7);
        assert_eq!(questions.since(&frame(6)).unwrap(), "Save it?");
        assert_eq!(questions.since(&frame(7)), None);
        says(None, 8);
        assert_eq!(questions.since(&frame(6)), None, "it is answered");
        // It is there while it closes.
        says(Some("Save it?"), 9);
        assert_eq!(questions.since(&frame(8)), None);
        questions.begin();
        says(Some("Save it?"), 10);
        assert_eq!(questions.since(&frame(9)).unwrap(), "Save it?", "that is another task");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn whoever_waits_hears_of_it_at_once() {
        let questions = AppQuestions::default();
        questions.begin();
        let says = async {
            tokio::task::yield_now().await;
            questions.update(None, None);
            tokio::task::yield_now().await;
            questions.update(Some("Save it?".into()), None);
        };
        assert_eq!(tokio::join!(questions.next(|| true), says).0, "Save it?");
    }
}
