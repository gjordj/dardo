//! The fields of the apps behind the one in front: a picture of the screen shows them, too, where no other window is over
//! them. They are known from when their app was in front, and after that from a look when something changes there. No
//! picture waits for one.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use dardo_system::{Desk, Handle, Rect, Unanswered, Window};

use super::Found;
use super::shown::Shown;
use crate::closed::{left_of, shows_something};

/// How long from a look at one of these apps to the next look, which is at another one.
const AGAIN: Duration = Duration::from_secs(1);
/// So often is an app looked through after a change in its windows: what it says of a page can come later than the page.
const LOOKS: usize = 5;
/// So many are kept. Whoever has no window now goes first.
const MOST: usize = 64;

/// A field in a window: it goes where that goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    window: u32,
    /// From the corner of the window.
    area: Rect,
}

impl Placed {
    /// In each window of that app that has its middle: which of them is its own nobody says. One that is in none counts
    /// for the front one.
    pub(super) fn of(field: Rect, app: i32, windows: &[Window]) -> Vec<Placed> {
        let is_its = |window: &&Window| window.pid == app && shows_something(window);
        let has_it = |window: &&Window| window.area.contains(field.center());
        let its_own = || windows.iter().filter(is_its);
        let in_none = its_own().next().filter(|_| !its_own().any(|window| has_it(&window)));
        let within = its_own().filter(has_it).chain(in_none);
        within.map(|window| Placed::in_window(field, window)).collect()
    }

    fn in_window(field: Rect, window: &Window) -> Placed {
        Placed {
            window: window.id,
            area: Rect::new(field.x - window.area.x, field.y - window.area.y, field.w, field.h),
        }
    }

    /// What is to see of it.
    fn seen(self, windows: &[Window]) -> Vec<Rect> {
        let Some(at) = windows.iter().position(|window| window.id == self.window) else {
            return vec![];
        };
        let (window, field) = (windows[at].area, self.area);
        let there = Rect::new(window.x + field.x, window.y + field.y, field.w, field.h);
        // What a page has scrolled away is nowhere.
        let there = there.common(window).into_iter();
        there.flat_map(|there| left_of(there, &windows[..at])).collect()
    }
}

/// Looks through an app behind. `look` finds the fields with dots.
pub(super) fn look(app: &Handle, desk: &dyn Desk, shown: &Shown, look: impl FnOnce(&Handle) -> Vec<Rect>) -> Found {
    let pid = app.pid();
    // One question first: all of them would take long when it hangs, and the app in front waits for its turn.
    if let Some(Err(Unanswered::NoReply)) = app.ask(&["AXRole"]).first() {
        return Found::Behind(pid, None);
    }
    let with_dots = look(app);
    let fields = shown.open(app).map(|open| {
        let (fields, windows) = (with_dots.into_iter().chain(open), desk.windows());
        fields.flat_map(|field| Placed::of(field, pid, &windows)).collect()
    });
    Found::Behind(pid, fields.ok())
}

#[derive(Default)]
pub(super) struct Behind {
    /// The one that was looked through last is the last one.
    known: Vec<Known>,
    /// The windows of those that were looked through, also of the one in front.
    looked_at: BTreeSet<u32>,
    looked: Option<Instant>,
    /// Those of the picture before.
    windows: Vec<Window>,
}

struct Known {
    app: i32,
    fields: Vec<Placed>,
    /// So many are left until something changes there. Most windows behind are still, and nobody asks them for ever.
    looks: usize,
}

impl Behind {
    /// Whom to look through now: all with a window that is new, or else one of those that changed, in turn.
    pub fn next(&mut self, front: Option<i32>, windows: &[Window], now: Instant) -> Vec<i32> {
        let apps = behind(front, windows);
        let is_new = |window: &&Window| window.is_ordinary() && !self.looked_at.contains(&window.id);
        let with_new: Vec<i32> = windows.iter().filter(is_new).map(|window| window.pid).collect();
        let mut next: Vec<i32> = apps.iter().copied().filter(|app| with_new.contains(app)).collect();
        if next.is_empty() && self.looked.is_none_or(|looked| now.duration_since(looked) >= AGAIN) {
            let turns = self.known.iter().filter(|known| apps.contains(&known.app));
            next.extend(turns.filter(|known| known.looks > 0).map(|known| known.app).take(1));
        }
        if !next.is_empty() {
            self.looked = Some(now);
        }
        let is_looked_at = |window: &&Window| apps.contains(&window.pid);
        self.looked_at = windows.iter().filter(is_looked_at).map(|window| window.id).collect();
        next
    }

