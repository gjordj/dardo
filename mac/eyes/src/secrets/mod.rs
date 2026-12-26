//! Fields that hide something, a password above all: where they are in a picture, and when nobody can tell.
//!
//! The field with the keys is asked for with every picture, and any doubt
//! about it holds the picture. An answer that comes late is about another
//! moment than the picture, so it needs one from before that says the same.
//! The other fields are looked for now and then: they show only dots, and an
//! app can have too many elements to be sure. Of the few that show what is in
//! them, as the number of a card, it is asked with every picture where they are,
//! and [`tabs`] knows whether their page is in front.
//! All that is about the app in front. [`behind`] has those of the others.

mod ask;
mod behind;
mod busy;
mod focus;
mod front;
mod mac;
mod names;
mod page;
#[cfg(feature = "testing")]
pub(crate) mod played;
mod probe;
mod scan;
mod shown;
mod tabs;
mod trees;

use std::time::{Duration, Instant};

use dardo_system::{Handle, Rect, Window};

pub(crate) use ask::WEB_AREA;
pub(crate) use focus::Focus;
pub use focus::Scope;
pub use mac::typing;
pub(crate) use mac::{Accessibility, as_it_was, is_on_a_closed_page, undo_a_crash};
pub(crate) use page::Page;

use crate::budget::Budget;
use crate::hold::Hold;
use behind::{Behind, Placed};
use shown::Shown;

/// How old the fields of an app and the check of a page may get before they
/// are looked at again.
const AGAIN: Duration = Duration::from_millis(500);
/// How long the check of a page holds.
const GOOD: Duration = Duration::from_secs(1);
const FORGET: Duration = Duration::from_secs(10);
/// How old a picture may be when the answer about the keys comes, for that
/// answer alone to let it go.
const FRESH: Duration = Duration::from_millis(150);
/// How far apart two answers may be to speak for the time between them. A still
/// screen is looked at once a second, and what gets other keys changes it.
const APART: Duration = Duration::from_secs(2);
/// Faster than anybody scrolls a page, in points in a second.
const SCROLLS: f64 = 8000.0;

/// Who has the keys, and who looks for what takes longer than a picture can
/// wait.
pub(crate) trait Looker {
    fn look(&mut self, scope: Scope) -> Look;
    /// What it finds comes back later, to [`Secrets::learn`].
    fn send(&mut self, errand: Errand);
}

/// What is asked for one picture.
pub(crate) struct Look {
    /// [`Hold::FocusUnknown`] or [`Hold::AppIsBusy`] when an app does not say so in time.
    pub focus: Focus,
    /// Where the fields are now that hide something and can be read, in the
    /// same order as long as they are the same.
    pub open: Vec<Rect>,
    /// How long it took.
    pub took: Duration,
}

#[derive(Clone)]
pub(crate) enum Errand {
    /// Look for all fields that hide something, in the app in front and then in some behind it.
    Scan { front: Option<i32>, behind: Vec<i32> },
    /// Look for one in this page.
    Check(Handle),
}

/// What came of an [`Errand`].
#[derive(Clone)]
pub(crate) enum Found {
    Fields {
        app: i32,
        with_dots: Vec<Rect>,
        /// Another one can be read, and no picture knew of it.
        is_new: bool,
    },
    /// `None`: that app did not say.
    Behind(i32, Option<Vec<Placed>>),
    InPage(Handle, Page),
}

/// What it says of the pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Learned {
    Nothing,
    /// Those that a page held can leave now.
    CanLeave,
    /// The last one may show something that is to be hidden.
    HidesMore,
}

/// Every field of an app that hides something, for whoever draws over it.
pub(crate) fn fields_of(app: &Handle, is_late: &dyn Fn() -> bool) -> Vec<Rect> {
    let shown = Shown::new();
    let (with_dots, _) = scan::scan(app, Budget::new(2 * scan::ELEMENTS, is_late), &shown);
    let open = shown.open(app).unwrap_or_default();
    with_dots.into_iter().chain(open).collect()
}

