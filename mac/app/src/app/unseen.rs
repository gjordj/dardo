//! macOS lets the app see the screen, and no picture of it comes, or none that can be
//! read. All that needs one fails then, and nobody would know why: so they are told,
//! and can report it.

use std::time::Duration;

use dardo_eyes::{Hold, Options};
use tokio::time::Instant;

use super::{App, Errand};
use crate::open::Open;
use crate::session::Sees;
use crate::show::now;

const SECOND: Duration = Duration::from_secs(1);
/// The Mac is busy when one of them takes longer, and so is whoever takes the
/// picture.
const ON_TIME: Duration = Duration::from_millis(1250);
/// So many of them are enough for the first picture.
const ENOUGH: u32 = 10;
/// And so long is, however busy the Mac may be.
const AT_MOST: Duration = Duration::from_secs(30);

const NONE_CAME: [&str; 2] = [
    "macOS lets Dardo see your screen, but no picture of it has come.",
    "macOS deja que Dardo vea tu pantalla, pero no ha llegado ninguna imagen.",
];
const STILL_WORKS: [&str; 2] = [
    "What does not need to see it still works, such as opening an app.",
    "Lo que no necesita verla funciona igual, como abrir una app.",
];
const FAILED: [&str; 2] = [
    "macOS failed to record the screen, and I asked again",
    "macOS no ha podido grabar la pantalla, y se lo he vuelto a pedir",
];
const SEES_NOW: [&str; 2] = ["I see your screen now.", "Ya veo tu pantalla."];

/// The first picture of a session.
pub(super) struct Awaited {
    /// It could have come since then.
    since: Instant,
    /// The last second that went by.
    last: Instant,
    /// How many did while the Mac was not busy.
    seconds: u32,
    /// macOS did not begin with it, or stopped at once.
    has_failed: bool,
}

impl Awaited {
    fn since(now: Instant) -> Awaited {
        Awaited {
            since: now,
            last: now,
            seconds: 0,
            has_failed: false,
        }
    }

    /// Another second went by. Whether that is too long for it.
    fn is_overdue(&mut self, now: Instant) -> bool {
        self.seconds += u32::from(now - self.last <= ON_TIME);
        self.last = now;
        self.seconds >= ENOUGH || now - self.since >= AT_MOST
    }
}

impl App {
    /// A session begins. Who knows that no picture comes is not told so again.
    pub(super) fn await_a_picture(&mut self) {
        self.awaited = self.unseen.is_none().then(|| Awaited::since(Instant::now()));
    }

    pub(super) fn look_for_a_picture(&mut self) {
        let is_awaited = self.awaited.is_some();
        self.look_while(is_awaited, Errand::Picture, SECOND, App::misses_a_picture);
    }

    fn misses_a_picture(&mut self) {
        let could_come = self.could_see();
        let now = Instant::now();
        let Some(awaited) = &mut self.awaited else { return };
        if !could_come {
            *awaited = Awaited::since(now);
        } else if awaited.is_overdue(now) {
            let has_failed = awaited.has_failed;
            let seconds = (now - awaited.since).as_secs();
            let came = [
                format!("none came in {seconds} seconds"),
                format!("no ha llegado ninguna en {seconds} segundos"),
            ];
            self.tell_unseen(NONE_CAME, &came, has_failed);
        }
    }

    /// They come, and are of no use.
    pub(super) fn cannot_read_pictures(&mut self) {
        if self.unseen.is_none() {
            let came = ["what came cannot be read", "la que ha llegado no se puede leer"];
            self.tell_unseen(Hold::Unreadable.advice(), &came.map(String::from), false);
        }
    }

    /// There is something to see, and nothing else that they have to look at first.
    fn could_see(&self) -> bool {
        let mac = &self.ports.mac;
        self.open.as_ref().is_some_and(Open::has_a_view) && !mac.is_locked() && !mac.asks()
    }

    /// On the card of what did not work. `came`: of the picture that it asked for.
    fn tell_unseen(&mut self, why: [&str; 2], came: &[String; 2], has_failed: bool) {
        let asked = asked_for(self.open.as_ref());
        let [english, spanish] = [0, 1].map(|tongue| format!("{}: {}", asked[tongue], came[tongue]));
        self.ports.diary.write(&format!("Does not see the screen. {english}"));
        let again = has_failed.then(|| self.tongue.pick(FAILED).to_owned());
        let asked = self.tongue.pick([english, spanish]);
        let tried: Vec<String> = [asked].into_iter().chain(again).collect();
        let what = format!("{} {}", self.tongue.pick(why), self.tongue.pick(STILL_WORKS));
        self.evidence.fails(&what, &tried);
        self.reads(&what);
        self.show.failed(what.clone(), tried);
        (self.awaited, self.unseen) = (None, Some(what));
    }

    /// What the eyes say of it.
    pub(super) fn follow_picture(&mut self, sees: &Sees) {
        match sees {
            // It tries again by itself, and that may never help.
            Sees::Lost { again: true, .. } => {
                if let Some(awaited) = &mut self.awaited {
                    awaited.has_failed = true;
                }
            }
            // They are told why there is none.
            Sees::Lost { .. } | Sees::Hidden(_) => self.awaited = None,
            Sees::Screen => {
                self.awaited = None;
                if let Some(what) = self.unseen.take() {
                    self.show.stage.works_after_all(&what);
                    self.show.stage.say(self.tongue.pick(SEES_NOW), now());
                }
            }
        }
    }
}

/// With both sizes: some have failed where others did not.
fn asked_for(open: Option<&Open>) -> [String; 2] {
    let Some(display) = open.and_then(Open::display) else {
        return ["I asked for a picture".into(), "He pedido una imagen".into()];
    };
    let (picture, screen) = (Options::default().picture_of(display), display.area);
    let picture = format!("{} x {}", picture.width, picture.height);
    let screen = format!("{} x {}", screen.w, screen.h);
    [
        format!("I asked for a picture of {picture} of a screen of {screen}"),
        format!("He pedido una imagen de {picture} de una pantalla de {screen}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_more_time_on_a_mac_that_is_busy() {
        for (takes, overdue) in [(1000, 10.0), (1200, 12.0), (1500, 30.0), (4000, 32.0)] {
            let start = Instant::now();
            let (mut awaited, mut now) = (Awaited::since(start), start);
            loop {
                now += Duration::from_millis(takes);
                if awaited.is_overdue(now) {
                    break;
                }
            }
            assert_eq!((now - start).as_secs_f64(), overdue, "a second takes {takes} ms");
        }
    }

    /// As it is while the Mac starts, and everything opens at once.
    #[test]
    fn it_has_that_time_only_while_the_mac_is_busy() {
        let start = Instant::now();
        let mut awaited = Awaited::since(start);
        let mut now = start;
        for _ in 0..4 {
            now += Duration::from_secs(2);
            assert!(!awaited.is_overdue(now));
        }
        for second in 1..=ENOUGH {
            now += SECOND;
            assert_eq!(awaited.is_overdue(now), second == ENOUGH, "after {second} s");
        }
    }
}
