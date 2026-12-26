//! Tasks whose words say what to do: "scroll down", "next tab", "open
//! example.com", "type hello". No model plans them. Their lines go past the
//! safety gate like any other.

use std::rc::Rc;
use std::time::Duration;

use dardo_gate::{AskedFor, is_password, sends_with_return, takes_text, who_said_no};
use dardo_instant::{self as phrases, Intent, Situation, by_name, did_not_run, pixel_at, recognize};
use dardo_kernel::{Frame, Platform};
use dardo_language::Texts;
use dardo_lines::apps::how_many_tabs;
use dardo_lines::called::fit;
use dardo_lines::paths::is_path;
use dardo_lines::{Element, Tab, Verb, quote};
use dardo_live::{Ordered, is_named, is_still, one_command, one_named, one_switch};
use dardo_planner::{Ended, How, WHY_BEHIND, lists_names, told_behind, told_unread, why_unread};
use dardo_protocol::brain::{Point, Unread};
use dardo_protocol::{AxPlace, Mode, NotDone};
use tokio::time::timeout;

use super::asked::{Asked, Cause};
use super::floor::Turn;
use super::remembered::theirs;
use super::workplace::{INTERRUPTED, Workplace};

/// Of an error the app shows as one about such a command.
pub const CODE: &str = "instant";

/// How long a text waits to hear what has the keys. A model that looks for its
/// place takes longer than most apps on a busy computer.
const SAYS_WITHIN: Duration = Duration::from_secs(2);
/// How long the app may look for what they named, on the screen and in its closed
/// menus together, and once more at what lies there. A model waits for that when
/// there is none.
const FINDS_WITHIN: Duration = Duration::from_millis(300);
/// How long a text waits for the screen, if it needs it.
const COMES_WITHIN: Duration = Duration::from_secs(15);

/// For a model that reads what came of it.
pub const IS_SO: &str = "nothing to press, the switch stands so already";

pub struct Instant {
    title: String,
    intent: Intent,
    /// Where the user pointed when they said it.
    pointer: Option<Point>,
    overheard: bool,
    /// What they named, when somebody has looked for it.
    named: Option<Named>,
}

/// What goes by the name that they said.
#[derive(Clone)]
enum Named {
    OnScreen(Box<Element>),
    /// In a closed menu, by the way to it.
    InMenu(String),
    /// A switch that stands as they want it.
    IsSo,
}

impl Instant {
    /// `None`: a model has to read it. `overheard`: by a microphone that is
    /// always open.
    pub fn read(title: &str, pointer: Option<Point>, overheard: bool, place: &Workplace) -> Option<Instant> {
        let intent = in_situation(overheard, place, |situation| recognize(title, situation))?;
        Some(Instant {
            title: title.into(),
            intent: meant(intent, place)?,
            pointer,
            overheard,
            named: None,
        })
    }

    /// "Press Save" or "turn off Bluetooth", when the app can say what is on the
    /// screen. Only that tells whether there is such a button.
    pub fn named(title: &str, overheard: bool, place: &Workplace) -> Option<Instant> {
        let sees = place.terms.can("ax.query") && place.terms.can("ax.at") && place.terms.mode() != Mode::Guide;
        let intent = if sees { by_name(title, overheard) } else { None };
        intent.map(|intent| Instant {
            title: title.into(),
            intent,
            pointer: None,
            overheard,
            named: None,
        })
    }

    /// With what they named. `None`: a model has to find it.
    pub async fn found(self, place: &Workplace) -> Option<Instant> {
        let named = Some(self.now_there(place).await?);
        Some(Instant { named, ..self })
    }

    /// What an app asks in front of the user, once everything has stopped: they
    /// said "cancel". `was_busy`: that may have been for what was under way here,
    /// so nothing goes that somebody may have written in. `None`: the app cannot.
    pub fn cancels(words: &str, was_busy: bool, place: &Workplace) -> Option<Instant> {
        let can = place.terms.can("cancel") && place.terms.mode() != Mode::Guide;
        can.then(|| Instant {
            title: words.into(),
            intent: Intent::Cancel { any: !was_busy },
            pointer: None,
            overheard: false,
            named: None,
        })
    }

    /// In the words of the user.
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn is_harmless(&self) -> bool {
        self.intent.is_harmless()
    }

    /// They said to send what was written before, and that is all of it.
    pub fn sends(&self) -> bool {
        self.intent == Intent::Send { may_go_on: false }
    }

    pub fn needs_an_app(&self) -> bool {
        self.intent.needs_an_app()
    }

    /// What its lines are for. `by_another`: who wants them, when the words are not
    /// the user's.
    pub fn cause(&self, by_another: Option<AskedFor>) -> Cause {
        let cause = match (by_another, &self.intent) {
            (Some(asked), _) => Cause {
                asked,
                ..Cause::default()
            },
            (None, Intent::Type(dictation)) if dictation.is_sent => Cause::this_message(),
            (None, Intent::Send { .. }) => Cause::this_message(),
            (None, Intent::Type(_)) => Cause::this_text(),
            // Their words are not the line: the name may be one in another language.
            (None, _) if self.goes_by_name() => Cause::request(self.title.clone()),
            (None, _) => Cause::this_line(),
        };
        Cause {
            blind: !self.intent.needs_the_screen(),
            needs_no_model: true,
            ..cause
        }
    }

    /// Do it in this turn. The answer is what came of it.
    pub async fn run(&self, place: &Rc<Workplace>, turn: Turn) -> Ordered {
        let came = match self.lines(place).await {
            Ok(Some(lines)) if lines.is_empty() => Ordered::Done(IS_SO.into()),
            Ok(Some(lines)) => {
                let asked = Asked::once(self.cause(None));
                let ended = place.act(Rc::new(turn), asked.clone(), lines).await;
                let ended = ended.map_err(|refusal| refusal.to_string());
                let came = self.came(place, &asked, ended).await;
                if let Ordered::Done(_) = came {
                    asked.is_done();
                }
                came
            }
            Ok(None) => Ordered::Unknown {
                why: self.has_no_place(place),
                tried: None,
            },
            Err(why) => Ordered::Failed(why),
        };
        match came {
            // It has stopped what they wanted to stop, and mostly nothing else was
            // there.
            Ordered::Failed(_) if matches!(self.intent, Intent::Cancel { .. }) => Ordered::Nothing,
            came => came,
        }
    }

