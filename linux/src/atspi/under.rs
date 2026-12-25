//! What a click at a place would press.

use dardo_console::plan::Mapping;
use dardo_console::privacy::{AxNode, ProcessProbe, TargetBinding};

use super::around::{outwards, tell};
use super::roles::{ROLE_PAGE_TAB_LIST, ROLE_PANEL, has_state, state};
use super::{MAX_DEPTH, NodeInfo, ObjRef, Source, role_of};

/// How far out from what is at a place the one that takes a click there is: an
/// icon in a button, a text in a link.
const TAKES: usize = 4;
/// By how many pixels an app can be wrong about its own window: a border.
const BORDER: i64 = 4;

/// A window as the screen has it, each `[x, y, w, h]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub owner: TargetBinding,
    /// What its app draws in it, without the frame and the shadow.
    pub inside: [i32; 4],
    /// All of it.
    pub whole: [i32; 4],
}

/// A place as an app says it: on the screen, or in its window when it does not
/// know where that is.
struct Said {
    place: [i32; 2],
    in_window: bool,
}

impl Shown {
    fn said(&self, [x, y]: [i32; 2], top: &NodeInfo) -> Said {
        let [left, top_edge, ..] = self.inside;
        match top.in_window {
            Some(_) => Said {
                place: [x - left, y - top_edge],
                in_window: true,
            },
            None => Said {
                place: [x, y],
                in_window: false,
            },
        }
    }

    /// Where on the screen an element of it is.
    pub fn place_of(&self, info: &NodeInfo) -> Option<[i32; 4]> {
        let [left, top, ..] = self.inside;
        match info.in_window {
            Some([x, y, w, h]) => Some([left.saturating_add(x), top.saturating_add(y), w, h]),
            None => info.extents,
        }
    }

    /// Whether an app means this window: all that is in the frame, and nothing
    /// beyond it. One that counts in larger pixels than the screen does not,
    /// and what it says of a place is about another one.
    fn is_meant(&self, info: &NodeInfo) -> bool {
        let told = self.place_of(info);
        told.is_some_and(|told| holds(told, self.inside) && holds(self.whole, told))
    }
}

/// Whether all of the second lies in the first, but for a border.
fn holds(outer: [i32; 4], inner: [i32; 4]) -> bool {
    let ends = |area: [i32; 4]| {
        let [x, y, w, h] = area.map(i64::from);
        [x, y, x + w, y + h]
    };
    let ([left, top, right, bottom], [x, y, end, floor]) = (ends(outer), ends(inner));
    left - BORDER <= x && top - BORDER <= y && end <= right + BORDER && floor <= bottom + BORDER
}

fn is_in([x, y]: [i32; 2], area: [i32; 4]) -> bool {
    let ([x, y], [left, top, w, h]) = ([x, y].map(i64::from), area.map(i64::from));
    (left..left + w).contains(&x) && (top..top + h).contains(&y)
}

/// The control or the field that takes a click at a place of a window, without
/// what is written in it. `apps`: the connections of the program whose window it
/// is. `None`: there is none, or nobody can say which one it is.
pub fn under(
    src: &mut dyn Source,
    probe: &dyn ProcessProbe,
    apps: &[ObjRef],
    window: &Shown,
    place: [i32; 2],
    picture: &Mapping,
) -> Option<AxNode> {
    let (top, told) = window_of(src, apps, window)?;
    let from = on_top(src, apps, window, place).unwrap_or(top);
    let there = innermost(src, from, &window.said(place, &told));
    let chain = outwards(src, &there)?;
    let taker = chain.iter().take(TAKES).position(|(_, info)| takes_a_click(info))?;
    let chain = &chain[taker..];
    let area = window.place_of(&chain.first()?.1).filter(|area| is_in(place, *area))?;
    let node = tell(src, probe, chain, window.owner, Some(area), picture)?;
    // A field takes text, whatever it is called. Of a button without a name
    // nobody knows what it does.
    let is_known = node.title.is_some() || node.label.is_some() || matches!(&*node.role, "field" | "terminal");
    is_known.then_some(node)
}

/// What a click on anything else does, only its app knows: on a text, a picture,
/// a row.
fn takes_a_click(info: &NodeInfo) -> bool {
    let takes = matches!(
        role_of(info),
        "button" | "checkbox" | "combobox" | "field" | "link" | "menuitem" | "radio" | "slider" | "tab" | "terminal"
    );
    takes && has_state(&info.states, state::SHOWING)
}

/// The same window in the words of its app.
fn window_of(src: &mut dyn Source, apps: &[ObjRef], window: &Shown) -> Option<(ObjRef, NodeInfo)> {
    for app in apps {
        for top in src.children(app).unwrap_or_default() {
            let info = src.info(&top).ok();
            let info = info.filter(|info| has_state(&info.states, state::SHOWING) && window.is_meant(info));
            if let Some(info) = info {
                return Some((top, info));
            }
        }
    }
    None
}

