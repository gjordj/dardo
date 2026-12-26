//! Tabs of a terminal that the user wants to hear of: when what runs there is done,
//! asks something, or went wrong. No model is asked and no picture is taken for it.
//! The app says how each stands ([`Stands`]), and never what is written there.

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::rc::Rc;
use std::time::Duration;

use dardo_data::{By, End};
use dardo_gate::AskedFor;
use dardo_instant::{Watch as Wanted, did_not_run, in_words, watch};
use dardo_kernel::job::wait_until;
use dardo_lines::apps::is_terminal_by_name;
use dardo_lines::called::fit;
use dardo_lines::{Verb, quote};
use dardo_live::Ordered;
use dardo_protocol::Watch;
use dardo_protocol::brain::{Stands, Watched};
use dardo_text::text::len;
use dardo_text::tongue::Tongue;
use tokio::sync::Notify;
use tokio::time::sleep;

use super::asked::{Asked, Cause};
use super::floor::Turn;
use super::trace::{Came, Trace};
use super::workplace::Workplace;

/// Of an error the app shows as one about such an order.
pub const CODE: &str = "watch";
/// How often somebody looks. What shows the same twice in a row has come to rest. A
/// terminal gives all that it has to show for that.
pub const LOOKS_EVERY: Duration = Duration::from_secs(5);
/// How long the tab takes to have the keys, and to show what was typed there.
const SHOWS_WITHIN: Duration = Duration::from_secs(2);
const LOOK: Duration = Duration::from_millis(100);
/// Of a name, in characters: they hear it.
const MAX_NAME: usize = 40;

const NO_ANSWER: [&str; 2] = ["the terminal did not answer", "la terminal no ha contestado"];

/// What they want watched, or no longer.
pub struct Order {
    title: String,
    wanted: Wanted,
}

/// What to tell the program there once it is done.
#[derive(Clone)]
struct Then {
    text: String,
    /// Another program wants it, and this is what it asked for.
    by_another: Option<AskedFor>,
}

struct Watching {
    id: String,
    /// As it was called last.
    name: String,
    then: Option<Then>,
    /// They know of the question that is there now.
    is_told: bool,
}

#[derive(Default)]
pub struct Watches {
    all: RefCell<Vec<Watching>>,
    count: Cell<u64>,
    news: Notify,
}

impl Order {
    /// `None`: they want something else, or a model has to find out what they mean.
    pub fn read(words: &str, place: &Workplace) -> Option<Order> {
        let terms = &place.terms;
        if !terms.can("ax.watch") || terms.mode().posts_nothing() {
            return None;
        }
        let wanted = watch(words)?;
        // "Tell me when it is done" is about what they look at, and that can be a download.
        let in_front = || terms.target_app.clone().or_else(|| place.client.reported.front_app());
        let is_there = || in_front().is_some_and(|app| is_terminal_by_name(&app));
        let is_in_front = matches!(wanted, Wanted::Start { which: None, .. });
        (!is_in_front || is_there()).then(|| Order {
            title: words.into(),
            wanted,
        })
    }

    /// Whoever acts goes on. `by_another`: who wants it, when the words are not the
    /// user's.
    pub async fn run(self, place: &Workplace, trace: &Trace, by_another: Option<AskedFor>) -> Ordered {
        let tongue = place.tongue();
        let told = match self.wanted {
            Wanted::Start { which, then } => {
                let line = which.map(|tab| Verb::Tab(tab).to_string()).unwrap_or_default();
                let then = then.map(|text| Then { text, by_another });
                match place.watches.start(place, line, then).await {
                    Ok(name) => {
                        trace.did_itself(&format!("watch {}", quote(&name)));
                        begun(&name, tongue)
                    }
                    Err(why) => return Ordered::Failed(did_not_run(&self.title, &why, tongue)),
                }
            }
            Wanted::Stop(name) => {
                let ended = place.watches.stop(place, name.as_deref());
                no_longer(&ended, tongue)
            }
            Wanted::List => list(&place.watches.names(), tongue),
        };
        trace.tells(&told);
        place.says(told.clone());
        Ordered::Done(told)
    }
}

impl Watches {
    fn names(&self) -> Vec<String> {
        self.all.borrow().iter().map(|one| one.name.clone()).collect()
    }

    /// The name of what is watched from now on. The error is for the user.
    async fn start(&self, place: &Workplace, line: String, then: Option<Then>) -> Result<String, String> {
        self.count.set(self.count.get() + 1);
        let query = Watch {
            id: format!("w_{}", self.count.get()),
            starts: Some(line),
            ..Watch::default()
        };
        let found = place.client.watch(query).await;
        let found = found.ok_or_else(|| place.tongue().pick(NO_ANSWER).to_owned())?;
        let Some(Watched { id, name, .. }) = found.watched else {
            return Err(found.unwatched.unwrap_or_default());
        };
        let new = Watching {
            id,
            name: name.clone(),
            then,
            is_told: false,
        };
        let mut all = self.all.borrow_mut();
        // They said it again of the same tab.
        all.retain(|one| one.id != new.id);
        all.push(new);
        self.news.notify_one();
        Ok(name)
    }