    /// Its lines, for the screen as it is now. `None`: a model has to find
    /// where a text goes, how it is sent, or what they named. None at all: it is so
    /// already. The error is for the user.
    pub async fn lines(&self, place: &Workplace) -> Result<Option<Vec<String>>, String> {
        let is_about_itself = matches!(self.intent, Intent::Clear | Intent::Report);
        if place.terms.mode() == Mode::Guide && !is_about_itself {
            return Err(self.did_not_run(place, NotDone::GuideMode.as_str()));
        }
        if matches!(self.intent, Intent::Type(_)) && !self.has_a_place(place).await? {
            return Ok(None);
        }
        // Elsewhere a button does it, or other keys.
        let sends = matches!(self.intent, Intent::Send { .. });
        if sends && !keys(place).await.is_some_and(|field| sends_with_return(&field)) {
            return Ok(None);
        }
        let screen = &place.screen;
        if self.intent.needs_the_screen() {
            screen.fresh().await.map_err(|_| unseen(place).to_owned())?;
        }
        let frame = screen.ring.newest();
        let frame = frame.unwrap_or_else(|| Rc::new(Frame::unseen(place.clock.now())));
        let pointer = match self.goes_by_name() {
            true => match self.now_there(place).await {
                None => return Ok(None),
                Some(Named::IsSo) => return Ok(Some(vec![])),
                Some(Named::InMenu(way)) => return Ok(Some(vec![Verb::Choose(way).to_string()])),
                Some(Named::OnScreen(control)) => Some(control.area.center()),
            },
            false => self.pointer.as_ref().and_then(|point| pixel_at(point, &frame)),
        };
        let lines = self.intent.lines(&frame, pointer);
        lines.map(Some).map_err(|error| error.told(place.texts()))
    }

    /// What they named, if it can be pressed now.
    async fn now_there(&self, place: &Workplace) -> Option<Named> {
        let look = async {
            let named = match &self.named {
                Some(named) => named.clone(),
                None => find(&self.intent, place).await?,
            };
            named.is_there(place).await.then_some(named)
        };
        timeout(FINDS_WITHIN, look).await.ok()?
    }

    /// Whether what is typed now lands in a text. Nobody has to see the screen
    /// for that when the app says what has the keys. But a password, and a text
    /// whose place a model has to find, wait for the screen.
    async fn has_a_place(&self, place: &Workplace) -> Result<bool, String> {
        let (app, field) = (place.app(), keys(place).await);
        let takes_it = match &field {
            Some(field) => takes_text(field),
            // Whoever turned to Dardo to say it knows where the caret is.
            None => !self.overheard,
        };
        let is_secret = field.as_ref().is_some_and(is_password);
        let screen = &place.screen;
        let is_open = takes_it && field.is_some() && !is_secret;
        if is_open || screen.is_seen() {
            return Ok(takes_it);
        }
        if !screen.comes(COMES_WITHIN).await {
            let why = unseen(place).to_owned();
            return Err(if is_secret { why } else { self.give_back(place, why) });
        }
        // They may have gone on, and it was not meant for where they are now. What
        // has the keys names its app, as of this moment. The one in front is known
        // by a report only, which may be from before they came there.
        let names_its_app = field.as_ref().is_some_and(|field| !field.app.is_empty());
        let stays = field == keys(place).await && (names_its_app || app == place.app());
        if takes_it && !stays {
            let text = self.give_back(place, place.texts().not_done.went_on.into());
            place.client.says(text);
        }
        Ok(takes_it && stays)
    }

    /// What was dictated and is typed nowhere is not lost: the user gets all of
    /// it, and next to it `why`. The answer is what is left to tell them.
    pub fn give_back(&self, place: &Workplace, why: String) -> String {
        let Intent::Type(dictation) = &self.intent else {
            return why;
        };
        if place.terms.can("draw") {
            place.show_card(&dictation.text);
        } else if !why.contains(&dictation.text) {
            return format!("{why} {}", place.texts().writing.quoted(&dictation.text));
        }
        why
    }

    /// No model could look for the place of the text, or for what they named.
    pub fn has_no_place(&self, place: &Workplace) -> String {
        let says = &place.texts().not_done;
        let why = match self.intent {
            Intent::Button(_) => says.no_button,
            Intent::Switch(..) => says.no_switch,
            _ => says.no_place,
        };
        self.did_not_run(place, why)
    }

    fn did_not_run(&self, place: &Workplace, why: &str) -> String {
        did_not_run(&self.title, why, place.texts())
    }

    /// What came of it, by how its lines `ended`, which ran for what they `asked`.
    pub async fn came(&self, place: &Workplace, asked: &Asked, ended: Result<Vec<Ended>, String>) -> Ordered {
        let texts = place.texts();
        let says = &texts.not_done;
        let failed = |why: &str| Ordered::Failed(self.did_not_run(place, why));
        let lost = |why: &str| Ordered::Failed(self.give_back(place, self.did_not_run(place, why)));
        let unknown = |why: &str, tried| Ordered::Unknown {
            why: self.did_not_run(place, why),
            tried,
        };
        let lines = match ended {
            Ok(lines) if lines.is_empty() => return failed(says.stopped),
            Ok(lines) => lines,
            Err(why) if why == INTERRUPTED => return failed(&why),
            Err(why) => return lost(&why),
        };
        let refused = lines.iter().enumerate().find_map(|(n, line)| match &line.how {
            How::Ran | How::StayedBehind | How::WasOpen | How::Chose(_) | How::InNoPicture | How::WouldAsk => None,
            // What stands there is for a model. A code has its words.
            How::Denied(why) if NotDone::of(why).is_none() => {
                Some(failed(who_said_no(why, &texts.orders.why).unwrap_or(says.denied)))
            }
            How::Answered(_) => Some(failed(says.answered)),
            How::Gone => Some(Ordered::Failed(texts.asks.nothing_paid.into())),
            // It went away while they were asked. Somebody has to look whether the one before it is paid.
            How::Skipped(_) if self.goes_by_name() && asked.was_pressed() => Some(Ordered::Unknown {
                why: texts.payment.paid_or_not.into(),
                tried: Some(self.did(line)),
            }),
            How::Denied(why) | How::Skipped(why) => Some(failed(why)),
            How::Failed(why) => Some(match NotDone::of(why) {
                // Somebody can look what lies there, or whether it came up after all.
                Some(NotDone::OpenNotFound | NotDone::OpenFailed | NotDone::OpenTimeout) if self.opens_a_path() => {
                    unknown(why, Some(self.did(line)))
                }
                // "Abre internet": nobody has an app or a folder of that name.
                Some(NotDone::OpenNotFound) if !lists_names(why) => unknown(why, None),
                // With the names of those that are there, to find the one they mean. A
                // number can mean no other.
                Some(NotDone::OpenNotFound | NotDone::NoTab) if how_many_tabs(why).is_none() => {
                    unknown(why, Some(self.did(line)))
                }
                // It was there when the app told of it, and nothing was pressed.
                Some(NotDone::NoCommand | NotDone::ElementDisabled | NotDone::StaleTarget) if self.goes_by_name() => {
                    unknown(why, None)
                }
                // Somebody has to look at what is there now.
                Some(NotDone::NotClosed | NotDone::AsksFirst) => unknown(why, Some(self.did(line))),
                Some(NotDone::Compacting) => waits(Unread::Compacting, texts),
                Some(NotDone::Asking) => waits(Unread::Asking, texts),
                // A text is in the first line, and Return may come after it.
                _ if n == 0 => lost(why),
                _ => failed(why),
            }),
        });
        if let Some(refused) = refused {
            return refused;
        }
        if let Some(unread) = place.client.unread().await {
            return waits(unread, texts);
        }
        if lines.iter().any(|line| line.how == How::StayedBehind) {
            return Ordered::Waits {
                why: WHY_BEHIND,
                told: told_behind(texts, place.windows(), place.knows_behind.replace(true)),
            };
        }
        let ran: Vec<String> = lines.iter().map(|line| self.did(line)).collect();
        Ordered::Done(ran.join(", "))
    }

