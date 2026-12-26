//! The app itself: what the user wants, what the brain says and what macOS
//! allows come together here.

mod allowing;
mod asking;
mod bringing;
mod diary;
mod did;
mod hearing;
mod internet;
mod left;
mod lights;
mod limits;
mod live;
mod patience;
mod pause;
mod programs;
mod recording;
mod reporting;
mod seen;
mod session;
mod setup;
mod talking;
mod telling;
#[cfg(test)]
mod tests;
mod to_do;
mod unseen;
mod updating;
mod welcome;
mod whats_new;
mod yielding;

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use dardo_data::{AppCheck, Lack, Recordings};
use dardo_eyes::Hold;
use dardo_language::{Failed, Texts};
use dardo_protocol::NackScope;
use dardo_protocol::brain::Limits;
use dardo_stage::{Choices, Stage, Touch};
use dardo_system::Mapping;
use dardo_text::tongue::Tongue;
use futures_util::FutureExt;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::claude::Missing;
use crate::errands::Errands;
use crate::light::Light;
use crate::memory::Memory;
use crate::microphone::{self, Microphone};
use crate::mind::{Learned, Mind, Thinker};
use crate::notice::Notice;
use crate::open::{self, Open};
use crate::orders::Orders;
use crate::others::Others;
use crate::ports::{Places, Ports, Why};
use crate::report::Evidence;
use crate::settings::Settings;
use crate::shortcut::TalkKey;
use crate::show::{self, Show, now};
use crate::tasks::Tasks;
use crate::view::{Fix, Problem, Rehearsal, View};
use crate::wait::{first_of, there};
use crate::wish::Wish;
use allowing::Asked;
use diary::Noted;
use live::{Live, Setback};
use patience::Patience;
use session::Broken;
use unseen::Awaited;
use welcome::Welcome;
use whats_new::News;

/// What there is to see before the app runs.
pub fn first_view(version: &'static str, places: &Places) -> View {
    View {
        version,
        settings: Arc::new(Settings::load(&settings_file(places))),
        has_old_tasks: tasks_file(places).exists(),
        ..View::default()
    }
}

/// Until the user quits: until nobody is left to wish for anything.
/// `view`: begins as [`first_view`].
pub async fn run(
    ports: Ports,
    wishes: UnboundedReceiver<Wish>,
    view: watch::Sender<View>,
    stage: Stage,
    touches: UnboundedReceiver<Touch>,
) {
    App::new(ports, wishes, view, stage, touches).run().await;
}

struct App {
    ports: Ports,
    wishes: UnboundedReceiver<Wish>,
    seen: watch::Sender<View>,
    view: View,
    show: Show,
    mind: Mind,
    /// `None`: nobody is there yet.
    thinker: Option<Thinker>,
    open: Option<Open>,
    microphone: Option<Microphone>,
    errands: Errands<Errand, Then>,
    tasks: Tasks,
    orders: Orders,
    evidence: Evidence,
    /// The last picture of the sessions that are over.
    pictured: Option<Mapping>,
    memory: Memory,
    /// Of what they said or wrote last: it answers them in it. What it shows by
    /// itself is in the language of the windows, see [`App::shown`].
    tongue: Tongue,
    /// Of the last card about money: what comes of that stands on it, whatever they talk in by
    /// then.
    payment_tongue: Tongue,
    wants: Wants,
    /// Why nothing goes on until the user wants something again.
    broken: Option<Broken>,
    /// Why Claude Code did not come when they wanted it, and what was missing of
    /// it then.
    trouble: Option<(Missing, Why)>,
    /// They wanted to speak and macOS does not let the app hear them.
    deaf: bool,
    /// macOS lets it use the apps that the user chose, and no other.
    some_apps_only: bool,
    /// `None`: a picture of the screen has come, or they know why none does.
    awaited: Option<Awaited>,
    /// They were told in these words that none comes, and none has come since.
    unseen: Option<String>,
    /// Why no picture leaves now.
    hides: Option<Hold>,
    asked: Option<Asked>,
    live: Live,
    /// They turned it on, and do not know yet whether it hears them.
    greets: bool,
    /// The other apps that use the microphone.
    others: Others,
    /// They know that Live waits for one of those.
    knows_who: bool,
    /// Since Esc twice muted it, or unmuted it, nothing else has.
    switched_by_esc: Option<Instant>,
    /// Why Live does not go on. It is tried again.
    setback: Option<Setback>,
    patience: Patience,
    /// What they said last with the talk keys.
    said: Vec<i16>,
    recordings: Recordings,
    /// They talk to Live, or said something with the talk keys, and it is not
    /// known yet what.
    is_unheard: bool,
    /// Which they are, or why they do not work.
    talk_keys: Result<TalkKey, String>,
    /// Whether anything went on at the last two Esc.
    escaped: [bool; 2],
    /// `None`: they know how it goes.
    welcome: Option<Welcome>,
    /// `None`: they know all of it.
    news: Option<News>,
    /// What `dardo doctor` knows of the app.
    check: Option<AppCheck>,
    noted: Noted,
    /// When they last said something that it left, since they saw that it does.
    left: Option<Instant>,
    /// What was said last of their plan with Claude, while they want to see it.
    limits: Option<Limits>,
    /// When somebody last did something, or it did something for them.
    stirred: Instant,
    /// A newer version waits until nobody would notice.
    is_due: bool,
    /// A newer version has its place, and begins once this one is gone.
    is_replaced: bool,
}