/// A popover of GTK 3 that lies over that place. It belongs to the button that
/// opened it, which does not tell of it: whoever looks for what is there finds
/// what is covered. It has the keys, and they lead to it.
fn on_top(src: &mut dyn Source, apps: &[ObjRef], window: &Shown, place: [i32; 2]) -> Option<ObjRef> {
    let keys = src.last_focused()?;
    if !apps.iter().any(|app| app.bus == keys.bus) {
        return None;
    }
    let chain = outwards(src, &keys)?;
    chain.windows(2).find_map(|pair| {
        let [(panel, info), (around, wider)] = pair else {
            return None;
        };
        let area = window.place_of(info).filter(|_| info.role == ROLE_PANEL)?;
        let is_beyond = window.place_of(wider).is_none_or(|wider| !holds(wider, area));
        let is_told = |src: &mut dyn Source| src.children(around).is_ok_and(|inside| inside.contains(panel));
        (is_in(place, area) && is_beyond && !is_told(src)).then(|| panel.clone())
    })
}

/// Some apps answer with the innermost one at once, others with the next one.
fn innermost(src: &mut dyn Source, from: ObjRef, said: &Said) -> ObjRef {
    let mut here = from;
    for _ in 0..MAX_DEPTH {
        let next = src
            .at(&here, said.place, said.in_window)
            .or_else(|| page_of(src, &here));
        match next {
            Some(next) if next != here => here = next,
            _ => break,
        }
    }
    here
}