    fn goes_by_name(&self) -> bool {
        matches!(self.intent, Intent::Button(_) | Intent::Switch(..))
    }

    fn opens_a_path(&self) -> bool {
        matches!(&self.intent, Intent::Open(name) if is_path(name))
    }

    /// A line and what came of it, for a model. None knows the one that cancels.
    fn did(&self, line: &Ended) -> String {
        match self.intent {
            Intent::Cancel { .. } => format!("cancel what an app asks in front of them ({})", line.how),
            _ => line.to_string(),
        }
    }
}

/// Nobody must believe that it was sent.
fn waits(unread: Unread, texts: &Texts) -> Ordered {
    Ordered::Waits {
        why: why_unread(unread),
        told: told_unread(unread, texts),
    }
}

/// The line that a request begins with and that needs no model, when the rest
/// needs one: it opens an app that is there, or goes to what is open. The app may
/// be slow to say so, and then the model writes that line like the others.
pub async fn first_step(words: &str, overheard: bool, place: &Workplace) -> Option<String> {
    if place.terms.mode() != Mode::Drive || !place.terms.can("ax.app") {
        return None;
    }
    let step = in_situation(overheard, place, |situation| phrases::first_step(words, situation))?;
    let step = meant(step, place)?;
    let is_open = |name: &str| place.config.open.list().iter().any(|there| fit(name, there).is_some());
    match step {
        Intent::Open(name) if place.client.has_app(&name).await => Some(format!("open {}", quote(&name))),
        Intent::Tab(Tab::Named(name)) if is_open(&name) => Some(format!("tab {}", quote(&name))),
        _ => None,
    }
}

/// "The terminal" is the one that they said is theirs. `None`: a model has to read
/// which that is.
fn meant(intent: Intent, place: &Workplace) -> Option<Intent> {
    match intent {
        Intent::Open(name) => theirs(name, &place.config).map(Intent::Open),
        intent => Some(intent),
    }
}

/// The tab of the terminal that they go to who say nothing but its number, when
/// they want that.
pub fn tab_alone(words: &str, place: &Workplace) -> Option<u8> {
    let counts = place.terms.platform == Platform::Macos && place.config.shortcuts.numbers();
    counts
        .then(|| phrases::tab_alone(words, place.tongue().other()))
        .flatten()
}

/// `overheard`: by a microphone that is always open.
fn in_situation<T>(overheard: bool, place: &Workplace, read: impl FnOnce(&Situation) -> T) -> T {
    let app = place.app();
    let (open, apps) = (place.config.open.list(), place.config.apps.list());
    read(&Situation {
        platform: place.terms.platform,
        app: app.as_deref(),
        now: place.clock.now(),
        last: place.client.last.borrow().clone(),
        overheard,
        speaks: place.tongue().other(),
        numbers: place.config.shortcuts.numbers(),
        open: &open,
        apps: &apps,
    })
}

/// The one thing that is called so: a control on the screen, or else a command of
/// a closed menu, when nothing on the screen has that name.
async fn find(intent: &Intent, place: &Workplace) -> Option<Named> {
    // Before the first picture the app lists nothing, and yet there may be one.
    if !place.screen.is_seen() {
        return None;
    }
    let on_screen = |control: &Element| Named::OnScreen(control.clone().into());
    let elements = place.client.in_front(FINDS_WITHIN).await?;
    let names = match intent {
        Intent::Button(names) => names,
        Intent::Switch(names, on) => {
            let switch = one_switch(names, &elements)?;
            let is_so = switch.is_on() == Some(*on);
            return Some(if is_so { Named::IsSo } else { on_screen(switch) });
        }
        _ => return None,
    };
    if let Some(control) = one_named(names, &elements) {
        return Some(on_screen(control));
    }
    if is_named(names, &elements) || !place.terms.can("ax.menus") {
        return None;
    }
    let commands = place.client.commands(FINDS_WITHIN).await?;
    one_command(names, &commands).map(|command| Named::InMenu(command.way()))
}

impl Named {
    /// Whether a click in the middle of it presses it, and nothing that is over it
    /// or came in its place. A command is looked up again by whoever chooses it.
    async fn is_there(&self, place: &Workplace) -> bool {
        let Named::OnScreen(control) = self else { return true };
        let (x, y) = control.area.center();
        let Some(frame) = place.screen.ring.newest() else {
            return false;
        };
        let frame_seq = frame.seq as u32;
        let there = place.client.under(AxPlace { x, y, frame_seq }).await;
        there.is_some_and(|there| is_still(control, &there))
    }
}

/// What has the keys, of an app that can tell.
async fn keys(place: &Workplace) -> Option<Element> {
    match place.terms.can("ax.focus") {
        true => place.client.focused(place.clock, SAYS_WITHIN).await,
        false => None,
    }
}

/// For the user. Why no picture comes nobody knows, unless the app said that it sends none: a
/// Mac that is busy is only one of the reasons.
fn unseen(place: &Workplace) -> &'static str {
    let says = &place.texts().not_done;
    match place.screen.hold.is_on() {
        true => says.held,
        false => says.no_picture,
    }
}

#[cfg(test)]
mod tests {
    use dardo_data::By;
    use dardo_instant::Last;
    use dardo_kernel::Config;
    use dardo_kernel::testing::ScriptedModel;
    use dardo_language::{ENGLISH, Written};
    use dardo_lines::testing::line;
    use dardo_protocol::Origin;
    use dardo_text::tongue::Tongue;
    use serde_json::{Value, json};
    use tokio::task::JoinHandle;
    use tokio::time::sleep;

    use super::*;
    use crate::session::board::Ending;
    use crate::session::planning::Wanted;
    use crate::session::testing::{World, judged, judged_by_words, named};
    use crate::session::trace::Came;