    /// A picture is not as the one before it in that place.
    pub fn changed(&mut self, place: Rect) {
        let windows = &self.windows;
        let is_to_see = |(at, window): (usize, &Window)| {
            let part = window.area.common(place).into_iter();
            part.flat_map(|part| left_of(part, &windows[..at])).next().is_some()
        };
        for known in &mut self.known {
            let its_own = windows.iter().enumerate();
            let mut its_own = its_own.filter(|(_, window)| window.pid == known.app && window.is_ordinary());
            if its_own.any(is_to_see) {
                known.looks = LOOKS;
            }
        }
    }

    /// `None`: it did not say. What was known still counts, and that was no look.
    pub fn saw(&mut self, app: i32, fields: Option<Vec<Placed>>) {
        let before = self.forget(app);
        let looks = before.as_ref().map_or(LOOKS, |before| before.looks);
        let looks = looks.saturating_sub(usize::from(fields.is_some()));
        let fields = fields.or(before.map(|before| before.fields));
        self.keep(app, fields.unwrap_or_default(), looks);
    }

    fn forget(&mut self, app: i32) -> Option<Known> {
        let known = self.known.iter().position(|known| known.app == app)?;
        Some(self.known.remove(known))
    }

    fn keep(&mut self, app: i32, fields: Vec<Placed>, looks: usize) {
        self.known.push(Known { app, fields, looks });
        if self.known.len() > MOST {
            let is_there = |known: &Known| self.windows.iter().any(|window| window.pid == known.app);
            let gone = self.known.iter().position(|known| !is_there(known));
            self.known.remove(gone.unwrap_or(0));
        }
    }

    /// Those of the app in front, for when it is behind another. `is_whole`: it was looked through.
    pub fn saw_in_front(&mut self, app: i32, is_whole: bool, fields: &[Rect], windows: &[Window]) {
        let its_own = windows.iter().filter(|window| is_whole && window.pid == app);
        self.looked_at.extend(its_own.map(|window| window.id));
        let fields = fields.iter().flat_map(|field| Placed::of(*field, app, windows));
        self.forget(app);
        self.keep(app, fields.collect(), LOOKS);
    }

    /// Where they are in a picture with these windows. One of them can have moved since it was taken: where they were in
    /// the picture before counts as well.
    pub fn seen(&mut self, front: Option<i32>, windows: &[Window]) -> Vec<Rect> {
        let known = self.known.iter().filter(|known| Some(known.app) != front);
        let fields: Vec<Placed> = known.flat_map(|known| known.fields.iter().copied()).collect();
        let seen_in = |windows: &[Window]| fields.iter().flat_map(|field| field.seen(windows)).collect::<Vec<_>>();
        let mut seen = seen_in(windows);
        if self.windows != windows {
            seen.extend(seen_in(&self.windows));
            self.windows = windows.to_vec();
        }
        seen
    }
}

/// The apps behind that one of which there is something to see, the nearest first.
fn behind(front: Option<i32>, windows: &[Window]) -> Vec<i32> {
    let mut apps = vec![];
    for (at, window) in windows.iter().enumerate() {
        let is_another = Some(window.pid) != front && !apps.contains(&window.pid);
        if is_another && window.is_ordinary() && !left_of(window.area, &windows[..at]).is_empty() {
            apps.push(window.pid);
        }
    }
    apps
}

#[cfg(test)]
mod tests {
    use dardo_system::testing::{FakeDesk, FakeElement};

    use super::*;

    const FORM: i32 = 10;
    const NOTES: i32 = 11;
    const MAIL: i32 = 12;
    /// In the window of the form.
    const NUMBER: Rect = Rect::new(120.0, 140.0, 200.0, 20.0);

    fn window(id: u32, pid: i32, area: Rect) -> Window {
        Window {
            id,
            pid,
            owner: String::new(),
            layer: 0,
            area,
            alpha: 1.0,
        }
    }

    fn form() -> Window {
        window(1, FORM, Rect::new(100.0, 100.0, 400.0, 300.0))
    }

    /// The form was in front, and a picture showed it.
    fn after_the_form(fields: &[Rect]) -> Behind {
        let mut behind = Behind::default();
        behind.saw_in_front(FORM, true, fields, &[form()]);
        let seen = behind.seen(Some(FORM), &[form()]);
        assert!(seen.is_empty(), "whoever takes the picture asks the app in front");
        behind
    }

