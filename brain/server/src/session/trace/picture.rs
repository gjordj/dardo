//! A small picture of what a line opened, for who looks later at what was done.

use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::Frame;
use dardo_kernel::job::off_thread;
use dardo_picture::Picture;
use dardo_planner::Posted;
use tokio::time::Instant;

use super::Traces;

/// How long a page may take until nothing on it moves any more. After that it is
/// taken as it is: a film never stands still.
const LOADS_WITHIN: Duration = Duration::from_secs(3);
/// It is there when nothing has moved for so long.
const RESTS: Duration = Duration::from_millis(500);
/// How long a frame may be on its way to us.
const ARRIVES_WITHIN: Duration = Duration::from_millis(500);
/// No app shows sooner what a line did to it, in seconds.
const AT_ONCE: f64 = 0.05;
/// Its longer side, in pixels: two for each point of the page that shows it.
const SIDE: usize = 640;
const QUALITY: u8 = 70;

/// The last line that went out to do something in an app.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Out {
    /// So many went out before it.
    after: u64,
    /// When it did, on the clock of the session.
    at: f64,
    /// So often the screen had changed by then.
    changes: u64,
}

impl Traces {
    pub(super) fn goes_out(&self) {
        self.out.set(Out {
            after: self.out.get().after + 1,
            at: self.clock.now(),
            changes: self.ring.changes(),
        });
        // Whoever waits for a picture takes the last one from before this line.
        self.ring.notify();
    }

    /// Of what the line `out` opened. `None`: nothing came up, or nobody may see it.
    pub(super) async fn picture(&self, out: Out, posted: Posted) -> Option<Vec<u8>> {
        let jpeg = self.came_up(out, posted).await?.jpeg.clone();
        off_thread(move || {
            let picture = Picture::from_jpeg(&jpeg).ok()?;
            Some(picture.shrunk(SIDE).to_jpeg(QUALITY))
        })
        .await
    }

    /// The screen when what it opened is there.
    async fn came_up(&self, out: Out, posted: Posted) -> Option<Rc<Frame>> {
        let ring = &self.ring;
        let latest = Instant::now() + LOADS_WITHIN;
        let is_past = || self.out.get() != out;
        let has_changed = |since: u64| ring.changes() != since;
        // Without its description nobody knows yet when it was taken.
        let is_known = |frame: &Frame| posted.client_at.is_none() || frame.details().is_some();
        let shows_it = |frame: &Frame| {
            is_known(frame) && frame.shows_after(posted.at, posted.client_at) && !self.hold.covers(frame)
        };
        ring.wait_for(|_| is_past() || has_changed(out.changes), self.reacts_within)
            .await?;
        loop {
            let changes = ring.changes();
            let left = latest.saturating_duration_since(Instant::now());
            let moves = ring.wait_for(|_| is_past() || has_changed(changes), RESTS.min(left));
            let rests = moves.await.is_none();
            // Nothing may have moved since it is there: the app says so each second.
            if is_past() || rests && (left <= RESTS || ring.find(shows_it).is_some()) {
                break;
            }
        }
        let is_new = has_changed(out.changes);
        let mut next = f64::INFINITY;
        if is_past() {
            next = self.out.get().at;
            // They come one after the other: with one from after that line all are here.
            let is_after = |frame: &Frame| is_known(frame) && taken(frame) > next;
            ring.wait_for(is_after, ARRIVES_WITHIN).await;
        }
        let mut frames = ring.latest(usize::MAX);
        frames.retain(|frame| shows_it(frame) && (is_new || frame.changed) && taken(frame) <= next + AT_ONCE);
        let before = frames.iter().filter(|frame| taken(frame) <= next).count();
        frames.into_iter().nth(before.saturating_sub(1))
    }
}

/// When that was, on the clock of the session: the app says how old it was when it
/// sent it.
fn taken(frame: &Frame) -> f64 {
    let age = frame.client_ts.zip(frame.captured());
    frame.t - age.map_or(0.0, |(sent, captured)| sent - captured)
}