    /// A session whose model must not be asked: it has no key.
    fn world(asked: Value) -> World {
        let config = Config {
            provider: "openai:x".into(),
            ..judged()
        };
        World::with(asked, ScriptedModel::new([""; 0]), config)
    }

    async fn ask(world: &World, wanted: Wanted) {
        world.session.planning.start(wanted).unwrap().work.await.unwrap();
        // Let the app do the last of it, and read what comes after.
        sleep(Duration::from_millis(50)).await;
    }

    /// As a session takes it.
    fn wants(world: &World, words: &str) -> Wanted {
        let came = Came::now(world.place.clock);
        Wanted {
            trace: world.place.orders(words, By::Typed, came),
            ..Wanted::new(words, Origin::User)
        }
    }

    async fn say(world: &World, words: &str) {
        ask(world, wants(world, words)).await;
    }

    /// They said it, and it may take a while.
    fn begin(world: &World, words: &str) -> JoinHandle<()> {
        world.session.planning.start(wants(world, words)).unwrap().work
    }

    /// The app says that this one is.
    fn in_front(world: &World, app: &str) {
        let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": app});
        let state = serde_json::from_value(state).unwrap();
        world.place.client.reported.update(0.0, state);
    }

    async fn point_and_say(world: &World, words: &str, x: f64, y: f64) {
        let pointer = Some(Point { x, y });
        ask(
            world,
            Wanted {
                pointer,
                ..wants(world, words)
            },
        )
        .await;
    }

