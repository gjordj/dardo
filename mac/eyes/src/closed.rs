//! The apps that Dardo does not look into, and what of their windows is there to see: a picture is black there.

use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

use dardo_lines::closed::{is_called_closed, is_closed_app, is_closed_page};
use dardo_protocol::brain::{AxElement, Hidden};
use dardo_system::{Desk, Handle, Rect, Window};

use crate::elements::bundle_of;

/// A program that has just started has a window before the system lists it.
const STARTS_WITHIN: Duration = Duration::from_secs(5);
/// To list all apps takes some milliseconds.
const AGAIN: Duration = Duration::from_secs(1);

/// Which of the apps with a window are. Each is asked for once, and not with each picture.
#[derive(Default)]
pub(crate) struct Closed {
    known: HashMap<i32, Is>,
    asked: Option<Instant>,
}

#[derive(Clone, Copy)]
enum Is {
    Known(bool),
    /// The system does not list it. It has a window since then.
    Unlisted(Instant),
}

impl Closed {
    pub fn among(&mut self, windows: &[Window], desk: &dyn Desk, now: Instant) -> BTreeSet<i32> {
        let with_a_window = || windows.iter().filter(|window| shows_something(window));
        let apps: BTreeSet<i32> = with_a_window().map(|window| window.pid).collect();
        // Another app can get its number later.
        self.known.retain(|app, _| apps.contains(app));
        let is_new = apps.iter().any(|app| !self.known.contains_key(app));
        let starts = |is: &Is| matches!(is, Is::Unlisted(since) if now.duration_since(*since) < STARTS_WITHIN);
        let is_due = self.asked.is_none_or(|asked| now.duration_since(asked) >= AGAIN);
        if is_new || is_due && self.known.values().any(starts) {
            self.asked = Some(now);
            for app in &apps {
                self.known.entry(*app).or_insert(Is::Unlisted(now));
            }
            for app in desk.apps().into_iter().filter(|app| apps.contains(&app.pid)) {
                let is_one = app.bundle.as_deref().is_some_and(is_closed_app);
                self.known.insert(app.pid, Is::Known(is_one));
            }
        }
        let is_closed = |window: &&Window| match self.known.get(&window.pid) {
            Some(Is::Known(is_one)) => *is_one,
            _ => is_called_closed(&window.owner),
        };
        with_a_window().filter(is_closed).map(|window| window.pid).collect()
    }
}

/// Some apps keep a window that nobody can see, and an icon in the menu bar shows nothing.
pub(crate) fn shows_something(window: &Window) -> bool {
    window.is_visible() && !window.is_icon()
}

/// What is to see of the windows of these apps, behind those of others.
pub(crate) fn seen_of(apps: &BTreeSet<i32>, windows: &[Window]) -> Vec<Rect> {
    let closed = windows.iter().enumerate();
    let closed = closed.filter(|(_, window)| apps.contains(&window.pid) && shows_something(window));
    let over = |n: usize| windows[..n].iter().filter(|window| !apps.contains(&window.pid));
    closed.flat_map(|(n, window)| left_of(window.area, over(n))).collect()
}

/// What these windows over it leave to see of a place. What Dardo shows over the screen covers nothing.
pub(crate) fn left_of<'a>(place: Rect, over: impl IntoIterator<Item = &'a Window>) -> Vec<Rect> {
    let covers = |window: &&Window| window.is_ordinary() && window.alpha >= 1.0;
    let over = over.into_iter().filter(covers);
    over.fold(vec![place], |left, over| {
        left.into_iter().flat_map(|part| part.without(over.area)).collect()
    })
}

pub fn is_closed(desk: &dyn Desk, app: i32) -> bool {
    bundle_of(desk, app).is_some_and(|bundle| is_closed_app(&bundle))
}

/// All that is told of such an app. `None`: it is another one.
pub(crate) fn closed(desk: &dyn Desk, app: i32) -> Option<AxElement> {
    let bundle = bundle_of(desk, app).filter(|bundle| is_closed_app(bundle))?;
    Some(AxElement {
        role: "AXWindow".into(),
        title: desk.running(app).map(|app| app.name),
        app: Some(bundle),
        hidden: Some(Hidden::Filled),
        ..AxElement::default()
    })
}

