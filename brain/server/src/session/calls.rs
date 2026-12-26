//! What another program asks of a session (`dardo mcp`), and the answers.

use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use dardo_data::{Did, End};
use dardo_gate::AskedFor;
use dardo_protocol::Origin;
use dardo_text::text::on_one_line;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::{Instant, timeout_at};

use super::Session;
use super::jobs::Job;
use super::planning::Wanted;
use super::working::Working;

/// Of a name, in characters. The user reads it before each request.
const MAX_NAME: usize = 40;
const BUSY: &str = "Dardo still does something else. Try again when that is over.";
const WAITS: &str = "waits until Dardo has done something else";
/// Why a job stops.
const LEFT: &str = "the program that asked for it has left it";
/// How long the app may take to show what the last line did.
const SHOWS_WITHIN: Duration = Duration::from_secs(1);

#[derive(Debug, Deserialize)]
pub struct Request {
    /// The name that the program gives itself.
    who: Option<String>,
    /// So many seconds it waits for a job. `None`: until it is over.
    within: Option<u64>,
    #[serde(flatten)]
    call: Call,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Call {
    /// What it wants, in words. That is a job.
    Do {
        request: String,
    },
    /// For one that went on.
    Wait {
        job: u64,
    },
    Stop {
        job: u64,
    },
    /// The screen.
    See,
}

impl Session {
    /// `news`: hears how a job goes that the program waits for. When this is dropped
    /// before its end, the program has left, and the job stops.
    pub async fn call(&self, request: Request, news: &dyn Fn(&str)) -> Result<Value, String> {
        let Request { who, within, call } = request;
        // No clock goes as far as some numbers do. Then it waits until the end.
        let until = within.and_then(|within| Instant::now().checked_add(Duration::from_secs(within)));
        match call {
            Call::Do { request } => {
                let who = who.as_deref().and_then(name);
                let who = who.unwrap_or_else(|| self.place.texts().orders.another_program.to_owned());
                let job = self.take_on(&who, request, until, news).await?;
                Ok(self.follow(job, until, news).await)
            }
            Call::Wait { job } => Ok(self.follow(self.jobs.find(job)?, until, news).await),
            Call::Stop { job } => {
                let job = self.jobs.find(job)?;
                drop(self.waits_for(&job));
                Ok(self.follow(job, None, news).await)
            }
            Call::See => {
                self.place.screen.fresh().await?;
                Ok(json!({"app": self.place.app(), "jpeg": self.picture()}))
            }
        }
    }

    async fn take_on(
        &self,
        who: &str,
        request: String,
        until: Option<Instant>,
        news: &dyn Fn(&str),
    ) -> Result<Job, String> {
        if request.trim().is_empty() {
            return Err("the request is empty".into());
        }
        // Whatever was asked for before goes first, above all what the user wants.
        while self.place.floor.is_busy() {
            news(WAITS);
            before(until, self.place.floor.is_free()).await.ok_or(BUSY)?;
        }
        let (trace, heard) = self.place.asks(who, &request);
        let wanted = Wanted {
            asked: Some(AskedFor::by_a_program(who).in_its_words(&request)),
            trace: trace.clone(),
            ..Wanted::new(request, Origin::Model)
        };
        let started = trace.unless_begun(self.planning.start(wanted));
        let number = started.map_err(|refusal| refusal.to_string())?.task;
        let job = Job { number, heard };
        self.jobs.add(&job);
        Ok(job)
    }

    /// What came of it, or how far it is when its time is up.
    async fn follow(&self, mut job: Job, until: Option<Instant>, news: &dyn Fn(&str)) -> Value {
        let waits = self.waits_for(&job);
        let ended = before(until, job.ended(news)).await;
        waits.leaves_it();
        let heard = job.heard.borrow().clone();
        let Some(order) = ended else {
            return json!({"job": job.number, "state": "goes on", "last": heard.last, "said": heard.said});
        };
        let did: Vec<_> = order.did.iter().filter(|did| did.acts()).collect();
        let picture = match did.is_empty() {
            true => None,
            false => self.picture_after().await,
        };
        json!({
            "job": job.number,
            "state": state(order.ended),
            "why": order.why,
            "said": heard.said,
            "did": did.into_iter().map(Did::to_string).collect::<Vec<_>>(),
            "jpeg": picture,
        })
    }

    fn waits_for(&self, job: &Job) -> Working {
        Working::on(job.number, self.place.clone(), LEFT)
    }

    /// With what the last line did.
    async fn picture_after(&self) -> Option<String> {
        let now = self.place.clock.now();
        self.place
            .screen
            .ring
            .wait_for(|frame| frame.t > now, SHOWS_WITHIN)
            .await;
        self.picture()
    }

    /// `None`: the app keeps the screen back.
    fn picture(&self) -> Option<String> {
        let screen = &self.place.screen;
        let frame = screen.ring.newest().filter(|frame| screen.hold.trusts(frame));
        frame.map(|frame| BASE64_STANDARD.encode(&frame.jpeg))
    }
}

/// As the other program reads it.
fn state(ended: End) -> &'static str {
    match ended {
        End::Done | End::Silent => "done",
        End::Asked => "asked",
        End::Failed => "failed",
        End::ByEsc | End::ByVoice | End::ByHand => "stopped by the user",
        End::WentOn => "stopped for something else that the user asked for",
        End::Stopped => "stopped",
    }
}

/// `None`: that took too long.
async fn before<T>(until: Option<Instant>, work: impl Future<Output = T>) -> Option<T> {
    match until {
        Some(until) => timeout_at(until, work).await.ok(),
        None => Some(work.await),
    }
}

/// What the user reads. Anybody can say any name, so nothing in it looks like the
/// end of one. `None`: it is none.
fn name(said: &str) -> Option<String> {
    let is_of_a_name = |letter: char| letter.is_alphanumeric() || "-_.()+&'".contains(letter);
    let letters = said
        .chars()
        .map(|letter| if is_of_a_name(letter) { letter } else { ' ' });
    let name = on_one_line(&letters.collect::<String>(), MAX_NAME);
    (!name.is_empty()).then_some(name)
}
