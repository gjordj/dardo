//! A text that a line sent to a program in a terminal, until that has read it. It
//! can wait in a queue there for minutes.

use std::cell::Cell;
use std::time::Duration;

use dardo_protocol::brain::{AxResult, Unread};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep};

/// How long such a program may take to read a key, and how often somebody looks.
/// It mostly takes 15 to 75 ms.
const READS_WITHIN: Duration = Duration::from_millis(700);
/// The same for its question to go once it is answered. One that takes longer
/// hangs, and the user wants to know.
const GOES_WITHIN: Duration = Duration::from_secs(2);
const LOOK: Duration = Duration::from_millis(10);
/// How long a text may wait in its queue until nobody follows it any more, and how
/// often somebody looks. A terminal gives all that it has to show for that.
const FOLLOWS_FOR: Duration = Duration::from_secs(15 * 60);
const NOW_AND_THEN: Duration = Duration::from_secs(3);

/// The last of those texts.
#[derive(Default)]
pub struct Sent {
    /// Nobody knows yet whether it was read.
    is_open: Cell<bool>,
    /// How many there were so far.
    count: Cell<u64>,
    /// Which of them waits in a queue there, and somebody follows it.
    waiting: Cell<u64>,
    waits: Notify,
}

impl Sent {
    pub fn one_more(&self) {
        self.is_open.set(true);
        self.count.set(self.count.get() + 1);
    }

    /// Why it was not read. `None`: it was, or nobody can say. It is told once.
    /// `look`: what the app sees of it now.
    pub async fn why_unread(&self, look: impl AsyncFn() -> Option<AxResult>) -> Option<Unread> {
        if !self.is_open.get() {
            return None;
        }
        let start = Instant::now();
        let unread = loop {
            let unread = look().await.and_then(|found| found.unread);
            let patience = match unread {
                Some(Unread::Sending) => READS_WITHIN,
                Some(Unread::Asking) => GOES_WITHIN,
                _ => break unread,
            };
            if start.elapsed() >= patience {
                break unread;
            }
            sleep(LOOK).await;
        };
        self.is_open.set(false);
        if matches!(unread, Some(Unread::Queued | Unread::Compacting)) {
            self.waiting.set(self.count.get());
            self.waits.notify_one();
        }
        unread
    }

    /// Waits until one that was in the queue has been read. The ones that another
    /// came after are followed no more: that one says it all again.
    pub async fn is_read_at_last(&self, look: impl AsyncFn() -> Option<AxResult>) {
        loop {
            self.waits.notified().await;
            let (waiting, start) = (self.waiting.get(), Instant::now());
            while start.elapsed() < FOLLOWS_FOR && self.count.get() == waiting {
                sleep(NOW_AND_THEN).await;
                let found = look().await;
                if self.count.get() == waiting && found.is_some_and(|found| found.read == Some(true)) {
                    return;
                }
            }
        }
    }
}
