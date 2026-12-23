//! What the apps have open: their windows and the tabs in them, by their names.

use std::iter;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use freefall_system::{App, Desk, Handle};

use crate::tabs::{AppWindow, Tab, windows_of};
use crate::web::browser_windows_of;

/// How long an app may take to tell its windows and tabs.
const TELLS_WITHIN: Duration = Duration::from_millis(400);

/// How much later its last answer may come.
const LAST_ANSWER: Duration = Duration::from_millis(200);

/// What an app has open.
pub struct Open {
    pub app: App,
    pub windows: Vec<AppWindow>,
}

/// A tab, or a window by itself.
pub struct Goal<'a> {
    pub window: &'a Handle,
    pub name: &'a str,
    pub tab: Option<&'a Tab>,
    /// Where it is in its bar, when that was all they said.
    pub place: Option<usize>,
}

/// Of all windows and tabs, each once, as they were used last. `only`: of this
/// app and of no other.
pub fn names_open_now(desk: &dyn Desk, only: Option<i32>) -> Vec<String> {
    let open = what_is_open(desk, apps_by_use(desk, only), |_| false);
    let names = names(open.iter().flat_map(|open| &open.windows));
    names.into_iter().map(str::to_owned).collect()
}

/// The app in front, then the others as they were used last: that is how their
/// windows lie. Those that have none on the screens come at the end.
pub fn apps_by_use(desk: &dyn Desk, only: Option<i32>) -> Vec<App> {
    let mut apps = desk.apps();
    if let Some(only) = only {
        apps.retain(|app| app.pid == only);
        return apps;
    }
    let ordinary = desk.windows().into_iter().filter(|window| window.layer == 0);
    let front = desk.front().map(|app| app.pid);
    let used: Vec<i32> = front.into_iter().chain(ordinary.map(|window| window.pid)).collect();
    let place = |app: &App| used.iter().position(|pid| *pid == app.pid);
    let own = std::process::id() as i32;
    apps.retain(|app| app.pid != own && (app.in_dock || place(app).is_some()));
    apps.sort_by_key(|app| place(app).unwrap_or(usize::MAX));
    apps
}

/// Nobody waits for the others when an app has a name that is `enough`.
pub fn what_is_open(desk: &dyn Desk, apps: Vec<App>, enough: impl Fn(&str) -> bool) -> Vec<Open> {
    let is_enough = |app: &App, windows: &[AppWindow]| goals(app, windows).any(|goal| enough(goal.name));
    all_at_once(desk, apps, windows_of, is_enough)
}

/// The same of browsers, with the page that each window shows. `enough`: by the
/// address of such a page.
pub fn what_browsers_show(desk: &dyn Desk, browsers: Vec<App>, enough: impl Fn(&str) -> bool) -> Vec<Open> {
    let shows = |window: &AppWindow| window.page.as_deref().is_some_and(&enough);
    all_at_once(desk, browsers, browser_windows_of, |_, windows| {
        windows.iter().any(shows)
    })
}

/// All apps are asked at once. Nobody waits for the others when one has
/// `enough`, and none before it has, and an app that hangs has nothing.
fn all_at_once(
    desk: &dyn Desk,
    apps: Vec<App>,
    windows_of: fn(&Handle, Instant) -> Vec<AppWindow>,
    enough: impl Fn(&App, &[AppWindow]) -> bool,
) -> Vec<Open> {
    let until = Instant::now() + TELLS_WITHIN;
    let (told, heard) = channel();
    for (i, app) in apps.iter().enumerate() {
        let (app, told) = (desk.glance(app.pid), told.clone());
        // Nobody listens any more when it takes too long.
        thread::spawn(move || told.send((i, windows_of(&app, until))));
    }
    drop(told);
    let mut known: Vec<Option<Vec<AppWindow>>> = apps.iter().map(|_| None).collect();
    let left = || (until + LAST_ANSWER).saturating_duration_since(Instant::now());
    while let Ok((i, windows)) = heard.recv_timeout(left()) {
        known[i] = Some(windows);
        let mut first = iter::zip(&apps, &known).map_while(|(app, windows)| Some((app, windows.as_ref()?)));
        if first.any(|(app, windows)| enough(app, windows)) {
            break;
        }
    }
    let known = known.into_iter().map(Option::unwrap_or_default);
    iter::zip(apps, known)
        .map(|(app, windows)| Open { app, windows })
        .collect()
}

/// As they were used last, as far as can be known: of a window the tab that is
/// on. The windows come after the tabs, since most are called as one in them,
/// and then the front one as that of its app: few have its name.
pub fn goals<'a>(app: &'a App, windows: &'a [AppWindow]) -> impl Iterator<Item = Goal<'a>> {
    let tabs = windows.iter().flat_map(|AppWindow { window, tabs, .. }| {
        let (on, off): (Vec<&Tab>, Vec<&Tab>) = tabs.iter().partition(|tab| tab.is_on == Some(true));
        let tabs = on.into_iter().chain(off);
        tabs.map(move |tab| Goal {
            window,
            name: &tab.name,
            tab: Some(tab),
            place: None,
        })
    });
    let by_itself = |AppWindow { window, .. }: &'a AppWindow, name: &'a str| Goal {
        window,
        name,
        tab: None,
        place: None,
    };
    let own = windows.iter().map(move |window| by_itself(window, &window.name));
    let of_the_app = windows.first().map(|window| by_itself(window, &app.name));
    tabs.chain(own).chain(of_the_app)
}

/// Each once: of a window its tabs, or its own when it has none.
pub fn names<'a>(windows: impl IntoIterator<Item = &'a AppWindow>) -> Vec<&'a str> {
    let mut names = Vec::new();
    for window in windows {
        let own = window.tabs.is_empty().then_some(&*window.name);
        for name in window.tabs.iter().map(|tab| &*tab.name).chain(own) {
            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use freefall_system::Mac;

    use super::*;
    use crate::testing::NoWindows;
    use crate::web::field_with;
    use crate::workspace::{MacWorkspace, Workspace};

    /// With the apps of this Mac. It prints how many there are and no name:
    /// `cargo test --release -p freefall-hands -- --ignored --nocapture browsers`
    #[test]
    #[ignore = "reads the browsers of this Mac, to measure"]
    fn asking_the_browsers_for_their_pages() {
        let desk = Arc::new(Mac);
        let mac = MacWorkspace::new(desk.clone(), Box::new(NoWindows));
        for _ in 0..10 {
            let start = Instant::now();
            let mut apps = apps_by_use(&*desk, None);
            let (all, listed) = (apps.len(), start.elapsed());
            let start = Instant::now();
            apps.retain(|app| app.path.as_ref().is_some_and(|path| mac.is_browser(path)));
            let (browsers, chosen) = (apps.len(), start.elapsed());
            let start = Instant::now();
            let open = what_browsers_show(&*desk, apps, |_| false);
            let asked = start.elapsed();
            let windows = || open.iter().flat_map(|open| &open.windows);
            let pages = windows().filter(|window| window.page.is_some()).count();
            let tabs: usize = windows().map(|window| window.tabs.len()).sum();
            println!("{all} apps: {listed:?}, {browsers} browsers: {chosen:?}");
            // Where the next link of a site can go into the same tab.
            let has_the_field = |window: &&AppWindow| {
                let page = window.page.as_deref();
                page.is_some_and(|page| field_with(page, &window.window, Instant::now() + TELLS_WITHIN).is_some())
            };
            let fields = windows().filter(has_the_field).count();
            let all = windows().count();
            println!("{all} windows, {pages} pages, {fields} fields with their address, {tabs} tabs: {asked:?}");
        }
    }
}