    /// Nothing of that name is watched any more, and without one nothing at all. The names of what was.
    pub fn stop(&self, place: &Workplace, name: Option<&str>) -> Vec<String> {
        let is_it = |one: &mut Watching| name.is_none_or(|name| fit(name, &one.name).is_some());
        let ended: Vec<Watching> = self.all.borrow_mut().extract_if(.., is_it).collect();
        ended.iter().for_each(|one| place.client.watches_no_more(&one.id));
        ended.into_iter().map(|one| one.name).collect()
    }

    /// They stopped everything, or do not want to be spoken to. They hear it when something was watched.
    pub fn stop_all(&self, place: &Workplace) {
        let ended = self.stop(place, None);
        if !ended.is_empty() {
            place.says(no_longer(&ended, place.tongue()));
        }
    }

    /// Looks after all of them, for as long as the session is there.
    pub async fn follow(&self, place: &Rc<Workplace>) -> Infallible {
        loop {
            wait_until(&self.news, || (!self.all.borrow().is_empty()).then_some(())).await;
            sleep(LOOKS_EVERY).await;
            let ids: Vec<String> = self.all.borrow().iter().map(|one| one.id.clone()).collect();
            for id in ids {
                self.look(place, &id).await;
            }
        }
    }

    async fn look(&self, place: &Rc<Workplace>, id: &str) {
        let query = Watch {
            id: id.into(),
            ..Watch::default()
        };
        // An app that is busy says nothing.
        let Some(now) = place.client.watch(query).await.and_then(|found| found.watched) else {
            return;
        };
        let (name, over) = {
            let mut all = self.all.borrow_mut();
            // They may have ended it meanwhile.
            let Some(at) = all.iter().position(|one| one.id == id) else {
                return;
            };
            let one = &mut all[at];
            if now.stands != Stands::Gone {
                one.name = now.name.clone();
            }
            // What it is to be told needs the turn to act: it is still done once nobody has that.
            if !one.is_news(&now) || now.stands == Stands::Done && one.then.is_some() && place.floor.is_busy() {
                return;
            }
            let name = one.name.clone();
            let is_over = now.stands != Stands::Asks;
            // Before anything is typed: it is told that once, whatever comes of it.
            (name, is_over.then(|| all.remove(at)))
        };
        let tongue = place.tongue();
        let then = over.and_then(|one| one.then).filter(|_| now.stands == Stands::Done);
        let told = match then {
            None => how_it_stands(&name, now.stands, tongue),
            Some(then) => told_it(&name, goes_on(place, id, then).await, tongue),
        };
        if now.stands != Stands::Asks {
            place.client.watches_no_more(id);
        }
        place.says(told);
    }
}

impl Watching {
    /// Whether they are to hear of it. Nothing is, as long as something moves there.
    fn is_news(&mut self, now: &Watched) -> bool {
        if now.stands == Stands::Gone {
            return true;
        }
        if now.changed == Some(true) {
            // It may be another question.
            self.is_told = false;
            return false;
        }
        match now.stands {
            Stands::Done | Stands::Failed => true,
            Stands::Asks => !std::mem::replace(&mut self.is_told, true),
            Stands::Working | Stands::Unclear | Stands::Gone => false,
        }
    }
}

/// Types it in that tab and sends it, as if they had said so there: past the same gate.
/// The error is for the user.
async fn goes_on(place: &Rc<Workplace>, id: &str, Then { text, by_another }: Then) -> Result<(), String> {
    const NOT_THERE: [&str; 2] = ["I could not get to its tab", "no he podido llegar a su pestaña"];
    const NOT_ALONE: [&str; 2] = [
        "there was something in its box already, so it is typed there and not sent",
        "ya había algo escrito, así que está puesto ahí y sin enviar",
    ];
    let tongue = place.tongue();
    let trace = match by_another.as_ref().and_then(AskedFor::program) {
        Some(who) => place.asks(who, &text).0,
        None => place.orders(&text, By::Again, Came::now(place.clock)),
    };
    let turn = place.floor.take_for(trace.clone());
    let turn = Rc::new(turn.ok_or_else(|| tongue.pick(NOT_THERE).to_owned())?);
    let cause = |theirs: Cause| Cause {
        asked: by_another.clone().unwrap_or(theirs.asked),
        blind: true,
        ..Cause::default()
    };
    let work = async {
        place.works();
        let name = is_so(place, id, None, |_| true).await.map(|now| now.name);
        let tab = format!("tab {}", quote(&name.unwrap_or_default()));
        runs(place, &turn, cause(Cause::this_line()), tab).await?;
        // Another tab can have the same name, and what is there now may be a question.
        let is_there = |now: &Watched| now.has_keys == Some(true) && now.stands == Stands::Done;
        let there = is_so(place, id, None, is_there).await;
        there.ok_or(tongue.pick(NOT_THERE))?;
        runs(
            place,
            &turn,
            cause(Cause::this_message()),
            format!("type {}", quote(&text)),
        )
        .await?;
        let is_alone = |now: &Watched| now.has_keys == Some(true) && now.holds == Some(true);
        let alone = is_so(place, id, Some(&text), is_alone).await;
        alone.ok_or(tongue.pick(NOT_ALONE))?;
        runs(place, &turn, cause(Cause::this_message()), "press return".into()).await
    };
    let done: Result<(), String> = work.await;
    match &done {
        Ok(()) => trace.ends(End::Done),
        Err(why) => trace.fails(why),
    }
    done
}