/// What the user wants now. It happens as soon as it can.
#[derive(Default)]
struct Wants {
    request: Option<Request>,
    /// They hold the talk keys.
    talks: bool,
    /// Since when. In Live too, which hears them without.
    pressed: Option<Instant>,
}

enum Request {
    Ask(String),
    /// Only to see what it would do.
    Rehearse(String),
}

#[derive(PartialEq)]
enum Errand {
    Providers,
    /// What the record has of the days before.
    Orders,
    Claude,
    AddsToClaude,
    Internet,
    /// Until it is sure that there is none.
    Offline,
    /// Who else uses the microphone.
    Others,
    /// Until one of them counts, or does not any more.
    OthersCount,
    Download,
    /// What the user said, as this Mac understands it.
    Words,
    /// Until the first one of the screen comes.
    Picture,
    /// They are about to allow something.
    Permissions,
    /// Until they have done what they do first.
    Welcome,
    /// Until they have seen what is new.
    News,
    /// Until they have seen it for a moment.
    Light(Light),
    /// Until they have read what it means.
    ReadsLight,
    /// What Live lacks.
    Lacks,
    SignIn,
    /// Until it is fetched again.
    SpeechModel,
    /// A pause, and then what failed.
    Again,
    Updates,
    /// Until this version is known to go well.
    Settles,
    /// To look for a moment for the newer version.
    Gap,
    Install,
    /// What they say, for as long as it is recorded.
    Phrases,
    /// To see how much is recorded, without what is too old.
    Recordings,
    /// Until more of it is.
    OldRecordings,
    DeleteRecordings,
    /// Until what is known of their plan with Claude does not hold any more.
    Limits,
}

/// What comes of an errand.
type Then = Box<dyn FnOnce(&mut App)>;

fn then(change: impl FnOnce(&mut App) + 'static) -> Then {
    Box::new(change)
}

enum Event {
    /// `None`: the user quits.
    Wish(Option<Wish>),
    Session(open::News),
    Microphone(microphone::News),
    Show(show::News),
    Mind(Result<Thinker, String>),
    Errand(Then),
}

impl App {
    fn new(
        ports: Ports,
        wishes: UnboundedReceiver<Wish>,
        seen: watch::Sender<View>,
        stage: Stage,
        touches: UnboundedReceiver<Touch>,
    ) -> App {
        let mut view = seen.borrow().clone();
        view.speech = ports.brains.speech_models();
        // They were told before this start: once is enough.
        let checked = AppCheck::load(&ports.env.home());
        let some_apps_only = checked.is_some_and(|(check, _)| check.some_apps_only);
        let memory = Memory::load(&memory_file(&ports.places));
        let mut tongue = Tongue::reading(view.settings.shown_in.as_deref(), &ports.mac.languages());
        tongue.hears(&memory.kept().join(" "));
        tongue.hears(&memory.context());
        let (welcomed, known) = (view.settings.welcomed, view.settings.known_news);
        let mut app = App {
            mind: Mind::new(ports.brains.clone(), ports.env.clone()),
            show: Show::new(stage, touches, ports.mac.desk()),
            tasks: Tasks::default(),
            orders: Orders::default(),
            evidence: Evidence::default(),
            pictured: None,
            memory,
            recordings: Recordings::in_folder(ports.places.folder.join("voice")),
            welcome: (!welcomed).then(Welcome::default),
            news: welcomed.then(|| News::after(known)).flatten(),
            tongue,
            payment_tongue: tongue,
            ports,
            wishes,
            seen,
            view,
            thinker: None,
            open: None,
            microphone: None,
            errands: Errands::default(),
            wants: Wants::default(),
            broken: None,
            trouble: None,
            deaf: false,
            some_apps_only,
            awaited: None,
            unseen: None,
            hides: None,
            asked: None,
            live: Live::default(),
            greets: false,
            others: Others::default(),
            knows_who: false,
            switched_by_esc: None,
            setback: None,
            patience: Patience::default(),
            said: vec![],
            is_unheard: false,
            talk_keys: Ok(TalkKey::ControlTwice),
            escaped: [false; 2],
            check: None,
            noted: Noted::default(),
            left: None,
            limits: None,
            stirred: Instant::now(),
            is_due: false,
            is_replaced: false,
        };
        app.follow_language();
        app.look_at_permissions();
        app.watch_internet();
        app.watch_others();
        app.show_as_chosen();
        app.say_if_updated();
        app.settles();
        app.look_at_recordings();
        app
    }

