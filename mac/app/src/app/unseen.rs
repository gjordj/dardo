//! macOS lets the app see the screen, and no picture of it comes, or none that can be
//! read. All that needs one fails then, and nobody would know why: so they are told,
//! and can report it.

use std::time::Duration;

use dardo_eyes::{Hold, Lost, Options};
use dardo_language::ENGLISH;
use dardo_language::unseen::Texts;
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

/// What became of the picture that it asked for.
#[derive(Clone, Copy)]
enum Came {
    None {
        /// In so many of them.
        seconds: u64,
    },
    Unreadable,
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
            self.tell_unseen(Came::None { seconds }, has_failed);
        }
    }

    /// They come, and are of no use.
    pub(super) fn cannot_read_pictures(&mut self) {
        if self.unseen.is_none() {
            self.tell_unseen(Came::Unreadable, false);
        }
    }

    /// There is something to see, and nothing else that they have to look at first.
    fn could_see(&self) -> bool {
        let mac = &self.ports.mac;
        self.open.as_ref().is_some_and(Open::has_a_view) && !mac.is_locked() && !mac.asks()
    }

    /// On the card of what did not work.
    fn tell_unseen(&mut self, came: Came, has_failed: bool) {
        let texts = self.shown();
        let shown = &texts.unseen;
        let asked = |texts| asked_for(self.open.as_ref(), came, texts);
        // The diary is for who makes the app.
        let english = asked(&ENGLISH.unseen);
        self.ports.diary.write(&format!("Does not see the screen. {english}"));
        let again = has_failed.then(|| shown.asked_again.to_owned());
        let tried: Vec<String> = [asked(shown)].into_iter().chain(again).collect();
        let why = match came {
            Came::None { .. } => shown.none_came,
            Came::Unreadable => shown.cannot_be_read,
        };
        let what = texts.writing.sentences(why, shown.still_works);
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
                    self.show.stage.say(self.shown().unseen.sees_now, now());
                }
            }
        }
    }
}

/// With both sizes: some have failed where others did not.
fn asked_for(open: Option<&Open>, came: Came, texts: &Texts) -> String {
    let asked = open.and_then(Open::display).map(|display| {
        let (picture, screen) = (Options::default().picture_of(display), display.area);
        let picture = format!("{} x {}", picture.width, picture.height);
        texts.asked_for(&picture, &format!("{} x {}", screen.w, screen.h))
    });
    let asked = asked.as_deref().unwrap_or(texts.asked);
    match came {
        Came::None { seconds } => texts.none_in(seconds, asked),
        Came::Unreadable => texts.came_unreadable(asked),
    }
}

/// Beside the companion: why it does not look now, and what helps.
pub(super) fn advice(hold: Hold, texts: &Texts) -> &'static str {
    match hold {
        Hold::NoAccess => texts.needs_accessibility,
        Hold::FocusUnknown => texts.something_asks,
        Hold::AppIsBusy => texts.app_is_busy,
        Hold::NoBounds => texts.in_a_password_field,
        Hold::PageUnknown => texts.page_unknown,
        Hold::PageTooLarge => texts.page_too_large,
        Hold::PageHidden => texts.page_hidden,
        Hold::CannotFollow => texts.cannot_follow,
        Hold::Unreadable => texts.cannot_be_read,
    }
}

/// Below "Dardo cannot see the screen".
pub(super) fn lost(why: &Lost, texts: &dardo_language::Texts) -> String {
    let says = &texts.unseen;
    match why {
        Lost::NotAllowed => texts.notices.screen.full.to_owned(),
        Lost::Failed => says.record_failed.to_owned(),
        Lost::NoWindow => says.no_window.to_owned(),
        Lost::AppEnded => says.app_ended.to_owned(),
        Lost::Stopped(why) => says.record_stopped(why),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use dardo_language::Written;

    use super::*;

    #[test]
    fn they_hear_of_a_password_field_only_when_there_is_one() {
        const ALL: [Hold; 9] = [
            Hold::NoAccess,
            Hold::FocusUnknown,
            Hold::AppIsBusy,
            Hold::NoBounds,
            Hold::PageUnknown,
            Hold::PageTooLarge,
            Hold::PageHidden,
            Hold::CannotFollow,
            Hold::Unreadable,
        ];
        for language in Written::all() {
            let says = ALL.map(|hold| advice(hold, &language.texts().unseen));
            assert_eq!(HashSet::from(says).len(), ALL.len(), "{says:?}");
        }
        let (english, spanish) = (&ENGLISH.unseen, &Written::of("es").unwrap().texts().unseen);
        for hold in ALL {
            let is_there = hold == Hold::NoBounds;
            assert_eq!(advice(hold, english).contains("a password field"), is_there);
            assert_eq!(advice(hold, spanish).contains("un campo de contraseña"), is_there);
        }
        // Nothing asks for one while a page is busy, and to close it would be the wrong thing.
        let busy = advice(Hold::AppIsBusy, english);
        assert!(!busy.contains("password") && !busy.contains("Close"));
        assert!(!advice(Hold::AppIsBusy, spanish).contains("contraseña"));
        assert!(advice(Hold::PageUnknown, english).contains("Click into the page"));
        assert!(advice(Hold::CannotFollow, english).ends_with("quit and open Dardo again."));
        let hidden = advice(Hold::PageHidden, english);
        assert!(!hidden.contains("Click into"), "it would not help");
    }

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