/// Whether that page of a browser is one of its own for passwords or cards.
pub(crate) fn is_a_closed_page(page: &Handle) -> bool {
    page.text("AXURL").is_some_and(|address| is_closed_page(&address))
}

#[cfg(test)]
mod tests {
    use dardo_system::testing::FakeDesk;

    use super::*;

    const KEEPER: i32 = 10;
    const NOTES: i32 = 11;
    const LATE: i32 = 12;

    fn window(pid: i32, layer: i64, area: Rect) -> Window {
        Window {
            id: 1,
            pid,
            owner: String::new(),
            layer,
            area,
            alpha: 1.0,
        }
    }

    fn desk() -> FakeDesk {
        let desk = FakeDesk::new();
        desk.open_app(KEEPER, "Bitwarden", "com.bitwarden.desktop");
        desk.open_app(NOTES, "Notes", "com.apple.Notes");
        desk
    }

    #[test]
    fn only_what_is_to_see_of_such_an_app_is_black() {
        let whole = Rect::new(100.0, 100.0, 400.0, 300.0);
        let over = Rect::new(300.0, 0.0, 600.0, 250.0);
        let keeper = window(KEEPER, 0, whole);
        let apps = [KEEPER].into();
        assert_eq!(seen_of(&apps, std::slice::from_ref(&keeper)), [whole]);
        let below = Rect::new(100.0, 250.0, 400.0, 150.0);
        let left = Rect::new(100.0, 100.0, 200.0, 150.0);
        assert_eq!(seen_of(&apps, &[window(NOTES, 0, over), keeper.clone()]), [below, left]);
        assert_eq!(
            seen_of(&apps, &[keeper.clone(), window(NOTES, 0, over)]),
            [whole],
            "in front"
        );
        let covers_it_all = Rect::new(0.0, 0.0, 900.0, 900.0);
        assert!(seen_of(&apps, &[window(NOTES, 0, covers_it_all), keeper.clone()]).is_empty());
        let glass = Window {
            alpha: 0.9,
            ..window(NOTES, 0, covers_it_all)
        };
        let nobody_sees_it = Window {
            alpha: 0.0,
            ..window(KEEPER, 0, covers_it_all)
        };
        assert!(seen_of(&apps, &[nobody_sees_it]).is_empty());
        let banner = window(NOTES, 25, covers_it_all);
        assert_eq!(seen_of(&apps, &[glass, banner, keeper]), [whole], "one looks through");
        assert!(seen_of(&BTreeSet::new(), &[window(KEEPER, 0, whole)]).is_empty());
    }

    #[test]
    fn an_app_is_asked_for_once_and_one_that_starts_is_not_missed() {
        let (desk, start) = (desk(), Instant::now());
        let at = |seconds: f64| start + Duration::from_secs_f64(seconds);
        let place = Rect::new(0.0, 0.0, 100.0, 100.0);
        let mut closed = Closed::default();
        let icon = window(KEEPER, 25, place);
        assert!(
            closed
                .among(&[icon, window(NOTES, 0, place)], &desk, at(0.0))
                .is_empty()
        );
        let mut all = vec![window(KEEPER, 0, place), window(NOTES, 0, place)];
        assert_eq!(closed.among(&all, &desk, at(0.1)), [KEEPER].into());
        all.push(window(LATE, 0, place));
        assert_eq!(closed.among(&all, &desk, at(0.2)), [KEEPER].into());
        desk.open_app(LATE, "Contraseñas", "com.apple.Passwords");
        assert_eq!(closed.among(&all, &desk, at(1.3)), [KEEPER, LATE].into());
        // By its name, until the system lists it.
        let unlisted = Window {
            owner: "1Password".into(),
            ..window(13, 0, place)
        };
        assert_eq!(closed.among(&[unlisted], &desk, at(1.4)), [13].into());
    }

    #[test]
    fn of_such_an_app_only_its_name_is_told() {
        let told = closed(&desk(), KEEPER).unwrap();
        assert_eq!(
            (told.title.as_deref(), told.hidden),
            (Some("Bitwarden"), Some(Hidden::Filled))
        );
        assert!(!is_closed(&desk(), NOTES) && !is_closed(&desk(), 99));
    }
}