    fn last_note(world: &World) -> Value {
        world.app.heard("task.updated").last().unwrap()["notes"][0].clone()
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn no_model_hears_of_it() {
        let world = world(json!({}));
        say(&world, "Scroll down.").await;
        assert_eq!(world.app.lines(), ["scroll 64 48 0 120"], "for apps that know no pages");
        assert_eq!(world.app.labels(), ["Working", "Listening"]);
        assert_eq!(world.app.values("task.updated", "state"), ["active", "done"]);
        assert_eq!(last_note(&world), "instant: scroll 64 48 down (ok)");
        assert!(world.app.heard("error").is_empty() && !world.place.floor.is_busy());
    }

    /// The app shows the notes of a task, and keeps them.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn no_note_says_what_was_typed() {
        let world = world(json!({}));
        say(&world, "Type hunter2").await;
        assert_eq!(world.app.lines(), ["type \"hunter2\""]);
        assert_eq!(last_note(&world), "instant: type [redacted]");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_is_there_is_gone_to_by_its_name_alone() {
        let world = world(json!({"mode": "drive"}));
        world
            .place
            .config
            .open
            .set(vec!["✳ Sea-bird".into(), "Invoices – Notes".into()]);
        world.place.config.apps.set(vec!["Safari".into()]);
        let orders = [
            ("Vete a Seabird.", "tab \"Seabird\""),
            ("Go to Invoices.", "tab \"Invoices\""),
            ("Vete a Safari.", "open \"Safari\""),
        ];
        for (words, _) in orders {
            say(&world, words).await;
        }
        assert_eq!(world.app.lines(), orders.map(|(_, line)| line));
        assert!(world.app.heard("error").is_empty());
        // Whom they write to is in such a name.
        assert_eq!(last_note(&world), "instant: open \"Safari\" (ok)");
    }

    /// They saw the same windows as before, and thought that it cannot do it.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_goes_to_an_app_in_background_hears_why_they_do_not_see_it() {
        for (words, shown, why, after) in [
            (
                "Go to Safari.",
                None,
                "turn “Work behind my windows” off",
                "It is open.",
            ),
            (
                "Vete a Safari.",
                None,
                "desactiva «Trabajar detrás de mis ventanas»",
                "Está abierto.",
            ),
            // The switch is in their menu, and that is in English.
            (
                "Vete a Safari.",
                Some(Written::ENGLISH),
                "desactiva «Work behind my windows»",
                "Está abierto.",
            ),
        ] {
            let world = world(json!({"mode": "background", "platform": "macos"}));
            *world.place.config.shown.lock() = shown;
            world.place.config.apps.set(vec!["Safari".into()]);
            world.app.stays_behind.set(true);
            say(&world, words).await;
            assert_eq!(world.app.lines(), ["open \"Safari\""]);
            assert!(world.app.values("say", "text")[0].contains(why));
            // Once is enough.
            say(&world, words).await;
            assert_eq!(world.app.values("say", "text")[1..], [after]);
            assert!(world.app.heard("error").is_empty());
            // It was in front already.
            world.app.stays_behind.set(false);
            say(&world, words).await;
            assert_eq!(world.app.heard("say").len(), 2);
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn more_is_of_what_was_done_last_whoever_did_it() {
        for (did, more, line) in [
            ("scroll 10 20 0 -300\ndone \"up\"\n", "again", "scroll 64 48 0 -300"),
            ("press volumeup\ndone \"louder\"\n", "un poco más", "press volumeup"),
            (
                "press volumeup\nsay \"louder\"\ndone \"\"\n",
                "baja",
                "press volumedown+volumedown",
            ),
        ] {
            let (world, model) = World::planning(json!({}), [did]);
            say(&world, "do what I showed you").await;
            say(&world, more).await;
            assert_eq!(world.app.lines().last().unwrap(), line, "{more}");
            assert_eq!(model.sent.borrow().len(), 1, "{more}");
        }
        // Now it is about the click, and what that means is for the model.
        let lines = ["press volumeup\nclick 10 20\ndone \"done\"\n", "done \"done\"\n"];
        let (world, model) = World::planning(json!({}), lines);
        say(&world, "do what I showed you").await;
        say(&world, "again").await;
        assert_eq!(model.sent.borrow().len(), 2);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_was_shown_goes_when_they_say_so() {
        for mode in ["drive", "guide"] {
            let answers = ["answer \"It is Tuesday.\"\ndone \"\"\n"];
            let asked = json!({"mode": mode, "modes": ["drive", "guide"], "capabilities": ["draw"]});
            let (world, model) = World::planning(asked, answers);
            say(&world, "what day is it?").await;
            say(&world, "close it").await;
            assert_eq!(world.app.lines().last().unwrap(), "clear", "{mode}");
            assert_eq!(model.sent.borrow().len(), 1);
        }
        // Now "it" is the app.
        let lines = ["press cmd+l\nsay \"Here it is\"\ndone \"\"\n", "done \"\"\n"];
        let (world, model) = World::planning(json!({}), lines);
        say(&world, "go to the address").await;
        say(&world, "close it").await;
        assert_eq!(model.sent.borrow().len(), 2);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_shortcut_is_the_one_of_the_app_in_use() {
        for (asked, front, keys) in [
            (json!({}), "Google Chrome", "press cmd+t"),
            (json!({"target_app": "Safari"}), "Notes", "press cmd+t"),
        ] {
            let world = world(asked);
            in_front(&world, front);
            say(&world, "new tab").await;
            assert_eq!(world.app.lines(), [keys], "{front}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_click_lands_where_the_user_points() {
        let world = world(json!({}));
        let shown = |seq: u32| serde_json::from_value(json!({"seq": seq, "region": [1000, 0, 256, 192]})).unwrap();
        world.place.screen.describe(shown(1));
        point_and_say(&world, "click", 1100.0, 40.0).await;
        assert_eq!(world.app.lines(), ["click 50 20"]);
        // On another screen, or nobody knows where.
        world.place.screen.describe(shown(2));
        point_and_say(&world, "click", 10.0, 40.0).await;
        say(&world, "double click").await;
        assert_eq!(world.app.lines().len(), 1);
        assert_eq!(world.app.values("error", "code"), ["instant", "instant"]);
        assert!(world.app.values("error", "message")[0].starts_with("Point at what to click"));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn says_why_nothing_happened() {
        for (mode, fails, why) in [
            ("dry-run", Some("open_not_found"), "no app, folder or file by that name"),
            (
                "guide",
                None,
                "Guide mode never acts; switch to Background or Drive to run it",
            ),
        ] {
            let world = world(json!({ "mode": mode }));
            world.app.fails.borrow_mut().extend(fails);
            say(&world, "open Nowhere").await;
            let message = format!("“open Nowhere” did not run: {why}");
            assert_eq!(world.app.heard("error"), [json!({"code": CODE, "message": message})]);
            assert_eq!(world.app.values("task.updated", "state"), ["active", "stopped"]);
            assert_eq!(last_note(&world), message);
        }
    }

    /// Some words are of no language, or of both.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn says_it_in_the_language_that_they_talk() {
        let world = world(json!({"mode": "drive"}));
        for says in ["next song", "Abre Nowhere", "next song", "open Nowhere"] {
            world.app.fails.borrow_mut().extend(["open_failed"]);
            say(&world, says).await;
        }
        let told = [
            "“next song” did not run: it did not open",
            "«Abre Nowhere» no ha funcionado: no se ha abierto",
            "«next song» no ha funcionado: no se ha abierto",
            "“open Nowhere” did not run: it did not open",
        ];
        assert_eq!(world.app.values("error", "message"), told);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_name_that_nobody_has_is_for_the_model() {
        let internet = ("Abre internet.", "open \"internet\"", "open_not_found");
        let app = (
            "Abre Paint.",
            "open \"Paint\"",
            "open_not_found: but this computer has \"Paint 2026\"",
        );
        let tab = ("Tap de Audio.", "tab \"Audio\"", "no_tab: Mail: \"Audios\"");
        let opens = "open \"~/notes/plan.pdf\"";
        let file = (
            "Abre ~/notes/plan.pdf",
            opens,
            "open_not_found: nothing lies at that path",
        );
        let late = (
            "Abre ~/notes/plan.pdf",
            opens,
            "open_timeout: nothing of it has come up yet",
        );
        let names = [internet, app, tab, file, late].into_iter();
        for ((said, line, why), is_kept_running) in names.flat_map(|name| [(name, true), (name, false)]) {
            let turn_by_turn = ["open Safari\ndone \"there it is\"\n"];
            let (world, planner) = World::planning(json!({"mode": "drive"}), turn_by_turn);
            let at_once = ScriptedModel::new(["open \"Safari\"\nDONE there it is"]);
            world.services.kept.replace(is_kept_running.then(|| at_once.clone()));
            world.app.fails.borrow_mut().extend([why]);
            say(&world, said).await;
            assert_eq!(world.app.lines()[..2], [line, "open \"Safari\""]);
            let told = if is_kept_running {
                at_once.prompt(0)
            } else {
                planner.prompt(0)
            };
            assert_eq!(
                told.contains(&format!("{line} (error: {why})")),
                said != internet.0,
                "{told}"
            );
            assert_eq!(world.app.values("task.updated", "state"), ["active", "done"]);
            assert_eq!(last_note(&world), "there it is");
            assert!(world.app.heard("error").is_empty());
            // Another failure says nothing about the words.
            world.app.fails.borrow_mut().extend(["app_not_ready"]);
            say(&world, "Abre Safari.").await;
            assert_eq!(world.app.values("error", "code"), [CODE]);
            let asked = [at_once.turns(), planner.turns()];
            assert_eq!(asked, if is_kept_running { [1, 0] } else { [0, 1] });
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_number_that_no_tab_has_is_told_without_a_model() {
        let (world, planner) = World::planning(json!({"mode": "drive"}), [""; 0]);
        world.app.fails.borrow_mut().push_back("no_tab: Terminal has 3 tabs");
        say(&world, "Cuatro").await;
        assert_eq!(world.app.lines(), ["tab 4"]);
        assert_eq!(
            world.app.values("error", "message"),
            ["“Cuatro” did not run: there are only 3 tabs"]
        );
        assert_eq!(planner.turns(), 0);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_goes_where_the_caret_is_and_else_a_model_finds_its_place() {
        let can_tell = json!({"mode": "drive", "capabilities": ["ax.focus"]});
        let cannot = json!({"mode": "drive"});
        let typed = &["type \"llego tarde\""][..];
        let placed = &["click 10 20", "type \"llego tarde\"", "done \"typed\""][..];
        let mut page = named("AXWebArea", "message body");
        page["takes_text"] = json!(true);
        for (asked, focused, lines) in [
            (&can_tell, Some(named("AXTextArea", "Note")), typed),
            (&can_tell, Some(named("AXButton", "Note")), placed),
            (&can_tell, Some(named("AXWindow", "Settings")), placed),
            // A mail is written in a page.
            (&can_tell, Some(page), typed),
            // Nobody knows. The user turned to Dardo to say it.
            (&can_tell, None, typed),
            (&cannot, Some(named("AXButton", "Note")), typed),
        ] {
            let by_a_model = ScriptedModel::new(["click 10 20\ntype \"llego tarde\"\ndone \"typed\"\n"]);
            let world = World::with(asked.clone(), by_a_model, judged_by_words());
            world.app.focused.replace(focused.clone());
            world.app.clicked.replace(Some(named("AXTextArea", "Note")));
            say(&world, "Escribe llego tarde.").await;
            assert_eq!(world.app.lines(), lines, "{focused:?}");
            assert_eq!(world.app.values("task.updated", "state"), ["active", "done"]);
        }
        // Without a model nobody can look for it.
        let world = world(can_tell);
        world.app.focused.replace(Some(named("AXButton", "Send")));
        say(&world, "Escribe llego tarde.").await;
        assert!(world.app.lines().is_empty());
        assert!(
            world.app.values("error", "message")[0]
                .ends_with("no ha funcionado: haz clic donde va el texto y dilo otra vez")
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_is_sent_only_when_it_is_there() {
        for (fails, lines, note) in [
            (
                None,
                &["type \"llego tarde\"", "press return"][..],
                "instant: type [redacted]",
            ),
            (
                Some("app_not_ready"),
                &["type \"llego tarde\""],
                "«Escribe llego tarde y envíalo.» no ha funcionado: app not ready",
            ),
        ] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
            let world = World::with(asked, ScriptedModel::new([""; 0]), judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            world.app.says_yes.set(true);
            world.app.fails.borrow_mut().extend(fails);
            say(&world, "Escribe llego tarde y envíalo.").await;
            assert_eq!(world.app.lines(), lines);
            assert_eq!(last_note(&world), note);
        }
    }

    /// Nobody hears that it was sent. A Return on its own may begin a new line.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_has_a_text_sent_hears_when_it_was_not() {
        for (says, sends, note) in [
            (
                "Escribe llego tarde y envíalo.",
                json!([null, true]),
                "«Escribe llego tarde y envíalo.» no ha funcionado: el texto sigue en su campo",
            ),
            (
                "Pulsa enter.",
                json!([null]),
                "instant: press return on \"Message\" (ok)",
            ),
            (
                "Envíalo.",
                json!([true]),
                "«Envíalo.» no ha funcionado: el texto sigue en su campo",
            ),
        ] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
            let world = World::with(asked, ScriptedModel::new([""; 0]), judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            world.app.stays_unsent.set(true);
            let wrote = Last::of(&line("type \"llego tarde\""), world.place.clock.now());
            world.place.client.last.replace(wrote);
            say(&world, says).await;
            let told: Vec<Value> = world
                .app
                .heard("computer.commands")
                .iter()
                .map(|data| data["cmds"][0]["sends"].clone())
                .collect();
            assert_eq!(json!(told), sends, "{says}");
            assert_eq!(last_note(&world), note);
        }
    }

    /// Claude Code keeps it while it answers, and no key hurries that while it
    /// compacts.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_has_a_text_sent_hears_that_it_waits_in_a_queue() {
        let both = [Tongue::SPANISH, Tongue::ENGLISH].map(Tongue::texts);
        let waits = |unread| both.map(|texts| told_unread(unread, texts));
        let [queued, busy] = waits(Unread::Queued);
        let [compacting, _] = waits(Unread::Compacting);
        let [asking, _] = waits(Unread::Asking);
        for (says, unread, refused, told) in [
            ("Envíalo.", Some(Unread::Queued), None, Some(queued)),
            ("Send it.", Some(Unread::Queued), None, Some(busy)),
            ("Y envía.", Some(Unread::Compacting), None, Some(compacting)),
            ("Y envía.", None, Some("compacting"), Some(compacting)),
            ("Pulsa intro.", Some(Unread::Asking), None, Some(asking)),
            ("Pulsa intro.", None, Some("asking"), Some(asking)),
            (
                "Escribe llego tarde y envíalo.",
                Some(Unread::Queued),
                None,
                Some(queued),
            ),
            ("Envíalo.", None, None, None),
        ] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
            let world = World::with(asked, ScriptedModel::new([""; 0]), judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            world.app.unread.set(unread);
            world.app.fails.borrow_mut().extend(refused);
            let wrote = Last::of(&line("type \"llego tarde\""), world.place.clock.now());
            world.place.client.last.replace(wrote);
            say(&world, says).await;
            let said: Vec<&str> = told.into_iter().collect();
            assert_eq!(world.app.values("say", "text"), said, "{says}");
            assert!(world.app.heard("error").is_empty(), "{says}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn they_hear_of_what_waited_once_it_was_read() {
        for (says, unread, tongue) in [
            ("Envíalo.", Unread::Queued, Tongue::SPANISH),
            ("Send it.", Unread::Compacting, Tongue::ENGLISH),
        ] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
            let world = World::with(asked, ScriptedModel::new([""; 0]), judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            world.app.unread.set(Some(unread));
            let wrote = Last::of(&line("type \"llego tarde\""), world.place.clock.now());
            world.place.client.last.replace(wrote);
            say(&world, says).await;
            sleep(Duration::from_secs(240)).await;
            let texts = tongue.texts();
            let waits = told_unread(unread, texts);
            assert_eq!(world.app.values("say", "text"), [waits], "{says}");
            world.app.unread.set(None);
            sleep(Duration::from_secs(240)).await;
            assert_eq!(world.app.values("say", "text"), [waits, texts.meanwhile.gone], "{says}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn send_it_needs_no_model_where_return_sends() {
        for (field, sent) in [("Message", "press return"), ("Description", "press cmd+return")] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.focus"]});
            let by_a_model = ScriptedModel::new(["press cmd+return\ndone \"sent\"\n"]);
            let world = World::with(asked, by_a_model, judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", field)));
            say(&world, "Escribe llego tarde.").await;
            say(&world, "Envíalo.").await;
            assert_eq!(world.app.lines()[..2], ["type \"llego tarde\"", sent], "{field}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_safety_gate_asks_the_user_when_the_words_are_not_theirs() {
        let world = world(json!({"mode": "background", "target_app": "Notes"}));
        world.services.decider.score.set(4.0);
        say(&world, "press enter").await;
        assert_eq!(world.app.lines(), ["press return"]);
        assert!(world.app.heard("confirm.request").is_empty());
        let started = world.session.planning.start(Wanted::new("press enter", Origin::Model));
        sleep(Duration::from_secs(1)).await;
        let question = &world.app.heard("confirm.request")[0];
        let no = json!({"confirm_id": question["confirm_id"], "approved": false});
        world.say("confirm.reply", no).await;
        started.unwrap().work.await.unwrap();
        sleep(Duration::from_millis(1)).await;
        assert_eq!(world.app.lines().len(), 1);
        let message = &world.app.values("error", "message")[0];
        assert!(message.ends_with("did not run: you said no"), "{message}");
    }

    /// Right after their own "No" they read that the safety gate had stopped it.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_says_no_or_nothing_to_an_order_reads_that_they_did() {
        for (answers, why) in [(true, "dijiste que no"), (false, "te preguntó, y no respondiste")] {
            let asks = json!({"mode": "drive", "capabilities": ["ax.focus"], "sends": false});
            let world = World::with(asks, nobody(), judged_by_words());
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            let wrote = Last::of(&line("type \"llego tarde\""), world.place.clock.now());
            world.place.client.last.replace(wrote);
            let sends = begin(&world, "Envíalo.");
            sleep(Duration::from_secs(1)).await;
            let question = &world.app.heard("confirm.request")[0];
            if answers {
                let no = json!({"confirm_id": question["confirm_id"], "approved": false});
                world.say("confirm.reply", no).await;
            }
            sends.await.unwrap();
            sleep(Duration::from_millis(50)).await;
            assert!(world.app.lines().is_empty());
            let told = format!("«Envíalo.» no ha funcionado: {why}");
            assert_eq!(world.app.values("error", "message"), [told]);
        }
        let world = world(json!({"mode": "drive"}));
        let order = Instant::read("press enter", None, false, &world.place).unwrap();
        for (why, told) in [
            ("sends: return (stopped by the user)", "you stopped it"),
            // Nobody was asked.
            ("dangerous shell text", "blocked by the safety gate"),
        ] {
            let ended = Ended {
                line: "press return".into(),
                on: None,
                how: How::Denied(why.into()),
                posted: None,
            };
            let came = order.came(&world.place, &Asked::default(), Ok(vec![ended])).await;
            let told = format!("“press enter” did not run: {told}");
            assert_eq!(came, Ordered::Failed(told));
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn waits_for_a_screen_that_nobody_hides() {
        let world = world(json!({}));
        world.place.screen.held(Some("a password field".into())).unwrap();
        say(&world, "scroll down").await;
        world.place.screen.held(None).unwrap();
        world.place.screen.hold.stopped(9999.0);
        say(&world, "scroll down").await;
        assert_eq!(
            world.app.values("error", "message"),
            [
                "Nothing was done: the app has stopped sending the screen.",
                "No picture of the screen came, so I could not do that.",
            ]
        );
        assert!(world.app.lines().is_empty());
    }

    /// A session in which what is typed goes past the gate by its words alone,
    /// with an app that says what has the keys.
    fn writing(focused: Option<Value>, model: Rc<ScriptedModel>) -> World {
        let asked = json!({"mode": "drive", "capabilities": ["ax.focus", "draw"]});
        let world = World::with(asked, model, judged_by_words());
        world.app.focused.replace(focused);
        world
    }

    fn nobody() -> Rc<ScriptedModel> {
        ScriptedModel::new([""; 0])
    }

    const HIDDEN: &str = "what has the keys could not be checked";

    fn hide(world: &World) {
        world.place.screen.held(Some(HIDDEN.into())).unwrap();
    }

    fn show(world: &World) {
        world.place.screen.held(None).unwrap();
        world.app.show_screen();
    }

    /// The Mac was so busy that the app could not check what has the keys in
    /// time, and what the user dictated was gone.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nobody_has_to_see_the_screen_to_type_where_the_caret_is() {
        for is_stopped in [true, false] {
            let world = writing(Some(named("AXTextArea", "Message")), nobody());
            match is_stopped {
                true => world.place.screen.hold.stopped(9999.0),
                false => hide(&world),
            }
            let began = tokio::time::Instant::now();
            say(&world, "Escribe llego tarde.").await;
            assert_eq!(world.app.lines(), ["type \"llego tarde\""]);
            assert!(began.elapsed() < Duration::from_millis(100), "{:?}", began.elapsed());
            assert!(world.app.heard("error").is_empty());
        }
        let world = world(json!({"mode": "drive"}));
        hide(&world);
        for (words, line) in [
            ("open Notes", "open \"Notes\""),
            ("next song", "press nexttrack"),
            // It gets them out of what asks for a password.
            ("escape", "press escape"),
        ] {
            say(&world, words).await;
            assert_eq!(world.app.lines().last().unwrap(), line);
        }
        say(&world, "scroll down").await;
        assert_eq!(world.app.lines().len(), 3, "nobody sees what it does");
    }

    /// "Open Notes" is the first thing they try, and "report this" the way to tell us.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_needs_no_picture_does_not_wait_for_the_first_one() {
        let unseen = || {
            let world = World::unseen(json!({"mode": "drive", "capabilities": ["ax.focus"]}));
            world.app.focused.replace(Some(named("AXTextArea", "Message")));
            // Something that did not work is in front of them.
            world.place.client.did(Last::stays(world.place.clock.now()));
            world
        };
        for (words, line) in [
            ("open Notes", "open \"Notes\""),
            ("next song", "press nexttrack"),
            ("Escribe llego tarde.", "type \"llego tarde\""),
            ("report this", "report"),
        ] {
            let (world, began) = (unseen(), tokio::time::Instant::now());
            say(&world, words).await;
            assert_eq!(world.app.lines(), [line]);
            assert!(began.elapsed() < Duration::from_millis(100), "{:?}", began.elapsed());
            let told = &world.app.heard("computer.commands")[0]["cmds"][0];
            assert_eq!(told["frame_seq"], Value::Null, "it is about no picture");
            assert!(world.app.heard("error").is_empty());
        }
        let world = unseen();
        say(&world, "scroll down").await;
        assert!(world.app.lines().is_empty());
        assert_eq!(world.app.values("error", "message"), [ENGLISH.not_done.no_picture]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_waits_for_an_app_that_is_slow_to_say_what_has_the_keys() {
        let by_a_model = ScriptedModel::new(["click 10 20\ntype \"llego tarde\"\ndone \"typed\"\n"]);
        let world = writing(Some(named("AXButton", "Send")), by_a_model.clone());
        world.app.tells_in.set(Duration::from_millis(1900));
        say(&world, "Escribe llego tarde.").await;
        assert_eq!(by_a_model.turns(), 1, "it is no text, and that was heard");
        world.app.focused.replace(Some(named("AXTextArea", "Message")));
        say(&world, "Escribe ya voy.").await;
        assert_eq!(world.app.lines().last().unwrap(), "type \"ya voy\"");
        assert_eq!(by_a_model.turns(), 1);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_that_needs_the_screen_waits_until_it_is_back() {
        let unknown = || writing(None, nobody());
        let secret = || {
            let world = writing(Some(named("AXSecureTextField", "Password")), nobody());
            world.app.says_yes.set(true);
            world
        };
        for world in [unknown(), secret()] {
            hide(&world);
            let typed = begin(&world, "Escribe llego tarde.");
            sleep(Duration::from_secs(12)).await;
            assert!(world.app.lines().is_empty() && world.app.heard("error").is_empty());
            show(&world);
            typed.await.unwrap();
            assert_eq!(world.app.lines(), ["type \"llego tarde\""]);
        }
        let world = World::unseen(json!({"mode": "drive", "capabilities": ["ax.focus"]}));
        let typed = begin(&world, "Escribe llego tarde.");
        sleep(Duration::from_secs(12)).await;
        assert!(world.app.lines().is_empty(), "the app has just begun");
        world.app.show_screen();
        typed.await.unwrap();
        assert_eq!(world.app.lines(), ["type \"llego tarde\""]);
    }

    /// The app says it, or the gate, or the planner: with what a model is to do then.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_has_a_password_copied_reads_that_only_they_can_do_it() {
        let why = "only_theirs: leave it there";
        for (says, told) in [
            (
                "Copia esto.",
                "«Copia esto.» no ha funcionado: eso solo lo puedes hacer tú",
            ),
            ("Copy this.", "“Copy this.” did not run: only you can do that"),
        ] {
            let world = writing(Some(named("AXSecureTextField", "Password")), nobody());
            world.app.fails.borrow_mut().extend([why]);
            say(&world, says).await;
            assert_eq!(world.app.values("error", "message"), [told]);
            let order = Instant::read(says, None, false, &world.place).unwrap();
            for how in [How::Denied(why.into()), How::Skipped(format!("refused: {why}"))] {
                let ended = Ended {
                    line: "press cmd+c".into(),
                    on: None,
                    how,
                    posted: None,
                };
                let came = order.came(&world.place, &Asked::default(), Ok(vec![ended])).await;
                assert!(matches!(&came, Ordered::Failed(why) if why == told), "{came:?}");
            }
        }
    }

    /// The app says when it is asked what has the keys, and twice a second only which app is in front.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_stays_in_their_field_went_nowhere_when_a_report_comes_late() {
        for (goes_to, is_typed) in [("org.example.chat", true), ("org.example.mail", false)] {
            let world = World::unseen(json!({"mode": "drive", "capabilities": ["ax.focus", "draw"]}));
            world.app.says_yes.set(true);
            let writes_in = |app: &str| {
                // Of all fields that are known, only this one waits for the screen.
                let mut field = named("AXSecureTextField", "Password");
                field["app"] = json!(app);
                world.app.focused.replace(Some(field));
            };
            writes_in("org.example.chat");
            let typed = begin(&world, "Escribe llego tarde.");
            sleep(Duration::from_secs(1)).await;
            in_front(&world, "Chat");
            writes_in(goes_to);
            world.app.show_screen();
            typed.await.unwrap();
            let typed = world.app.lines().contains(&"type \"llego tarde\"".into());
            assert_eq!(typed, is_typed, "{goes_to}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_that_came_too_late_is_shown_to_whoever_said_it() {
        // They are somewhere else by now, and a model has to find the place.
        let by_a_model = ScriptedModel::new(["click 10 20\ntype \"llego tarde\"\ndone \"typed\"\n"]);
        let world = writing(None, by_a_model.clone());
        hide(&world);
        let typed = begin(&world, "Escribe llego tarde.");
        sleep(Duration::from_secs(3)).await;
        world.app.focused.replace(Some(named("AXTextArea", "Another message")));
        show(&world);
        typed.await.unwrap();
        assert_eq!(world.app.lines()[..2], ["answer \"llego tarde\"", "click 10 20"]);
        let says = &Tongue::SPANISH.texts().not_done;
        assert_eq!(world.app.values("say", "text")[0], says.went_on);
        assert_eq!(by_a_model.turns(), 1);

        // The screen does not come back.
        let password = Some(named("AXSecureTextField", "Password"));
        for (focused, shown) in [(None, &["answer \"llego tarde\""][..]), (password, &[])] {
            let world = writing(focused, nobody());
            hide(&world);
            say(&world, "Escribe llego tarde.").await;
            assert_eq!(world.app.lines(), shown);
            assert_eq!(world.app.values("error", "message"), [says.held]);
        }
        let world = World::unseen(json!({"mode": "drive", "capabilities": ["draw"]}));
        say(&world, "Escribe llego tarde.").await;
        assert_eq!(world.app.values("error", "message"), [says.no_picture]);
        assert_eq!(world.app.lines(), ["answer \"llego tarde\""]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_text_that_an_app_did_not_take_is_shown_too() {
        let world = writing(Some(named("AXTextArea", "Message")), nobody());
        world.app.fails.borrow_mut().extend(["app_not_ready"]);
        say(&world, "Escribe llego tarde.").await;
        let shown = "answer \"llego tarde\"";
        assert_eq!(world.app.lines(), ["type \"llego tarde\"", shown]);
        // It is about what they were shown last.
        say(&world, "Close it.").await;
        assert_eq!(world.app.lines().last().unwrap(), "clear");
        // One that is there is not shown again when only its Return failed, nor
        // one that somebody said no to or stopped.
        let order = Instant::read("Escribe llego tarde y envíalo.", None, false, &world.place).unwrap();
        let ended = |how| Ended {
            line: String::new(),
            on: None,
            how,
            posted: None,
        };
        let ran = |hows: Vec<How>| Ok(hows.into_iter().map(ended).collect());
        let why = || "app_not_ready".to_owned();
        for ended in [
            ran(vec![How::Ran, How::Failed(why())]),
            ran(vec![How::Denied(why())]),
            ran(vec![How::Answered(why())]),
            ran(vec![How::Gone]),
            ran(vec![]),
            Err(INTERRUPTED.into()),
        ] {
            let came = order.came(&world.place, &Asked::default(), ended).await;
            assert!(matches!(came, Ordered::Failed(_)), "{came:?}");
        }
        sleep(Duration::from_millis(1)).await;
        assert_eq!(world.app.lines().iter().filter(|line| **line == shown).count(), 1);
        // An app without cards says all of it, once.
        let long = "llego tarde ".repeat(9);
        for (text, end) in [
            (
                "llego tarde",
                "«Escribe llego tarde» no ha funcionado: app not ready".to_owned(),
            ),
            (long.trim(), format!("app not ready «{}»", long.trim())),
        ] {
            let world = World::with(json!({"mode": "drive"}), nobody(), judged_by_words());
            world.app.fails.borrow_mut().extend(["app_not_ready"]);
            say(&world, &format!("Escribe {text}")).await;
            assert_eq!(world.app.lines(), [format!("type \"{text}\"")]);
            let message = &world.app.values("error", "message")[0];
            assert!(message.ends_with(&end), "{message}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_stop_ends_it_without_a_word() {
        for hidden in [true, false] {
            let world = world(json!({}));
            if hidden {
                world.place.screen.hold.stopped(9999.0);
            }
            world.app.takes.set(Duration::from_secs(60));
            let wanted = Wanted::new("scroll down", Origin::User);
            let started = world.session.planning.start(wanted).unwrap();
            sleep(Duration::from_secs(1)).await;
            world.place.floor.clear("the user stopped it").await;
            assert!(started.work.is_finished());
            assert_eq!(world.place.board.ending(started.task), Some(Ending::Stopped));
            sleep(Duration::from_secs(60)).await;
            assert!(world.app.heard("error").is_empty());
        }
    }
}