    async fn run(mut self) {
        self.begin_diary();
        while !self.is_replaced {
            self.settle().await;
            self.publish();
            self.note_changes();
            let event = self.next().await;
            if event.is_life() {
                self.stirred = Instant::now();
            }
            self.note(&event);
            match event {
                Event::Wish(Some(wish)) => self.wish(wish),
                Event::Wish(None) => break,
                Event::Session(news) => self.told(news).await,
                Event::Microphone(news) => self.heard(news),
                Event::Show(news) => self.touched(news),
                Event::Mind(news) => self.thinks(news).await,
                Event::Errand(then) => then(&mut self),
            }
        }
        self.leave().await;
        self.ports.updates.settled();
        self.end_diary();
    }

    async fn next(&mut self) -> Event {
        loop {
            let event = first_of([
                self.wishes.recv().map(Event::Wish).boxed_local(),
                there(self.open.as_mut().map(Open::next))
                    .map(Event::Session)
                    .boxed_local(),
                there(self.microphone.as_mut().map(Microphone::next))
                    .map(Event::Microphone)
                    .boxed_local(),
                self.show.next().map(Event::Show).boxed_local(),
                self.mind.next().map(Event::Mind).boxed_local(),
                self.errands.next().map(Event::Errand).boxed_local(),
            ])
            .await;
            match event {
                // Many times a second, and nothing follows from it here.
                Event::Microphone(microphone::News::Sound {
                    samples,
                    level,
                    is_back: false,
                }) if !self.begins_live() => self.pass_on(&samples, level),
                event => return event,
            }
        }
    }

    fn wish(&mut self, wish: Wish) {
        match wish {
            Wish::Ask(text) => self.ask(&text),
            Wish::Rehearse(text) => self.rehearse(text),
            Wish::Talk(on) => self.talk(on),
            Wish::Live(on) => self.switch_live(on),
            Wish::Stop => self.stop(),
            Wish::Again => self.try_again(),
            Wish::Agree(yes) => self.agree(yes),
            Wish::Change(change) => self.change(change),
            Wish::Claude => self.bring_claude(),
            Wish::AddToClaude => self.add_to_claude(),
            Wish::Allow => self.allow(),
            Wish::OpenSystemSettings => self.open_system_settings(),
            Wish::SeePermissions => self.look_at_permissions(),
            Wish::SeeVersion => self.ports.updates.look_now(),
            Wish::Forget => self.forget(),
            Wish::DeleteRecordings => self.delete_recordings(),
            Wish::TalkKeys(keys) => self.talk_keys = keys,
            Wish::Icon(icon) => self.found_home(icon),
        }
    }

    /// Makes what there is what the user wants.
    async fn settle(&mut self) {
        if let Some(Learned {
            words,
            shortcuts,
            to_do,
            remembered,
        }) = self.mind.learned()
        {
            self.change(|settings| (settings.words, settings.shortcuts, settings.to_do) = (words, shortcuts, to_do));
            self.keep(remembered);
        }
        *self.mind.tongue.lock() = self.tongue;
        *self.mind.shown.lock() = self.view.shown_in;
        let remembered = self.view.settings.memory.then(|| self.memory.kept());
        self.mind.choose(&self.view.settings, remembered);
        let plan = self.plan();
        let goes_on = self.open.as_mut().zip(plan.as_ref());
        if !goes_on.is_some_and(|(open, plan)| open.follow(plan)) {
            self.leave().await;
            if let Some(plan) = plan {
                self.enter(plan);
            }
        }
        if self.wants_anything()
            && let Some(problem) = self.blocked(self.shown())
        {
            self.give_up(&problem.notice);
        }
        self.follow_others();
        self.follow_voice();
        self.record_voice();
        // What they say may be a no to what is about to happen.
        let talks = self.is_unheard || self.wants.pressed.is_some();
        self.show.stage.hold(talks, now());
        self.show_internet();
        self.show_limits();
        self.fetch_speech_model();
        self.look_for_needs();
        self.look_for_a_picture();
        self.look_for_updates();
        self.look_for_a_gap();
        self.hint();
        self.look_at_light();
        self.follow_welcome();
        self.follow_news();
        self.show.stage.to_do(&self.view.settings.to_do, now());
        self.deliver();
    }