async fn runs(place: &Rc<Workplace>, turn: &Rc<Turn>, cause: Cause, line: String) -> Result<(), String> {
    let asked = Asked::once(cause);
    let ended = place.act(turn.clone(), asked.clone(), vec![line]).await;
    asked.is_done();
    let ended = ended.map_err(|refusal| refusal.to_string())?.pop();
    match ended {
        Some(ended) if ended.ran() => Ok(()),
        Some(ended) => Err(ended.how.to_string()),
        None => Err(super::workplace::INTERRUPTED.into()),
    }
}

/// How it stands, once that is so. `None`: it does not become so in time.
async fn is_so(place: &Workplace, id: &str, holds: Option<&str>, is_so: impl Fn(&Watched) -> bool) -> Option<Watched> {
    let until = tokio::time::Instant::now() + SHOWS_WITHIN;
    loop {
        let query = Watch {
            id: id.into(),
            holds: holds.map(str::to_owned),
            ..Watch::default()
        };
        let now = place.client.watch(query).await.and_then(|found| found.watched);
        if let Some(now) = now.filter(&is_so) {
            return Some(now);
        }
        if tokio::time::Instant::now() >= until {
            return None;
        }
        sleep(LOOK).await;
    }
}

/// The name in quotes, without the sign that a program puts before it.
fn called(name: &str, tongue: Tongue) -> String {
    let bare = name.trim_start_matches(|c: char| !c.is_alphanumeric()).trim_end();
    if bare.is_empty() {
        return tongue.pick(["The tab", "La pestaña"]).into();
    }
    let short = match len(bare) > MAX_NAME {
        true => format!("{}…", bare.chars().take(MAX_NAME - 1).collect::<String>()),
        false => bare.into(),
    };
    tongue.quote(&short)
}

fn all_called(names: &[String], tongue: Tongue) -> String {
    let names: Vec<String> = names.iter().map(|name| called(name, tongue)).collect();
    tongue.and(&names)
}

fn begun(name: &str, tongue: Tongue) -> String {
    let name = called(name, tongue);
    tongue.pick([
        format!("I'm watching {name}, and tell you when it is done."),
        format!("Vigilo {name}, y te aviso cuando termine."),
    ])
}

fn no_longer(names: &[String], tongue: Tongue) -> String {
    if names.is_empty() {
        return list(names, tongue);
    }
    let names = all_called(names, tongue);
    tongue.pick([format!("I no longer watch {names}."), format!("Ya no vigilo {names}.")])
}

fn list(names: &[String], tongue: Tongue) -> String {
    if names.is_empty() {
        return tongue.pick(["I'm not watching anything.", "No vigilo nada."]).into();
    }
    let names = all_called(names, tongue);
    tongue.pick([format!("I'm watching {names}."), format!("Vigilo {names}.")])
}

/// `came`: whether it was sent.
fn told_it(name: &str, came: Result<(), String>, tongue: Tongue) -> String {
    let name = called(name, tongue);
    let why = came.as_ref().err().map(|why| in_words(why, tongue));
    tongue.pick(match why {
        None => [
            format!("{name} is done, and I told it what you said."),
            format!("{name} ha terminado, y le he dicho lo que querías."),
        ],
        Some(why) => [
            format!("{name} is done, but I did not tell it the rest: {why}."),
            format!("{name} ha terminado, pero no le he dicho lo demás: {why}."),
        ],
    })
}

fn how_it_stands(name: &str, stands: Stands, tongue: Tongue) -> String {
    let name = called(name, tongue);
    tongue.pick(match stands {
        Stands::Asks => [
            format!("{name} asks you something."),
            format!("{name} te pregunta algo."),
        ],
        Stands::Failed => [
            format!("{name} has stopped with an error."),
            format!("{name} se ha parado con un error."),
        ],
        Stands::Gone => [
            format!("{name} has closed, or I can't read it any more."),
            format!("{name} se ha cerrado, o ya no puedo leerla."),
        ],
        Stands::Done | Stands::Working | Stands::Unclear => {
            [format!("{name} is done."), format!("{name} ha terminado.")]
        }
    })
}

#[cfg(test)]
mod tests;
