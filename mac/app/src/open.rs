//! A session that is open, and what goes on for as long as it is.

use std::rc::Rc;
use std::time::Duration;

use dardo_eyes::{Seen, Sight};
use dardo_hands::Takeover;
use dardo_kernel::Job;
use dardo_kernel::connection::Connection;
use dardo_kernel::job::unless;
use dardo_protocol::Mode;
use dardo_system::{Desk, Display, Window};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::sleep;

use crate::ports::{Brain, Guard, Mac};
use crate::session::{Devices, Plan, Session, Told};
use crate::settings::Settings;
use crate::shortcut::Shortcut;
use crate::wait::next_of;

/// Before it looks once more at what it could not see.
const AGAIN: Duration = Duration::from_secs(1);

pub struct Open {
    pub plan: Plan,
    pub session: Rc<Session>,
    told: UnboundedReceiver<Told>,
    takeovers: UnboundedReceiver<Takeover>,
    guard: Option<Rc<dyn Guard>>,
    /// Why nobody hears the user take over, if nobody does.
    pub unguarded: Option<String>,
    mac: Rc<dyn Mac>,
    sight: Sight,
    seen: UnboundedSender<Seen>,
    eyes: Job<()>,
    brain: Job<Result<(), String>>,
    _work: Job<()>,
}

pub enum News {
    Told(Told),
    /// The user touched the mouse or the keyboard.
    Takeover(Takeover),
}

impl Open {
    /// An error is why nobody would hear the user take over, while the agent
    /// uses their mouse.
    pub fn new(plan: Plan, brain: &dyn Brain, mac: Rc<dyn Mac>, settings: &Settings) -> Result<Open, String> {
        let (guard, takeovers, unguarded) = match mac.guard() {
            Ok((guard, takeovers)) => (Some(guard), takeovers, None),
            Err(why) if plan.mode == Mode::Drive => return Err(why),
            Err(why) => (None, unbounded_channel().1, Some(why)),
        };
        let (app, other) = Connection::pair();
        let devices = Devices {
            desk: mac.desk(),
            hands: mac.hands(),
            heed: match guard.clone() {
                Some(guard) => Box::new(move |stops| guard.heed(stops)),
                None => Box::new(|_| {}),
            },
        };
        let (session, told) = Session::open(plan.clone(), app.told, devices);
        let session = Rc::new(session);
        let (seen, sees) = unbounded_channel();
        let sight = sight(&plan, &*mac.desk());
        let open = Open {
            told,
            takeovers,
            guard,
            unguarded,
            eyes: Job::spawn(watch(mac.clone(), sight.clone(), seen.clone())),
            brain: Job::spawn(brain.attend(other)),
            _work: Job::spawn({
                let session = session.clone();
                async move { session.work(app.heard, sees).await }
            }),
            plan,
            session,
            mac,
            sight,
            seen,
        };
        open.heed(settings);
        Ok(open)
    }

    /// Goes on as the user wants it now, with all that is under way. Whether it can.
    pub fn follow(&mut self, plan: &Plan) -> bool {
        if *plan == self.plan {
            return true;
        }
        // Else nobody would hear the user take over.
        let is_heard = self.guard.is_some() || plan.mode != Mode::Drive;
        let can = self.plan.can_become(plan) && is_heard;
        if can {
            self.session.change(plan);
            self.plan = plan.clone();
        }
        can
    }

    /// How much of touching the mouse stops the agent, which keys do not, and
    /// which keys to talk macOS does not tell the windows of.
    pub fn heed(&self, settings: &Settings) {
        if let Some(guard) = &self.guard {
            guard.tolerate(settings.tolerance);
            guard.talk_with(settings.talk.as_ref().and_then(Shortcut::alone));
            let ours = [&settings.talk, &settings.open].into_iter().flatten();
            guard.leave(ours.filter_map(Shortcut::stroke).collect());
        }
    }

    /// The user wants something, and means the display they are at.
    pub fn look(&mut self) {
        let sight = sight(&self.plan, &*self.mac.desk());
        if sight != self.sight || self.eyes.is_finished() {
            self.eyes = Job::spawn(watch(self.mac.clone(), sight.clone(), self.seen.clone()));
            self.sight = sight;
        }
    }

    /// The display that the pictures are of. `None`: it is asleep or gone, or they
    /// are of an app.
    pub fn display(&self) -> Option<Display> {
        let Sight::Screen(id) = self.sight else { return None };
        let displays = self.mac.desk().displays();
        displays
            .into_iter()
            .find(|display| id.is_none_or(|id| id == display.id))
    }

    /// Whether there is anything that a picture could show: of an app it is one of
    /// its windows.
    pub fn has_a_view(&self) -> bool {
        let Sight::App(name) = &self.sight else {
            return self.display().is_some();
        };
        let desk = self.mac.desk();
        let app = desk.app(name).map(|app| app.pid);
        let is_its = |window: &Window| window.is_ordinary() && Some(window.pid) == app;
        !desk.displays().is_empty() && desk.windows().iter().any(is_its)
    }

    pub async fn next(&mut self) -> News {
        match unless(next_of(self.takeovers.recv()), self.told.recv()).await {
            Err(takeover) => News::Takeover(takeover),
            Ok(told) => News::Told(told.unwrap_or(Told::Ended)),
        }
    }

    /// Nothing of it goes on. Why, if it was the brain that ended it.
    pub async fn close(self) -> Option<String> {
        self.session.close().await;
        if self.brain.is_finished() {
            return self.brain.await.err();
        }
        None
    }
}

fn sight(plan: &Plan, desk: &dyn Desk) -> Sight {
    match &plan.only_app {
        Some(app) => Sight::App(app.clone()),
        None => Sight::Screen(desk.display_at(desk.pointer()).map(|display| display.id)),
    }
}