/// The page that shows in a notebook of GTK 3, which only tells of its tabs.
fn page_of(src: &mut dyn Source, notebook: &ObjRef) -> Option<ObjRef> {
    src.info(notebook).ok().filter(|info| info.role == ROLE_PAGE_TAB_LIST)?;
    let tabs = src.children(notebook).ok()?;
    let is_open =
        |src: &mut dyn Source, tab: &ObjRef| src.info(tab).is_ok_and(|info| has_state(&info.states, state::SELECTED));
    let open = tabs.into_iter().find(|tab| is_open(src, tab))?;
    src.children(&open).ok()?.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atspi::roles::ROLE_DIALOG;
    use crate::atspi::target_apps;
    use crate::atspi::testing::{APP, FakeBus, alive, obj};

    /// The one of the fixture, in its frame.
    const WINDOW: Shown = Shown {
        owner: APP,
        inside: [100, 100, 400, 300],
        whole: [98, 78, 404, 324],
    };
    const BUTTON: u32 = 43;
    const LABEL: u32 = 29;

    /// What a click there would press, in a picture of half the size.
    fn click(bus: &mut FakeBus, place: [i32; 2]) -> Option<AxNode> {
        let picture = Mapping {
            region: [0.0, 0.0, 800.0, 600.0],
            frame: [400, 300],
        };
        let apps = target_apps(bus, APP, &alive()).unwrap();
        let found = under(bus, &alive(), &apps, &WINDOW, place, &picture);
        assert!(bus.text_reads.is_empty(), "what is written there is nobody's business");
        found
    }

    fn name(found: Option<AxNode>) -> Option<String> {
        found.and_then(|node| node.title.or(node.label))
    }

    fn go() -> AxNode {
        AxNode {
            role: "button".into(),
            title: Some("Go".into()),
            enabled: true,
            owner: Some(APP),
            rect: [55, 85, 40, 15],
            ..AxNode::default()
        }
    }

    #[test]
    fn a_click_on_an_icon_presses_its_button() {
        let mut bus = FakeBus::fixture();
        bus.put("/go/icon", 26, "", [115, 175, 16, 16], &[]);
        let icon = obj(":1.5", "/go/icon");
        bus.nodes.get_mut(&obj(":1.5", "/go")).unwrap().1.push(icon);
        assert_eq!(click(&mut bus, [120, 180]), Some(go()));
        assert_eq!(click(&mut bus, [189, 199]), Some(go()));
        for beside in [[190, 180], [120, 200], [400, 350]] {
            assert_eq!(click(&mut bus, beside), None);
        }
    }

    #[test]
    fn a_field_is_told_and_a_password_as_one() {
        let mut bus = FakeBus::fixture();
        let field = click(&mut bus, [300, 120]).unwrap();
        assert_eq!((&*field.role, field.title.as_deref()), ("field", Some("Name")));
        assert_eq!((field.value, field.secure), (None, false));
        // Also where something in it is.
        for place in [[115, 145], [300, 150]] {
            let password = click(&mut bus, place).unwrap();
            assert_eq!(
                (&*password.role, password.title.as_deref()),
                ("field", Some("Password"))
            );
            assert_eq!((password.value, password.secure), (None, true));
        }
    }

    #[test]
    fn the_dialog_around_it_says_what_an_ok_is_for() {
        let mut bus = FakeBus::fixture();
        let inside = ["/ask/words", "/ask/why", "/ask/ok"];
        bus.put("/ask", ROLE_DIALOG, "Delete report?", [150, 150, 200, 100], &inside);
        bus.put("/ask/words", LABEL, "This cannot be undone.", [160, 160, 150, 20], &[]);
        bus.put("/ask/why", 79, "Why", [160, 180, 150, 20], &[]);
        bus.change("/ask/why", |info| info.interfaces.push("org.a11y.atspi.Text".into()));
        bus.put("/ask/ok", BUTTON, "OK", [160, 200, 60, 20], &[]);
        bus.show("/ask");
        let ok = click(&mut bus, [170, 210]).unwrap();
        assert_eq!(ok.title.as_deref(), Some("OK"));
        assert_eq!(ok.in_dialog.as_deref(), Some("Delete report? This cannot be undone."));
    }

    #[test]
    fn a_button_without_a_name_goes_by_the_group_it_is_in() {
        for (group, told) in [("Delete the project", Some("Delete the project")), ("", None)] {
            let mut bus = FakeBus::fixture();
            bus.put("/x", BUTTON, "", [120, 255, 20, 20], &[]);
            bus.put("/row", ROLE_PANEL, "", [110, 250, 200, 30], &["/x"]);
            bus.put("/group", ROLE_PANEL, group, [110, 250, 200, 30], &["/row"]);
            bus.show("/group");
            // The title of the window says nothing of it.
            assert_eq!(name(click(&mut bus, [125, 260])).as_deref(), told);
        }
    }

    #[test]
    fn of_a_text_nobody_knows_what_a_click_on_it_does() {
        let mut bus = FakeBus::fixture();
        bus.put("/text", LABEL, "Delete", [300, 250, 100, 20], &[]);
        bus.show("/text");
        assert_eq!(click(&mut bus, [310, 260]), None);
    }

    /// It tells every place as one in its window.
    #[test]
    fn an_app_of_gtk_4_does_not_know_where_its_window_is() {
        let mut bus = FakeBus::fixture();
        for (path, place) in [("/w", [0, 0, 400, 300]), ("/go", [10, 70, 80, 30])] {
            bus.change(path, |info| {
                info.extents = Some([0, 0, place[2], place[3]]);
                info.in_window = Some(place);
            });
        }
        assert_eq!(click(&mut bus, [120, 180]), Some(go()));
        assert_eq!(click(&mut bus, [20, 80]), None);
    }

    #[test]
    fn an_app_that_means_another_window_is_not_believed() {
        // One that counts in pixels of twice the size, and one that lies elsewhere.
        for place in [[50, 50, 200, 150], [500, 100, 400, 300]] {
            let mut bus = FakeBus::fixture();
            bus.change("/w", |info| info.extents = Some(place));
            assert_eq!(click(&mut bus, [120, 180]), None, "{place:?}");
        }
        let mut bus = FakeBus::fixture();
        bus.change("/w", |info| info.extents = Some(WINDOW.whole));
        assert_eq!(click(&mut bus, [120, 180]), Some(go()), "it counts its frame");
    }

    /// GTK 3 draws it over the window, and no list has it.
    #[test]
    fn a_popover_covers_what_is_below_it() {
        let mut bus = FakeBus::fixture();
        bus.put("/save", BUTTON, "Save", [305, 155, 100, 40], &[]);
        bus.show("/save");
        bus.put("/more/delete", BUTTON, "Delete", [310, 160, 80, 24], &[]);
        bus.put("/more", ROLE_PANEL, "", [300, 150, 150, 100], &["/more/delete"]);
        bus.parents.insert(obj(":1.5", "/more"), obj(":1.5", "/go"));
        assert_eq!(name(click(&mut bus, [320, 170])).as_deref(), Some("Save"));
        bus.keys = Some(obj(":1.5", "/more/delete"));
        assert_eq!(name(click(&mut bus, [320, 170])).as_deref(), Some("Delete"));
        assert_eq!(click(&mut bus, [120, 180]), Some(go()), "beside it");
    }

    /// GTK 3 only tells of its tabs.
    #[test]
    fn the_page_of_a_notebook_is_found() {
        let mut bus = FakeBus::fixture();
        bus.put("/forget", BUTTON, "Forget", [120, 275, 60, 20], &[]);
        bus.put("/open", ROLE_PANEL, "", [110, 270, 250, 30], &["/forget"]);
        bus.put("/other", ROLE_PANEL, "", [0, 0, 0, 0], &[]);
        bus.put("/first", 37, "General", [110, 250, 60, 20], &["/other"]);
        bus.put("/second", 37, "Network", [170, 250, 60, 20], &["/open"]);
        bus.set("/second", state::SELECTED);
        let tabs = ["/first", "/second"];
        bus.put("/book", ROLE_PAGE_TAB_LIST, "", [110, 250, 250, 50], &tabs);
        bus.show("/book");
        assert_eq!(name(click(&mut bus, [130, 285])).as_deref(), Some("Forget"));
        assert_eq!(name(click(&mut bus, [120, 260])).as_deref(), Some("General"));
        assert_eq!(click(&mut bus, [300, 285]), None);
    }
}