    fn wants_anything(&self) -> bool {
        self.wants.request.is_some() || self.wants.talks
    }

    fn give_up(&mut self, why: &Notice) {
        if matches!(self.wants.request, Some(Request::Rehearse(_))) {
            self.view.rehearsal = Some(Rehearsal::Failed(why.full.clone()));
        }
        self.wants = Wants::default();
        self.notify(why);
    }

    fn stop(&mut self) {
        if let Some(open) = &self.open {
            open.session.stop(NackScope::Escape);
        }
        // Nothing that they said until now is for what comes next, which Live
        // goes on to hear.
        self.wants = Wants::default();
        self.microphone.take_if(|microphone| !microphone.is_live());
        self.said.clear();
        self.is_unheard = false;
        self.errands.cancel(&Errand::Words);
        self.ports.sound.hush();
        if self.rehearses() {
            self.view.rehearsal = Some(Rehearsal::Failed(self.shown().orders.ended.by_hand.into()));
        }
        self.show.stage.cancel_preview(now());
    }

    /// What went wrong may not go wrong any more.
    fn try_again(&mut self) {
        self.setback = None;
        self.patience = Patience::default();
        self.errands.cancel(&Errand::Again);
        self.look_at_permissions();
        if self
            .view
            .problem
            .as_ref()
            .is_some_and(|problem| problem.fix == Fix::Models)
        {
            self.look_at_models();
        }
        if self.open.is_some() {
            return;
        }
        let failed = self.thinker.take_if(|thinker| thinker.brain.is_err()).is_some();
        let broke = self.broken.take().is_some();
        if failed || (broke && self.thinker.is_none()) {
            self.mind.again();
        }
    }

    /// What does not work, and they have to know: a line beside the companion,
    /// and all of it where they can read it. From now on "report this" is about
    /// that.
    fn notify(&mut self, notice: &Notice) {
        self.evidence.fails_in_passing(&notice.full);
        self.mention(notice);
    }

    /// The same of what is no failure, or may name something of theirs: no report
    /// is about it.
    fn mention(&mut self, notice: &Notice) {
        self.show.stage.error(&notice.short, now());
        if notice.has_more() {
            self.show.stage.say(&notice.full, now());
        }
    }

    /// Whatever goes wrong with a file, the app goes on.
    fn saved(&mut self, failed: Failed, done: io::Result<()>) {
        if let Err(why) = done {
            self.notify(&Notice::failed(failed, &dardo_kernel::private::reason(&why)));
        }
    }
}

fn missing(lack: Lack, texts: &Texts) -> Problem {
    Problem {
        notice: Notice::told(lack.told(&texts.notices)),
        fix: Fix::Allow(lack),
    }
}

/// It stops nothing: in an app they chose it can still work.
fn some_apps_only(texts: &Texts) -> Problem {
    Problem {
        notice: Notice::told(texts.notices.some_apps_only),
        fix: Fix::OpenSettings,
    }
}

fn choices(view: &View) -> Choices {
    let settings = &view.settings;
    Choices {
        companion: settings.companion,
        follows_pointer: settings.follows_pointer,
        speed: settings.speed,
        text_size: settings.text_size,
        speaks: settings.speaks,
        drawings_seen: settings.drawings_seen,
        in_screenshots: settings.in_screenshots,
        list_in_corner: settings.list_in_corner,
        shown_in: view.shown_in,
    }
}

fn settings_file(places: &Places) -> PathBuf {
    places.folder.join("settings.json")
}

fn tasks_file(places: &Places) -> PathBuf {
    places.folder.join("tasks.json")
}

fn memory_file(places: &Places) -> PathBuf {
    places.folder.join("memory.json")
}