/// Between a picture and the answer a page that scrolls has moved a field: it is hidden as well where it can have been.
fn on_its_way(now: Rect, before: Rect, meanwhile: Duration) -> Rect {
    let farthest = meanwhile.as_secs_f64() * SCROLLS;
    let back = |now: f64, before: f64| (before - now).clamp(-farthest, farthest);
    let (x, y) = (now.x + back(now.x, before.x), now.y + back(now.y, before.y));
    now.with(Rect::new(x, y, now.w, now.h))
}

#[derive(Default)]
pub(crate) struct Secrets {
    keys: Option<Keys>,
    scan: Option<LastScan>,
    behind: Behind,
    /// So many apps are still being looked through: never two at once.
    awaited: usize,
    pages: Vec<KnownPage>,
}

/// What the last answers about the keys agree on.
struct Keys {
    password: Option<Rect>,
    open: Vec<Rect>,
    since: Instant,
    last: Instant,
}

struct LastScan {
    app: i32,
    fields: Vec<Rect>,
    at: Instant,
}

struct KnownPage {
    page: Handle,
    is_checking: bool,
    last: Option<(Page, Instant)>,
}

impl Secrets {
    /// The fields to hide in a picture of `scope` that was `taken` then. `windows`: those in a picture of the screen,
    /// the front one first.
    pub fn verdict(
        &mut self,
        scope: Scope,
        windows: &[Window],
        taken: Instant,
        now: Instant,
        looker: &mut impl Looker,
    ) -> Result<Vec<Rect>, Hold> {
        let Look { focus, open, took } = looker.look(scope);
        let (focused, hold) = match focus {
            Focus::Harmless => (None, None),
            Focus::Password(field) => (Some(field), None),
            Focus::Page(page) => (None, self.hold_of(page, now, looker)),
            // It says nothing about any moment.
            Focus::Unsure(hold @ (Hold::FocusUnknown | Hold::AppIsBusy)) => return Err(hold),
            Focus::Unsure(hold) => return self.doubt(hold),
            Focus::HiddenPage(_) => return self.doubt(Hold::PageHidden),
        };
        let front = scope.app();
        self.look_through(front, windows, now, looker);
        if let Some(hold) = hold {
            return self.doubt(hold);
        }
        let came = now + took;
        let before = self.keys.as_ref().map(|keys| keys.open.clone());
        let before = before
            .filter(|before| before.len() == open.len())
            .unwrap_or_else(|| open.clone());
        let since = self.agree(focused, &open, came);
        if since > taken && came.duration_since(taken) > FRESH {
            return Err(Hold::FocusUnknown);
        }
        let open = open
            .into_iter()
            .zip(before)
            .map(|(now, before)| on_its_way(now, before, came.duration_since(taken)));
        let others = front.map(|app| self.fields_of(app)).unwrap_or_default();
        let mut fields: Vec<Rect> = focused.into_iter().chain(open).chain(others).collect();
        if !windows.is_empty() {
            if let Some(app) = front {
                let is_whole = self.last_scan(app).is_some();
                self.behind.saw_in_front(app, is_whole, &fields, windows);
            }
            fields.extend(self.behind.seen(front, windows));
        }
        Ok(fields)
    }

    /// A picture is not as the one before it in that place.
    pub fn changed(&mut self, place: Rect) {
        self.behind.changed(place);
    }

    /// Since when every answer was this one.
    fn agree(&mut self, password: Option<Rect>, open: &[Rect], came: Instant) -> Instant {
        let same =
            |keys: &Keys| keys.password == password && keys.open == open && came.duration_since(keys.last) < APART;
        let since = self.keys.take().filter(same).map_or(came, |keys| keys.since);
        self.keys = Some(Keys {
            password,
            open: open.to_vec(),
            since,
            last: came,
        });
        since
    }

    /// A password may have the keys now, so no answer from before counts.
    fn doubt<T>(&mut self, hold: Hold) -> Result<T, Hold> {
        self.keys = None;
        Err(hold)
    }