/// Looks for as long as it is of any use.
async fn watch(mac: Rc<dyn Mac>, sight: Sight, seen: UnboundedSender<Seen>) {
    loop {
        let (_running, mut sees) = mac.watch(sight.clone());
        let mut again = false;
        while let Some(news) = sees.recv().await {
            again = matches!(news, Seen::Lost { again: true, .. });
            if seen.send(news).is_err() {
                return;
            }
        }
        if !again {
            return;
        }
        sleep(AGAIN).await;
    }
}

#[cfg(test)]
mod tests {
    use dardo_eyes::Lost;
    use dardo_protocol::NackScope;
    use dardo_protocol::brain::ClientEvent;
    use dardo_system::Point;

    use super::*;
    use crate::testing::{FakeBrain, FakeMac, LEFT, RIGHT, settle, soon};

    fn plan(mode: Mode) -> Plan {
        Plan::of(&Settings {
            mode,
            drive: true,
            ..Settings::default()
        })
    }

    fn open(plan: Plan, mac: &Rc<FakeMac>) -> (Open, Rc<FakeBrain>) {
        let brain = Rc::new(FakeBrain::default());
        (
            Open::new(plan, &*brain, mac.clone(), &Settings::default()).unwrap(),
            brain,
        )
    }

    fn lost(again: bool) -> Seen {
        Seen::Lost {
            why: Lost::Failed,
            again,
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_looks_at_the_display_of_the_pointer_when_the_user_wants_something() {
        let mac = Rc::new(FakeMac::with_two_displays());
        let (mut open, _brain) = open(plan(Mode::Background), &mac);
        settle().await;
        assert_eq!(mac.looks_at(), Some(Sight::Screen(Some(LEFT))));
        mac.desk.point(Point::new(600.0, 10.0));
        settle().await;
        assert_eq!(mac.looks_at(), Some(Sight::Screen(Some(LEFT))), "not before they do");
        open.look();
        settle().await;
        assert_eq!(mac.looks_at(), Some(Sight::Screen(Some(RIGHT))));
        open.look();
        settle().await;
        assert_eq!(mac.looked(), 2, "the same one goes on");
        open.close().await;
        settle().await;
        assert_eq!(mac.looks_at(), None);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_looks_again_when_that_can_help() {
        let mac = Rc::new(FakeMac::with_two_displays());
        let (mut open, _brain) = open(plan(Mode::Background), &mac);
        settle().await;
        mac.see(lost(true));
        sleep(AGAIN - Duration::from_millis(1)).await;
        assert_eq!((mac.looks_at(), mac.looked()), (None, 1));
        sleep(Duration::from_millis(2)).await;
        assert_eq!(mac.looked(), 2);
        mac.see(lost(false));
        sleep(AGAIN * 9).await;
        assert_eq!((mac.looks_at(), mac.looked()), (None, 2));
        open.look();
        settle().await;
        assert_eq!(mac.looked(), 3, "the user may have changed something");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nobody_uses_the_mouse_when_nobody_would_hear_the_user() {
        let mac = Rc::new(FakeMac::with_two_displays());
        mac.deaf.set(true);
        let brain = FakeBrain::default();
        let drive = Open::new(plan(Mode::Drive), &brain, mac.clone(), &Settings::default());
        assert!(drive.is_err());
        assert!(Open::new(plan(Mode::Background), &brain, mac, &Settings::default()).is_ok());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_goes_on_with_what_can_change_and_all_else_takes_another_session() {
        let mac = Rc::new(FakeMac::with_two_displays());
        let drive = plan(Mode::Drive);
        let (mut open, brain) = open(drive.clone(), &mac);
        let asks = Plan {
            ask_first: true,
            ..plan(Mode::Background)
        };
        for plan in [&asks, &asks, &drive] {
            assert!(open.follow(plan) && open.plan == *plan);
        }
        let changes = brain.heard().into_iter().filter_map(|event| match event {
            ClientEvent::SessionUpdate(changed) => Some((changed.mode, changed.confirmations)),
            _ => None,
        });
        let expected = [
            (None, Some(true)),
            (Some(Mode::Background), None),
            (None, Some(false)),
            (Some(Mode::Drive), None),
        ];
        assert_eq!(changes.collect::<Vec<_>>(), expected);
        let one_app = Plan {
            only_app: Some("Notes".into()),
            ..drive.clone()
        };
        for other in [one_app, drive.clone().rehearsed()] {
            assert!(!open.follow(&other) && open.plan == drive, "{other:?}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_does_not_take_the_mouse_when_nobody_would_hear_the_user() {
        let mac = Rc::new(FakeMac::with_two_displays());
        mac.deaf.set(true);
        let (mut open, _brain) = open(plan(Mode::Background), &mac);
        assert!(!open.follow(&plan(Mode::Drive)));
        assert_eq!(open.plan.mode, Mode::Background);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_brain_hears_the_session_and_the_app_hears_the_user() {
        let mac = Rc::new(FakeMac::with_two_displays());
        let (mut open, brain) = open(plan(Mode::Drive), &mac);
        open.session.stop(NackScope::UserInput);
        settle().await;
        let heard = brain.heard();
        assert!(matches!(
            heard[..],
            [ClientEvent::SessionCreate(_), ClientEvent::InputNack(_)]
        ));
        mac.touch(Takeover::Escape);
        assert!(matches!(soon(open.next()).await, News::Takeover(Takeover::Escape)));
        brain.refuse("not today");
        assert!(matches!(soon(open.next()).await, News::Told(Told::Ended)));
        assert_eq!(open.close().await.as_deref(), Some("not today"));
    }
}