    #[test]
    fn a_field_stays_black_behind_another_app_and_what_is_over_it_does_not() {
        let mut behind = after_the_form(&[NUMBER]);
        let over = window(2, NOTES, Rect::new(220.0, 0.0, 400.0, 300.0));
        let windows = [over, form()];
        let left = Rect::new(120.0, 140.0, 100.0, 20.0);
        assert_eq!(
            behind.seen(Some(NOTES), &windows),
            [left, NUMBER],
            "the picture can be from before"
        );
        assert_eq!(behind.seen(Some(NOTES), &windows), [left]);
        let covers_it = [window(2, NOTES, Rect::new(0.0, 0.0, 900.0, 900.0)), form()];
        behind.seen(Some(NOTES), &covers_it);
        assert!(behind.seen(Some(NOTES), &covers_it).is_empty());
        let glass = Window {
            alpha: 0.9,
            ..covers_it[0].clone()
        };
        behind.seen(Some(NOTES), &[glass.clone(), form()]);
        assert_eq!(
            behind.seen(Some(NOTES), &[glass, form()]),
            [NUMBER],
            "one looks through"
        );
    }

    #[test]
    fn it_goes_where_its_window_goes_and_is_no_larger_than_that() {
        let (low, away) = (Rect::new(120.0, 390.0, 50.0, 20.0), Rect::new(120.0, 500.0, 50.0, 20.0));
        let mut behind = after_the_form(&[NUMBER, low, away]);
        let mut seen = |windows: &[Window]| {
            behind.seen(Some(NOTES), windows);
            behind.seen(Some(NOTES), windows)
        };
        let half = Rect::new(120.0, 390.0, 50.0, 10.0);
        assert_eq!(seen(&[form()]), [NUMBER, half]);
        let moved = window(1, FORM, Rect::new(130.0, 90.0, 400.0, 300.0));
        let there = [
            Rect::new(150.0, 130.0, 200.0, 20.0),
            Rect::new(150.0, 380.0, 50.0, 10.0),
        ];
        assert_eq!(seen(&[moved]), there);
        assert!(seen(&[]).is_empty());
        assert_eq!(seen(&[form()]), [NUMBER, half], "it is back");
    }

    #[test]
    fn a_new_one_is_looked_through_at_once_and_the_others_in_turn() {
        let start = Instant::now();
        let mut windows = vec![
            window(3, MAIL, Rect::new(0.0, 0.0, 200.0, 200.0)),
            window(2, NOTES, Rect::new(150.0, 0.0, 200.0, 200.0)),
            form(),
        ];
        let mut behind = Behind::default();
        let mut next = |seconds: f64, windows: &[Window]| {
            let next = behind.next(Some(MAIL), windows, start + Duration::from_secs_f64(seconds));
            for app in &next {
                behind.saw(*app, Some(vec![]));
            }
            next
        };
        assert_eq!(next(0.0, &windows), [NOTES, FORM]);
        assert!(next(0.9, &windows).is_empty());
        assert_eq!(next(1.0, &windows), [NOTES]);
        assert_eq!(next(2.0, &windows), [FORM]);
        assert_eq!(next(3.0, &windows), [NOTES]);
        windows.insert(1, window(4, 13, Rect::new(300.0, 0.0, 100.0, 100.0)));
        assert_eq!(next(3.1, &windows), [13]);
        windows.push(window(5, NOTES, Rect::new(600.0, 0.0, 100.0, 100.0)));
        assert_eq!(next(3.2, &windows), [NOTES], "it has another window");
        assert!(next(3.3, &windows).is_empty());
        assert!(next(9.0, &windows[..1]).is_empty(), "none is behind");
        assert_eq!(next(9.1, &windows), [13, NOTES, FORM], "they are back");
    }

    #[test]
    fn a_field_of_two_windows_that_lie_over_each_other_is_black_when_the_upper_one_goes() {
        let upper = window(6, FORM, Rect::new(110.0, 110.0, 400.0, 300.0));
        let mut behind = Behind::default();
        behind.saw_in_front(FORM, true, &[NUMBER], &[upper.clone(), form()]);
        assert_eq!(behind.seen_twice(&[upper, form()]), [NUMBER]);
        assert_eq!(behind.seen_twice(&[form()]), [NUMBER]);
    }

