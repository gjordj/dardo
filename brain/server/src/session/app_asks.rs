//! What an app asks because of the last lines, until the model at work knows it.

use std::cell::RefCell;

use freefall_kernel::job::wait_until;
use tokio::sync::Notify;

#[derive(Default)]
pub struct AppQuestions {
    /// As the app said last.
    now: RefCell<Option<String>>,
    /// What the model saw or heard of since it began. `None`: everything was
    /// stopped, and nobody goes on.
    known: RefCell<Option<Vec<String>>>,
    news: Notify,
}

impl AppQuestions {
    /// The app says so.
    pub fn update(&self, now: Option<String>) {
        self.now.replace(now);
        self.news.notify_waiters();
    }

    /// Lines come next, for something new. What is asked until then is nothing
    /// that they brought up.
    pub fn begin(&self) {
        self.now.take();
        self.known.replace(Some(vec![]));
    }

    pub fn end(&self) {
        self.known.take();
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
        let asks = |words: &str| questions.update(Some(words.into()));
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
        questions.update(None);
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

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn whoever_waits_hears_of_it_at_once() {
        let questions = AppQuestions::default();
        questions.begin();
        let says = async {
            tokio::task::yield_now().await;
            questions.update(None);
            tokio::task::yield_now().await;
            questions.update(Some("Save it?".into()));
        };
        assert_eq!(tokio::join!(questions.next(|| true), says).0, "Save it?");
    }
}