    pub fn learn(&mut self, found: Found, now: Instant) -> Learned {
        match found {
            Found::Fields { app, with_dots, is_new } => {
                self.awaited = self.awaited.saturating_sub(1);
                self.scan = Some(LastScan {
                    app,
                    fields: with_dots,
                    at: now,
                });
                match is_new {
                    true => Learned::HidesMore,
                    false => Learned::Nothing,
                }
            }
            Found::Behind(app, fields) => {
                self.awaited = self.awaited.saturating_sub(1);
                self.behind.saw(app, fields);
                Learned::Nothing
            }
            Found::InPage(page, found) => {
                if let Some(known) = self.pages.iter_mut().find(|known| known.page.is(&*page)) {
                    known.is_checking = false;
                    known.last = Some((found, now));
                }
                match found {
                    Page::Clean => Learned::CanLeave,
                    Page::HasPassword | Page::TooLarge | Page::Unknown => Learned::Nothing,
                }
            }
        }
    }

    fn last_scan(&self, app: i32) -> Option<&LastScan> {
        self.scan.as_ref().filter(|scan| scan.app == app)
    }

    /// As of the last scan.
    fn fields_of(&self, app: i32) -> Vec<Rect> {
        self.last_scan(app).map(|scan| scan.fields.clone()).unwrap_or_default()
    }

    /// Another scan, which never holds up a picture.
    pub fn look_through(&mut self, front: Option<i32>, windows: &[Window], now: Instant, looker: &mut impl Looker) {
        if self.awaited > 0 {
            return;
        }
        let behind = self.behind.next(front, windows, now);
        let is_old = |scan: &LastScan| now.duration_since(scan.at) >= AGAIN;
        let front = front.filter(|app| self.last_scan(*app).is_none_or(is_old));
        self.awaited = behind.len() + usize::from(front.is_some());
        if self.awaited > 0 {
            looker.send(Errand::Scan { front, behind });
        }
    }