    #[test]
    fn an_app_that_nobody_looked_through_while_it_was_in_front_is_new() {
        let start = Instant::now();
        let beside = window(2, NOTES, Rect::new(600.0, 0.0, 200.0, 200.0));
        for (is_whole, looked_through) in [(true, vec![]), (false, vec![FORM])] {
            let mut behind = Behind::default();
            assert_eq!(behind.next(Some(FORM), &[form(), beside.clone()], start), [NOTES]);
            behind.saw_in_front(FORM, is_whole, &[], &[form(), beside.clone()]);
            behind.saw(NOTES, None);
            let soon = start + Duration::from_millis(100);
            assert_eq!(
                behind.next(Some(NOTES), &[beside.clone(), form()], soon),
                looked_through
            );
        }
    }

    #[test]
    fn whoever_shows_nothing_behind_is_not_looked_through() {
        let (all, corner) = (Rect::new(0.0, 0.0, 900.0, 900.0), Rect::new(800.0, 800.0, 200.0, 200.0));
        let icon = Window {
            layer: 25,
            ..window(5, 14, corner)
        };
        let windows = [icon, window(3, MAIL, all), form(), window(2, NOTES, corner)];
        assert_eq!(super::behind(Some(MAIL), &windows), [NOTES]);
        assert_eq!(super::behind(None, &windows), [MAIL, NOTES]);
    }

    #[test]
    fn a_window_where_nothing_changes_is_not_looked_through_for_ever() {
        let start = Instant::now();
        let place = |n: u32| Rect::new(100.0 * f64::from(n), 0.0, 50.0, 50.0);
        let windows: Vec<_> = (0..3).map(|n| window(n, 20 + n as i32, place(n))).collect();
        let mut behind = Behind::default();
        behind.seen(None, &windows);
        let mut looks = |change: Option<Rect>, from: u64| {
            change.into_iter().for_each(|place| behind.changed(place));
            let looks = (from..from + 100).flat_map(|seconds| {
                let next = behind.next(None, &windows, start + Duration::from_secs(seconds));
                next.iter().for_each(|app| behind.saw(*app, Some(vec![])));
                next
            });
            looks.collect::<Vec<_>>()
        };
        assert_eq!(looks(None, 0), [20, 21, 22].repeat(LOOKS));
        assert!(looks(None, 100).is_empty());
        let around = Rect::new(140.0, 10.0, 500.0, 500.0);
        assert_eq!(looks(Some(around), 200), [21, 22].repeat(LOOKS));
        assert!(
            looks(Some(Rect::new(160.0, 10.0, 20.0, 20.0)), 300).is_empty(),
            "beside them"
        );
    }

    #[test]
    fn a_change_in_the_window_over_it_is_none_of_its_own() {
        let over = window(2, NOTES, Rect::new(200.0, 0.0, 900.0, 900.0));
        let mut behind = after_the_form(&[NUMBER]);
        behind.seen_twice(&[over, form()]);
        for _ in 0..LOOKS {
            behind.saw(FORM, Some(vec![]));
        }
        for (place, looks) in [(Rect::new(300.0, 150.0, 90.0, 20.0), 0), (NUMBER, LOOKS)] {
            behind.changed(place);
            assert_eq!(behind.known[0].looks, looks, "{place:?}");
        }
    }

    #[test]
    fn what_was_known_of_an_app_counts_while_it_hangs() {
        let (desk, shown) = (FakeDesk::new(), Shown::new());
        desk.open_window(1, FORM, form().area);
        let look = |app: &Handle| match super::look(app, &desk, &shown, |_| vec![NUMBER]) {
            Found::Behind(FORM, fields) => fields,
            _ => panic!("of that app"),
        };
        let app = FakeElement::new("AXApplication").of(FORM);
        let its_own: Handle = app.clone();
        let mut behind = Behind::default();
        behind.saw(FORM, look(&its_own));
        let _ = app.silent_on("AXRole", Unanswered::NoReply);
        assert_eq!(look(&its_own), None);
        let looks = behind.known[0].looks;
        behind.saw(FORM, look(&its_own));
        assert_eq!(behind.seen_twice(&[form()]), [NUMBER]);
        assert_eq!(behind.known[0].looks, looks, "it is asked again");
    }

    #[test]
    fn a_window_that_is_there_is_not_forgotten_for_many_that_are_gone() {
        let mut behind = after_the_form(&[NUMBER]);
        behind.seen_twice(&[form()]);
        for app in 0..2 * MOST as i32 {
            behind.saw(100 + app, Some(vec![]));
        }
        assert_eq!(behind.seen_twice(&[form()]), [NUMBER]);
        assert_eq!(behind.known.len(), MOST);
    }

    impl Behind {
        /// In a picture of windows that stay where they are.
        fn seen_twice(&mut self, windows: &[Window]) -> Vec<Rect> {
            self.seen(None, windows);
            self.seen(None, windows)
        }
    }
}