    /// The keys go somewhere in this page. It does no harm only while a check
    /// says that it has no password field at all.
    fn hold_of(&mut self, page: Handle, now: Instant, looker: &mut impl Looker) -> Option<Hold> {
        let age = |last: Option<(Page, Instant)>| last.map(|(_, at)| now.duration_since(at));
        self.pages
            .retain(|known| known.is_checking || age(known.last).is_some_and(|age| age < FORGET));
        let known = self.pages.iter().position(|known| known.page.is(&*page));
        let at = known.unwrap_or_else(|| {
            self.pages.push(KnownPage {
                page: page.clone(),
                is_checking: false,
                last: None,
            });
            self.pages.len() - 1
        });
        let known = &mut self.pages[at];
        if !known.is_checking && age(known.last).is_none_or(|age| age >= AGAIN) {
            known.is_checking = true;
            looker.send(Errand::Check(page));
        }
        match known.last.filter(|(_, at)| now.duration_since(*at) < GOOD) {
            Some((Page::Clean, _)) => None,
            Some((Page::TooLarge, _)) => Some(Hold::PageTooLarge),
            Some((Page::HasPassword | Page::Unknown, _)) | None => Some(Hold::PageUnknown),
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use std::mem;

    use super::*;

    /// What a look through the app in front tells, when the pictures know all that can be read.
    pub(crate) fn found_in_front(app: i32, with_dots: &[Rect]) -> Found {
        Found::Fields {
            app,
            with_dots: with_dots.to_vec(),
            is_new: false,
        }
    }

    /// What a look through an app behind tells of one field.
    pub(crate) fn found_behind(app: i32, field: Rect, windows: &[Window]) -> Found {
        Found::Behind(app, Some(Placed::of(field, app, windows)))
    }

    /// Knows what a test told it, and keeps the errands it was given.
    pub(crate) struct FakeLooker {
        pub focus: Focus,
        pub open: Vec<Rect>,
        pub took: Duration,
        pub scopes: Vec<Scope>,
        /// What happens while it looks.
        pub meanwhile: Box<dyn Fn()>,
        errands: Vec<Errand>,
    }

    impl Default for FakeLooker {
        fn default() -> FakeLooker {
            FakeLooker {
                focus: Focus::Harmless,
                open: Vec::new(),
                took: Duration::ZERO,
                scopes: Vec::new(),
                meanwhile: Box::new(|| {}),
                errands: Vec::new(),
            }
        }
    }

    impl FakeLooker {
        /// Since the last time.
        pub fn given_out(&mut self) -> Vec<String> {
            let names = |errand| match errand {
                Errand::Scan { front, behind } => {
                    let front = front.map(|app| format!("scan {app}")).into_iter();
                    front
                        .chain(behind.iter().map(|app| format!("scan {app} behind")))
                        .collect()
                }
                Errand::Check(page) => vec![format!("check {}", page.text("AXTitle").unwrap())],
            };
            mem::take(&mut self.errands).into_iter().flat_map(names).collect()
        }
    }

    impl Looker for FakeLooker {
        fn look(&mut self, scope: Scope) -> Look {
            self.scopes.push(scope);
            (self.meanwhile)();
            Look {
                focus: self.focus.clone(),
                open: self.open.clone(),
                took: self.took,
            }
        }

        fn send(&mut self, errand: Errand) {
            self.errands.push(errand);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use dardo_system::testing::FakeElement;

    use super::testing::{FakeLooker, found_in_front};
    use super::*;

    const APP: i32 = 42;
    const FOCUSED: Rect = Rect::new(10.0, 20.0, 100.0, 22.0);
    const OTHER: Rect = Rect::new(50.0, 90.0, 80.0, 20.0);

    /// Pictures at moments a test chooses.
    struct Pictures {
        secrets: Secrets,
        start: Instant,
        looker: FakeLooker,
    }

    impl Pictures {
        fn new() -> Pictures {
            Pictures {
                secrets: Secrets::default(),
                start: Instant::now(),
                looker: FakeLooker::default(),
            }
        }

        fn at(&self, seconds: f64) -> Instant {
            self.start + Duration::from_secs_f64(seconds)
        }

        fn take(&mut self, seconds: f64, focus: Focus, app: i32) -> Result<Vec<Rect>, Hold> {
            self.take_old(seconds, seconds, focus, app)
        }

        fn take_old(&mut self, taken: f64, now: f64, focus: Focus, app: i32) -> Result<Vec<Rect>, Hold> {
            let (taken, now) = (self.at(taken), self.at(now));
            self.looker.focus = focus;
            self.secrets.verdict(Scope::App(app), &[], taken, now, &mut self.looker)
        }

        fn of_the_screen(&mut self, seconds: f64, front: i32, windows: &[Window]) -> Result<Vec<Rect>, Hold> {
            let (scope, now) = (Scope::Screen { front: Some(front) }, self.at(seconds));
            self.secrets.verdict(scope, windows, now, now, &mut self.looker)
        }

        fn scanned(&mut self, seconds: f64, app: i32, fields: &[Rect]) {
            self.secrets.learn(found_in_front(app, fields), self.at(seconds));
        }

        fn checked(&mut self, seconds: f64, page: &Handle, found: Page) {
            self.secrets.learn(Found::InPage(page.clone(), found), self.at(seconds));
        }

        fn given_out(&mut self) -> Vec<String> {
            self.looker.given_out()
        }
    }

    fn page(title: &str) -> Handle {
        FakeElement::new("AXWebArea").titled(title)
    }

    #[test]
    fn a_field_that_can_be_read_is_hidden_where_it_is_now_and_a_little_on_the_way_there() {
        let mut pictures = Pictures::new();
        let at = |y: f64| Rect::new(50.0, y, 80.0, 20.0);
        let mut take = |seconds: f64, taken: f64, open: &[Rect]| {
            pictures.looker.open = open.to_vec();
            pictures.take_old(taken, seconds, Focus::Harmless, APP)
        };
        assert_eq!(take(0.0, 0.0, &[at(300.0), OTHER]), Ok(vec![at(300.0), OTHER]));
        let from_there = Rect::new(50.0, 290.0, 80.0, 30.0);
        assert_eq!(take(0.125, 0.0625, &[at(290.0), OTHER]), Ok(vec![from_there, OTHER]));
        // Nothing scrolls all that way in no time.
        assert_eq!(take(0.2, 0.2, &[at(100.0), OTHER]), Ok(vec![at(100.0), OTHER]));
        let a_part = Rect::new(50.0, 100.0, 80.0, 520.0);
        assert_eq!(
            take(0.3125, 0.25, &[at(900.0), OTHER]),
            Ok(vec![Rect::new(50.0, 400.0, 80.0, 520.0), OTHER])
        );
        assert_eq!(take(0.375, 0.3125, &[at(100.0), OTHER]), Ok(vec![a_part, OTHER]));
        let still = take(0.4375, 0.375, &[at(100.0), OTHER]);
        assert_eq!(still, Ok(vec![at(100.0), OTHER]));
        // An older picture shows it where it was.
        assert_eq!(take(0.9, 0.6, &[at(40.0), OTHER]), Err(Hold::FocusUnknown));
        assert_eq!(take(1.0, 0.95, &[at(40.0)]), Ok(vec![at(40.0)]));
    }

    #[test]
    fn the_focused_field_is_hidden_at_once_and_the_others_after_a_scan() {
        let mut pictures = Pictures::new();
        assert_eq!(pictures.take(0.0, Focus::Password(FOCUSED), APP), Ok(vec![FOCUSED]));
        assert_eq!(pictures.take(0.1, Focus::Password(FOCUSED), APP), Ok(vec![FOCUSED]));
        assert_eq!(pictures.given_out(), ["scan 42"], "one at a time");
        pictures.scanned(0.2, APP, &[OTHER]);
        assert_eq!(
            pictures.take(0.3, Focus::Password(FOCUSED), APP),
            Ok(vec![FOCUSED, OTHER])
        );
        assert_eq!(pictures.take(0.4, Focus::Harmless, APP), Ok(vec![OTHER]));
        assert!(pictures.given_out().is_empty());
        assert_eq!(
            pictures.take(0.7, Focus::Harmless, APP),
            Ok(vec![OTHER]),
            "the old ones, until the new scan is done"
        );
        assert_eq!(pictures.given_out(), ["scan 42"]);
    }

    #[test]
    fn the_fields_of_one_app_are_never_those_of_another() {
        let mut pictures = Pictures::new();
        pictures.scanned(0.0, APP, &[OTHER]);
        assert_eq!(pictures.take(0.1, Focus::Harmless, 7), Ok(vec![]));
        assert_eq!(pictures.given_out(), ["scan 7"], "however new the other scan is");
    }

    #[test]
    fn a_form_behind_another_app_is_black_and_no_picture_waits_for_it() {
        const NOTES: i32 = 7;
        let window = |id: u32, pid: i32, area: Rect| Window {
            id,
            pid,
            owner: String::new(),
            layer: 0,
            area,
            alpha: 1.0,
        };
        let form = window(1, APP, Rect::new(0.0, 0.0, 400.0, 300.0));
        let mut pictures = Pictures::new();
        pictures.looker.open = vec![OTHER];
        assert_eq!(pictures.of_the_screen(0.0, APP, from_ref(&form)), Ok(vec![OTHER]));
        assert_eq!(pictures.given_out(), ["scan 42"]);
        pictures.looker.open = vec![];
        let windows = [window(2, NOTES, Rect::new(200.0, 0.0, 200.0, 300.0)), form];
        assert_eq!(
            pictures.of_the_screen(0.1, NOTES, &windows),
            Ok(vec![OTHER, OTHER]),
            "now, and just before"
        );
        assert!(pictures.given_out().is_empty(), "never two at once");
        pictures.scanned(0.2, APP, &[]);
        assert_eq!(pictures.of_the_screen(0.3, NOTES, &windows), Ok(vec![OTHER]));
        assert_eq!(pictures.given_out(), ["scan 7", "scan 42 behind"]);
        pictures.scanned(0.4, NOTES, &[]);
        assert_eq!(pictures.of_the_screen(0.9, NOTES, &windows), Ok(vec![OTHER]));
        assert!(pictures.given_out().is_empty(), "it has not answered yet");
        let now = pictures.at(1.0);
        pictures.secrets.learn(Found::Behind(APP, None), now);
        assert_eq!(
            pictures.of_the_screen(1.1, NOTES, &windows),
            Ok(vec![OTHER]),
            "it hangs"
        );
        assert_eq!(pictures.given_out(), ["scan 7"]);
        pictures.scanned(1.2, NOTES, &[]);
        assert_eq!(pictures.of_the_screen(1.4, NOTES, &windows), Ok(vec![OTHER]));
        assert_eq!(pictures.given_out(), ["scan 42 behind"], "once a second");
        let now = pictures.at(1.5);
        pictures.secrets.learn(Found::Behind(APP, Some(vec![])), now);
        assert_eq!(pictures.of_the_screen(1.6, NOTES, &windows), Ok(vec![]), "it is gone");
    }

    #[test]
    fn a_password_prompt_is_hidden_even_when_no_app_is_in_front() {
        let (mut secrets, mut looker) = (Secrets::default(), FakeLooker::default());
        looker.focus = Focus::Password(FOCUSED);
        let (nobody, now) = (Scope::Screen { front: None }, Instant::now());
        assert_eq!(secrets.verdict(nobody, &[], now, now, &mut looker), Ok(vec![FOCUSED]));
        assert!(looker.given_out().is_empty());
    }

    #[test]
    fn every_doubt_about_the_keys_holds_and_nothing_else_is_asked() {
        let mut pictures = Pictures::new();
        for hold in [Hold::FocusUnknown, Hold::AppIsBusy, Hold::NoBounds, Hold::NoAccess] {
            assert_eq!(pictures.take(0.0, Focus::Unsure(hold), APP), Err(hold));
        }
        assert_eq!(pictures.take(0.0, Focus::HiddenPage(APP), APP), Err(Hold::PageHidden));
        assert!(pictures.given_out().is_empty());
    }

    /// On a busy Mac an app needs half a second to say what has the keys, and
    /// what had them when the picture was taken is not in its answer.
    #[test]
    fn a_late_answer_counts_when_the_one_from_before_was_the_same() {
        const LATE: Result<Vec<Rect>, Hold> = Err(Hold::FocusUnknown);
        let mut pictures = Pictures::new();
        pictures.looker.took = Duration::from_millis(400);
        assert_eq!(
            pictures.take(0.0, Focus::Harmless, APP),
            LATE,
            "nobody knows what had them"
        );
        assert_eq!(
            pictures.take_old(0.3, 0.5, Focus::Harmless, APP),
            LATE,
            "it is from before"
        );
        assert_eq!(pictures.take(1.0, Focus::Harmless, APP), Ok(vec![]));
        // An app that did not answer at all takes nothing back.
        for hold in [Hold::FocusUnknown, Hold::AppIsBusy] {
            assert_eq!(pictures.take(1.5, Focus::Unsure(hold), APP), Err(hold));
            assert_eq!(pictures.take(2.0, Focus::Harmless, APP), Ok(vec![]), "{hold:?}");
        }

        assert_eq!(pictures.take(2.5, Focus::Password(FOCUSED), APP), LATE);
        assert_eq!(pictures.take(3.0, Focus::Password(FOCUSED), APP), Ok(vec![FOCUSED]));
        assert_eq!(pictures.take(3.5, Focus::Password(OTHER), APP), LATE, "it moved");
        assert_eq!(pictures.take(4.0, Focus::Harmless, APP), LATE, "it had them until now");
        assert_eq!(pictures.take(4.5, Focus::Harmless, APP), Ok(vec![]));
        assert_eq!(
            pictures.take(5.0, Focus::Unsure(Hold::NoBounds), APP),
            Err(Hold::NoBounds)
        );
        assert_eq!(pictures.take(5.5, Focus::Harmless, APP), LATE, "a password had them");
        assert_eq!(
            pictures.take(8.0, Focus::Harmless, APP),
            LATE,
            "nobody asked for too long"
        );
    }

    #[test]
    fn a_picture_that_waited_for_long_needs_an_answer_from_before_it() {
        let mut pictures = Pictures::new();
        assert_eq!(pictures.take_old(0.0, 0.1, Focus::Harmless, APP), Ok(vec![]));
        assert_eq!(
            pictures.take_old(0.2, 0.5, Focus::Password(FOCUSED), APP),
            Err(Hold::FocusUnknown)
        );
        assert_eq!(
            pictures.take_old(0.6, 0.9, Focus::Password(FOCUSED), APP),
            Ok(vec![FOCUSED])
        );
    }

    #[test]
    fn a_page_without_a_password_field_is_like_any_other_place() {
        let (mut pictures, page) = (Pictures::new(), page("mail"));
        pictures.looker.took = Duration::from_millis(400);
        let _ = pictures.take(0.0, Focus::Harmless, APP);
        assert_eq!(pictures.take(0.5, Focus::Harmless, APP), Ok(vec![]));
        let keys = || Focus::Page(page.clone());
        assert_eq!(pictures.take(1.0, keys(), APP), Err(Hold::PageUnknown));
        assert_eq!(
            pictures.take(1.5, Focus::Harmless, APP),
            Err(Hold::FocusUnknown),
            "a password field in it may have had them"
        );
        pictures.checked(1.9, &page, Page::Clean);
        assert_eq!(pictures.take(2.0, keys(), APP), Ok(vec![]));
        assert_eq!(pictures.take(2.5, Focus::Harmless, APP), Ok(vec![]));
    }

    #[test]
    fn a_page_holds_until_a_check_finds_no_password_field_in_it() {
        let (mut pictures, page) = (Pictures::new(), page("mail"));
        let keys = || Focus::Page(page.clone());
        assert_eq!(pictures.take(0.0, keys(), APP), Err(Hold::PageUnknown));
        assert_eq!(pictures.given_out(), ["check mail", "scan 42"]);
        assert_eq!(pictures.take(0.1, keys(), APP), Err(Hold::PageUnknown));
        assert!(pictures.given_out().is_empty(), "one check at a time");

        pictures.scanned(0.2, APP, &[OTHER]);
        pictures.checked(0.2, &page, Page::Clean);
        assert_eq!(pictures.take(0.3, keys(), APP), Ok(vec![OTHER]));
        assert!(pictures.given_out().is_empty());
        assert_eq!(
            pictures.take(0.7, keys(), APP),
            Ok(vec![OTHER]),
            "it is checked again meanwhile"
        );
        assert_eq!(pictures.given_out(), ["check mail", "scan 42"]);
        assert_eq!(pictures.take(1.1, keys(), APP), Ok(vec![OTHER]));
        assert_eq!(
            pictures.take(1.2, keys(), APP),
            Err(Hold::PageUnknown),
            "that check took too long"
        );
        pictures.checked(1.3, &page, Page::HasPassword);
        assert_eq!(pictures.take(1.4, keys(), APP), Err(Hold::PageUnknown));
    }

    #[test]
    fn every_other_result_of_a_check_holds() {
        let (mut pictures, page) = (Pictures::new(), page("mail"));
        for (found, hold) in [
            (Page::HasPassword, Hold::PageUnknown),
            (Page::Unknown, Hold::PageUnknown),
            (Page::TooLarge, Hold::PageTooLarge),
        ] {
            let _ = pictures.take(0.0, Focus::Page(page.clone()), APP);
            pictures.checked(0.0, &page, found);
            assert_eq!(pictures.take(0.1, Focus::Page(page.clone()), APP), Err(hold));
        }
    }

    #[test]
    fn the_check_of_one_page_says_nothing_of_another() {
        let (mut pictures, mail, bank) = (Pictures::new(), page("mail"), page("bank"));
        let _ = pictures.take(0.0, Focus::Page(mail.clone()), APP);
        pictures.checked(0.1, &mail, Page::Clean);
        assert_eq!(
            pictures.take(0.2, Focus::Page(bank.clone()), APP),
            Err(Hold::PageUnknown)
        );
        assert_eq!(pictures.given_out(), ["check mail", "scan 42", "check bank"]);
        assert_eq!(pictures.take(0.3, Focus::Page(mail.clone()), APP), Ok(vec![]));
        pictures.checked(0.3, &bank, Page::Clean);
        pictures.checked(0.3, &page("closed"), Page::Clean);
        assert_eq!(pictures.secrets.pages.len(), 2);
        let _ = pictures.take(11.0, Focus::Page(mail), APP);
        assert_eq!(
            pictures.secrets.pages.len(),
            1,
            "the other one has not been seen for long"
        );
    }
}
