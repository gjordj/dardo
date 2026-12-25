//! What of the screen a session may show and read.
//!
//! By default it is a whole display. In Private mode it is one app instance,
//! and when in doubt nothing: pictures hold the windows of that process and
//! black, without a window there is no picture, and a picture of anything
//! else, or the end of that process, ends the session.
//!
//! Of the app a session is bound to all elements are listed, and of no other
//! app one is ever read; a password field and everything under it is left
//! out. Of the whole screen no list goes out: only what a click would press
//! and what has the keys are told, each when the brain asks for it, and
//! nothing that is written in them. Of what is in a field of a card, or in one
//! for a code that was sent, only whether something is there is ever told.
//!
//! Such a field is black in the pictures as far as it is known: each one of
//! the app a session is bound to, and of the whole screen the one that has the
//! keys and, once that one can be read, the others of its app.

use std::slice;

use dardo_gate::PASSWORD_ROLE;
use dardo_lines::secrets::{Names, Secret, is_filled};
use dardo_lines::{Area, MAX_ELEMENTS, Point};
use dardo_picture::Picture;
use dardo_protocol::brain::{AxElement, Hidden};

/// One app instance. A pid alone can be reused; the start time pins it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TargetBinding {
    pub pid: u32,
    /// OS process start time (Windows: creation FILETIME, Linux: /proc start ticks).
    pub start_time: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CaptureScope {
    FullScreen {
        display: u32,
    },
    Private {
        display: u32,
        binding: TargetBinding,
        name: String,
    },
}

impl CaptureScope {
    pub fn binding(&self) -> Option<TargetBinding> {
        match self {
            CaptureScope::Private { binding, .. } => Some(*binding),
            CaptureScope::FullScreen { .. } => None,
        }
    }

    /// The app it is bound to, by name.
    pub fn app(&self) -> Option<&str> {
        match self {
            CaptureScope::Private { name, .. } => Some(name),
            CaptureScope::FullScreen { .. } => None,
        }
    }

    pub fn display(&self) -> u32 {
        match self {
            CaptureScope::FullScreen { display } | CaptureScope::Private { display, .. } => *display,
        }
    }

    /// The app it is bound to still runs. Another one may have its number by
    /// now.
    pub fn check(&self, probe: &dyn ProcessProbe) -> Result<(), String> {
        match self {
            CaptureScope::Private { binding, name, .. }
                if probe.start_time(binding.pid) != Some(binding.start_time) =>
            {
                Err(format!("{name} was closed"))
            }
            _ => Ok(()),
        }
    }
}

/// A top-level window as the OS lists it, rect in global points.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowInfo {
    pub owner: TargetBinding,
    pub rect: [f64; 4],
    pub on_screen: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CapturePlan {
    /// Area captured, `[x, y, w, h]` in global points.
    pub region: [f64; 4],
    /// Private mode: everything outside these rects (global points) is blacked out.
    pub keep: Option<Vec<[f64; 4]>>,
    /// Private mode: number of the target's windows in the frame.
    pub windows: Option<u32>,
}

impl CapturePlan {
    /// The areas the brain may see.
    pub fn visible(&self) -> &[[f64; 4]] {
        self.keep.as_deref().unwrap_or(slice::from_ref(&self.region))
    }

    /// The brain may see some of this area.
    pub fn shows(&self, area: [f64; 4]) -> bool {
        self.visible().iter().any(|part| intersect(*part, area).is_some())
    }
}

const CROP_PADDING_PT: f64 = 8.0;

fn intersect(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let x1 = a[0].max(b[0]);
    let y1 = a[1].max(b[1]);
    let x2 = (a[0] + a[2]).min(b[0] + b[2]);
    let y2 = (a[1] + a[3]).min(b[1] + b[3]);
    (x2 > x1 && y2 > y1).then_some([x1, y1, x2 - x1, y2 - y1])
}

/// The display with the largest part of the topmost window of that app
/// instance; the first of them when two have as much.
pub(crate) fn private_display(binding: TargetBinding, displays: &[[f64; 4]], windows: &[WindowInfo]) -> Option<u32> {
    for window in windows.iter().filter(|w| w.owner == binding && w.on_screen) {
        let mut best = None;
        let mut area = 0.0;
        for (number, bounds) in (1..).zip(displays) {
            if let Some([_, _, w, h]) = intersect(window.rect, *bounds)
                && w * h > area
            {
                area = w * h;
                best = Some(number);
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// Whose window lies on top at a place, in global points.
pub fn owner_at(windows: &[WindowInfo], (x, y): (f64, f64)) -> Option<TargetBinding> {
    let is_there = |window: &&WindowInfo| {
        let [left, top, w, h] = window.rect;
        window.on_screen && (left..left + w).contains(&x) && (top..top + h).contains(&y)
    };
    windows.iter().find(is_there).map(|window| window.owner)
}

/// What one picture may show. `None`: nothing, the app has no window there.
pub fn plan_capture(scope: &CaptureScope, display_bounds: [f64; 4], windows: &[WindowInfo]) -> Option<CapturePlan> {
    let Some(binding) = scope.binding() else {
        return Some(CapturePlan {
            region: display_bounds,
            keep: None,
            windows: None,
        });
    };
    let mine: Vec<[f64; 4]> = windows
        .iter()
        .filter(|w| w.owner == binding && w.on_screen && w.rect[2] > 0.0 && w.rect[3] > 0.0)
        .filter_map(|w| intersect(w.rect, display_bounds))
        .collect();
    if mine.is_empty() {
        return None;
    }
    let (mut x1, mut y1, mut x2, mut y2) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for r in &mine {
        x1 = x1.min(r[0]);
        y1 = y1.min(r[1]);
        x2 = x2.max(r[0] + r[2]);
        y2 = y2.max(r[1] + r[3]);
    }
    let p = CROP_PADDING_PT;
    let region = intersect([x1 - p, y1 - p, x2 - x1 + 2.0 * p, y2 - y1 + 2.0 * p], display_bounds)?;
    Some(CapturePlan {
        region,
        windows: Some(mine.len() as u32),
        keep: Some(mine),
    })
}

/// What the system knows of a process.
pub trait ProcessProbe {
    /// Whether it is still the same one: a pid is given again later.
    fn start_time(&self, pid: u32) -> Option<u64>;

    /// The file name of its program, without ".exe". `None`: nobody can say.
    fn program(&self, _pid: u32) -> Option<String> {
        None
    }
}

/// One accessibility node as an OS backend reads it, rect in frame pixels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AxNode {
    /// Normalized role: button, field, link, tab, menuitem, cell, row, checkbox,
    /// radio, combobox, slider, text, image, group, window, ...
    pub role: String,
    pub title: Option<String>,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub id: Option<String>,
    pub value: Option<String>,
    pub enabled: bool,
    /// Password or other protected text: never listed, nor anything under it.
    pub secure: bool,
    pub owner: Option<TargetBinding>,
    pub rect: [i64; 4],
    /// A dialog, sheet or alert (AT-SPI dialog, alert or file chooser; a UI
    /// Automation dialog or modal window). Its title and text become the
    /// `dialog` of every element under it, as on macOS: the gate reads an OK
    /// button under "Delete Report 12? This cannot be undone." as a delete.
    pub dialog: bool,
    /// Of an element that is told alone (`Accessibility::at` and `focus`): the
    /// `dialog_text` of the dialog around it. In a tree it is `None`, as the
    /// dialog itself is there.
    pub in_dialog: Option<String>,
    /// Of an element that is told alone, when its role does not say it: what is
    /// typed goes into a text there. `None`: nobody can say.
    pub takes_text: Option<bool>,
    pub children: Vec<AxNode>,
}

/// What is in it and for nobody to see. `by_a_card`: it is in a window with the number of one, where "Month" is that of
/// the card.
fn hides(node: &AxNode, by_a_card: bool) -> Option<Secret> {
    let is_list = node.role == "combobox";
    if node.secure || node.role != "field" && !is_list {
        return node.secure.then_some(Secret::Password);
    }
    let read = [&node.title, &node.label, &node.placeholder].map(|name| name.as_deref().unwrap_or_default());
    let names = Names::new(read, "", [node.id.as_deref().unwrap_or_default(), ""]);
    let beside = || (by_a_card && names.may_be_of_a_card(is_list)).then_some(Secret::Card);
    names.hides().or_else(beside)
}

fn has_a_card(node: &AxNode) -> bool {
    hides(node, false) == Some(Secret::Card) || node.children.iter().any(has_a_card)
}

/// It is, or there is in it, one that hides something and shows it to whoever looks at the screen.
pub fn can_be_read(node: &AxNode) -> bool {
    !node.secure && hides(node, false).is_some() || node.children.iter().any(can_be_read)
}

/// Longest `dialog` text, in characters (as on macOS).
pub const DIALOG_LIMIT: usize = 200;
/// Nodes read under a dialog for its text.
const DIALOG_NODES: usize = 80;

/// A dialog's title (its name, else its description), then the text nodes
/// under it, whitespace collapsed, repeats dropped, on one line and capped
/// at DIALOG_LIMIT characters. A bounded walk that never reads under a
/// field that hides something nor into another process's nodes.
pub fn dialog_text(d: &AxNode, binding: TargetBinding) -> String {
    let own = d
        .title
        .as_deref()
        .filter(|t| !t.trim().is_empty())
        .or(d.label.as_deref());
    let mut parts: Vec<&str> = own.into_iter().collect();
    let by_a_card = has_a_card(d);
    let mut stack: Vec<&AxNode> = d.children.iter().rev().collect();
    let mut seen = 0;
    while let Some(n) = stack.pop() {
        if seen >= DIALOG_NODES {
            break;
        }
        seen += 1;
        if hides(n, by_a_card).is_some() || n.owner != Some(binding) {
            continue; // and nothing under it
        }
        if n.role == "text"
            && let Some(t) = n.title.as_deref().or(n.value.as_deref())
        {
            parts.push(t);
        }
        stack.extend(n.children.iter().rev());
    }
    let mut out: Vec<String> = Vec::new();
    for p in parts {
        let p = p.split_whitespace().collect::<Vec<_>>().join(" ");
        if !p.is_empty() && !out.contains(&p) {
            out.push(p);
        }
    }
    out.join(" ").chars().take(DIALOG_LIMIT).collect()
}

/// An element as the brain is told of it, but for what is written in it.
fn told(node: &AxNode) -> AxElement {
    let [x, y, w, h] = node.rect;
    AxElement {
        role: node.role.clone(),
        title: node.title.clone(),
        label: node.label.clone(),
        placeholder: node.placeholder.clone(),
        id: node.id.clone(),
        enabled: (!node.enabled).then_some(false),
        x,
        y,
        w,
        h,
        ..AxElement::default()
    }
}

/// Whether something is in a field of which nobody is told what. `None`: nobody read it.
fn state(node: &AxNode) -> Option<Hidden> {
    match is_filled(node.value.as_deref()?) {
        true => Some(Hidden::Filled),
        false => Some(Hidden::Empty),
    }
}

/// One that nobody lists: where a click goes, or what has the keys. A password
/// field has the role that the brain knows it by, whatever the system calls it.
pub fn told_alone(node: &AxNode) -> AxElement {
    let (role, hidden) = match hides(node, false) {
        Some(Secret::Password) => (PASSWORD_ROLE.into(), None),
        Some(Secret::Card | Secret::Code) => (node.role.clone(), state(node)),
        None => (node.role.clone(), None),
    };
    AxElement {
        role,
        hidden,
        dialog: node.in_dialog.clone(),
        takes_text: node.takes_text,
        ..told(node)
    }
}

/// Black around a field, in pixels, for one that is not quite where the system
/// says it is.
const MARGIN: i64 = 2;

/// A picture with every field black that hides something and is among these or in
/// them, of whatever app: the places are in its pixels.
pub fn without_secrets(picture: &Picture, nodes: &[AxNode]) -> Picture {
    fn hide(node: &AxNode, by_a_card: bool, black: &Picture, picture: &mut Picture) {
        let [x, y, w, h] = node.rect;
        if w > 0 && h > 0 && hides(node, by_a_card).is_some() {
            let around = [x - MARGIN, y - MARGIN, w + 2 * MARGIN, h + 2 * MARGIN];
            picture.paste(black, [0, 0], around);
        }
        for child in &node.children {
            hide(child, by_a_card, black, picture);
        }
    }
    let mut picture = picture.clone();
    let black = Picture::black(picture.width, picture.height);
    for node in nodes {
        hide(node, has_a_card(node), &black, &mut picture);
    }
    picture
}

const CONTROLS: [&str; 13] = [
    "button", "field", "link", "tab", "menuitem", "cell", "row", "checkbox", "radio", "combobox", "slider", "document",
    "terminal",
];
const CONTENT: [&str; 2] = ["text", "image"];

/// Build the numbered element table of the bound target: enabled controls,
/// then disabled ones, then text and images, each in reading order; at most
/// 150 (`truncated` when more). Nodes of other processes, password fields and
/// their subtrees, and nodes whose centre is outside the frame are dropped. Of
/// what is of a card, and of a code, there is no value.
pub fn element_table(roots: &[AxNode], binding: TargetBinding, frame: [u32; 2]) -> (Vec<AxElement>, bool) {
    /// Its place among the kinds, the text of the dialog that it is in, and whether nobody is told what is in it.
    type Found<'a> = Vec<(u8, &'a AxNode, Option<String>, bool)>;
    let mut found: Found = Vec::new();
    /// `dialog`: the text of the innermost dialog `n` sits in. A dialog with
    /// no text keeps the one around it: the field is never dropped.
    fn walk<'a>(
        n: &'a AxNode,
        by_a_card: bool,
        binding: TargetBinding,
        frame: [u32; 2],
        dialog: Option<&str>,
        out: &mut Found<'a>,
    ) {
        let hidden = hides(n, by_a_card);
        if hidden == Some(Secret::Password) || n.owner != Some(binding) {
            return; // the whole subtree
        }
        let (cx, cy) = (n.rect[0] + n.rect[2] / 2, n.rect[1] + n.rect[3] / 2);
        let inside = cx >= 0 && cy >= 0 && cx < frame[0] as i64 && cy < frame[1] as i64;
        let group = if CONTROLS.contains(&n.role.as_str()) {
            Some(if n.enabled { 0 } else { 1 })
        } else if CONTENT.contains(&n.role.as_str()) {
            Some(2)
        } else {
            None
        };
        if let (Some(g), true) = (group, inside) {
            out.push((g, n, dialog.map(str::to_string), hidden.is_some()));
        }
        let own = n.dialog.then(|| dialog_text(n, binding)).filter(|t| !t.is_empty());
        let inner = own.as_deref().or(dialog);
        // What is chosen in a list can be a text in it. What one can choose is no secret.
        let is_told = |c: &&AxNode| hidden.is_none() || n.role == "combobox" && c.role != "text";
        for c in n.children.iter().filter(is_told) {
            walk(c, by_a_card, binding, frame, inner, out);
        }
    }
    for r in roots {
        walk(r, has_a_card(r), binding, frame, None, &mut found);
    }
    found.sort_by_key(|(g, n, ..)| (*g, n.rect[1], n.rect[0]));
    let truncated = found.len() > MAX_ELEMENTS;
    let table = found
        .into_iter()
        .take(MAX_ELEMENTS)
        .enumerate()
        .map(|(i, (_, n, dialog, is_hidden))| AxElement {
            n: Some(i as u32 + 1),
            value: n.value.clone().filter(|_| !is_hidden),
            hidden: is_hidden.then(|| state(n)).flatten(),
            dialog,
            ..told(n)
        })
        .collect();
    (table, truncated)
}

/// What a click there would press, of such a table: the smallest control, and not
/// the row that it is in, nor what is written on it.
pub fn pressed_at(table: Vec<AxElement>, place: Point) -> Option<AxElement> {
    let area = |row: &AxElement| Area {
        x: row.x,
        y: row.y,
        w: row.w,
        h: row.h,
    };
    let there = table.into_iter().filter(|row| area(row).contains(place));
    there.min_by_key(|row| (CONTENT.contains(&row.role.as_str()), row.w.saturating_mul(row.h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: TargetBinding = TargetBinding {
        pid: 42,
        start_time: 1000,
    };
    const OTHER: TargetBinding = TargetBinding { pid: 7, start_time: 5 };
    const REUSED: TargetBinding = TargetBinding {
        pid: 42,
        start_time: 2000,
    };

    fn private() -> CaptureScope {
        CaptureScope::Private {
            display: 1,
            binding: APP,
            name: "FixtureApp".into(),
        }
    }

    struct Probe(Option<u64>);
    impl ProcessProbe for Probe {
        fn start_time(&self, _pid: u32) -> Option<u64> {
            self.0
        }
    }

    #[test]
    fn the_full_screen_is_the_whole_display() {
        let screen = [0.0, 0.0, 1920.0, 1080.0];
        let whole = CapturePlan {
            region: screen,
            keep: None,
            windows: None,
        };
        assert_eq!(
            plan_capture(&CaptureScope::FullScreen { display: 1 }, screen, &[]),
            Some(whole)
        );
    }

    #[test]
    fn private_display_follows_the_top_window_of_the_bound_instance() {
        let displays = [[0.0, 0.0, 1280.0, 800.0], [-1280.0, -200.0, 1280.0, 800.0]];
        let win = |owner, rect, on_screen| WindowInfo { owner, rect, on_screen };
        let primary = [50.0, 50.0, 800.0, 500.0];
        let windows = [
            win(OTHER, primary, true),
            win(REUSED, primary, true),
            win(APP, primary, false),
            win(APP, [10.0, -150.0, 100.0, 50.0], true), // gap between displays
            win(APP, [-320.0, 50.0, 400.0, 200.0], true),
            win(APP, primary, true),
        ];
        assert_eq!(private_display(APP, &displays, &windows), Some(2));
        assert_eq!(private_display(APP, &displays, &windows[..4]), None);
        let tie = win(APP, [-100.0, 10.0, 200.0, 50.0], true);
        assert_eq!(private_display(APP, &displays, &[tie]), Some(1));
    }

    #[test]
    fn a_place_belongs_to_the_window_that_lies_on_top() {
        let win = |owner, rect, on_screen| WindowInfo { owner, rect, on_screen };
        let windows = [
            win(REUSED, [0.0, 0.0, 1920.0, 1080.0], false),
            win(OTHER, [300.0, 100.0, 400.0, 300.0], true),
            win(APP, [100.0, 100.0, 400.0, 300.0], true),
        ];
        for (place, owner) in [
            ((100.0, 100.0), Some(APP)),
            ((299.5, 200.0), Some(APP)),
            ((300.0, 200.0), Some(OTHER)),
            ((699.5, 399.5), Some(OTHER)),
            ((700.0, 200.0), None),
            ((99.5, 200.0), None),
        ] {
            assert_eq!(owner_at(&windows, place), owner, "{place:?}");
        }
    }

    #[test]
    fn private_mode_crops_to_the_target_and_fails_closed() {
        let win = |owner, rect, on_screen| WindowInfo { owner, rect, on_screen };
        let windows = [
            win(APP, [100.0, 100.0, 400.0, 300.0], true),
            win(APP, [600.0, 120.0, 100.0, 100.0], true),
            win(OTHER, [0.0, 0.0, 1920.0, 1080.0], true),
            win(REUSED, [50.0, 50.0, 10.0, 10.0], true),
            win(APP, [900.0, 900.0, 50.0, 50.0], false),
        ];
        let plan = plan_capture(&private(), [0.0, 0.0, 1920.0, 1080.0], &windows).unwrap();
        assert_eq!(plan.region, [92.0, 92.0, 616.0, 316.0]);
        assert_eq!(plan.windows, Some(2));
        assert_eq!(plan.keep.unwrap().len(), 2);
        // Only other apps' windows, or the target minimized: nothing at all.
        assert_eq!(
            plan_capture(&private(), [0.0, 0.0, 1920.0, 1080.0], &windows[2..]),
            None
        );
    }

    #[test]
    fn it_ends_with_the_app_it_is_bound_to() {
        assert_eq!(private().check(&Probe(Some(1000))), Ok(()));
        for gone in [None, Some(2000)] {
            assert_eq!(private().check(&Probe(gone)), Err("FixtureApp was closed".into()));
        }
        assert_eq!(CaptureScope::FullScreen { display: 1 }.check(&Probe(None)), Ok(()));
    }

    fn node(role: &str, title: &str, owner: TargetBinding, rect: [i64; 4]) -> AxNode {
        AxNode {
            role: role.into(),
            title: Some(title.into()),
            enabled: true,
            owner: Some(owner),
            rect,
            ..Default::default()
        }
    }

    fn holding(role: &str, title: &str, value: &str, rect: [i64; 4]) -> AxNode {
        AxNode {
            value: Some(value.into()),
            children: vec![node("text", value, APP, rect)],
            ..node(role, title, APP, rect)
        }
    }

    /// Invented, and what people know of it.
    fn payment() -> AxNode {
        AxNode {
            children: vec![
                holding("combobox", "Month", "03", [10, 10, 40, 10]),
                holding("field", "Card number", "4242 4242 4242 4242", [10, 30, 90, 10]),
                holding("field", "Security code", "", [10, 50, 30, 10]),
                holding("field", "Password", "hunter2", [10, 70, 90, 10]),
                holding("field", "Name on card", "Ana Ruiz", [10, 90, 90, 10]),
            ],
            ..node("window", "Pay", APP, [0, 0, 200, 200])
        }
    }

    #[test]
    fn of_a_card_only_the_name_is_told_and_whether_something_is_there() {
        let (table, _) = element_table(&[payment()], APP, [200, 200]);
        let told = |row: &AxElement| (row.title.clone().unwrap(), row.value.clone(), row.hidden);
        let of = |title: &str, value: Option<&str>, hidden| (title.to_owned(), value.map(str::to_owned), hidden);
        let expected = [
            of("Month", None, Some(Hidden::Filled)),
            of("Card number", None, Some(Hidden::Filled)),
            of("Security code", None, Some(Hidden::Empty)),
            of("Name on card", Some("Ana Ruiz"), None),
            of("Ana Ruiz", None, None),
        ];
        assert_eq!(table.iter().map(told).collect::<Vec<_>>(), expected);
        let words = dialog_text(&payment(), APP);
        assert_eq!(words, "Pay Ana Ruiz");
        // Without a card it is the month of anything.
        let alone = holding("combobox", "Month", "03", [10, 10, 40, 10]);
        let (table, _) = element_table(&[alone], APP, [200, 200]);
        assert_eq!(told(&table[0]), of("Month", Some("03"), None));
    }

    #[test]
    fn what_is_of_a_card_is_black_and_the_rest_of_its_form_is_not() {
        let [width, height] = [200, 200];
        let white = Picture {
            width,
            height,
            rgb: vec![255; width * height * 3],
        };
        let hidden = without_secrets(&white, &[payment()]);
        let is_black = |y: usize| hidden.rgb[(y * width + 20) * 3] == 0;
        let rows = [15, 35, 55, 75, 95, 150].map(is_black);
        assert_eq!(rows, [true, true, true, true, false, false]);
    }

    #[test]
    fn what_has_the_keys_says_by_its_name_what_it_is() {
        let told = |node: AxNode| {
            let told = told_alone(&node);
            assert_eq!(told.value, None);
            (told.role, told.hidden)
        };
        let place = [10, 10, 40, 10];
        for (title, role, hidden) in [
            ("Password", PASSWORD_ROLE, None),
            ("Card number", "field", Some(Hidden::Filled)),
            ("Name", "field", None),
        ] {
            assert_eq!(told(holding("field", title, "4242", place)), (role.into(), hidden));
        }
        assert_eq!(told(node("field", "Card number", APP, place)), ("field".into(), None));
        assert_eq!(
            [payment(), node("field", "Name", APP, place)].map(|node| can_be_read(&node)),
            [true, false]
        );
    }

    #[test]
    fn a_password_field_is_black_with_a_margin_wherever_it_is() {
        let [width, height] = [40, 30];
        let white = Picture {
            width,
            height,
            rgb: vec![255; width * height * 3],
        };
        let password = |owner, rect| AxNode {
            secure: true,
            ..node("field", "Password", owner, rect)
        };
        let page = AxNode {
            // One of the page itself, and one that another program draws in it.
            children: vec![password(APP, [10, 10, 5, 4]), password(OTHER, [38, 28, 9, 9])],
            ..node("document", "Sign in", APP, [0, 0, 40, 30])
        };
        // One that is not on the screen says so by a place that is none.
        let nowhere = password(APP, [20, 20, 0, 0]);
        let hidden = without_secrets(&white, &[nowhere, node("field", "Name", APP, [20, 2, 9, 4]), page]);
        assert_eq!((hidden.width, hidden.height), (width, height));
        for (n, pixel) in hidden.rgb.chunks(3).enumerate() {
            let (x, y) = (n % width, n / width);
            let is_in = (8..17).contains(&x) && (8..16).contains(&y) || x >= 36 && y >= 26;
            assert_eq!(pixel, [if is_in { 0 } else { 255 }; 3], "{x} {y}");
        }
    }

    #[test]
    fn element_table_holds_only_the_target_and_skips_secure_fields() {
        let mut login = node("group", "login", APP, [0, 0, 400, 300]);
        let mut password = node("field", "Password", APP, [10, 50, 200, 20]);
        password.secure = true;
        password.children.push(node("text", "inner", APP, [12, 52, 10, 10]));
        let mut disabled = node("button", "Later", APP, [10, 10, 50, 20]);
        disabled.enabled = false;
        login.children = vec![
            node("text", "Welcome", APP, [10, 0, 80, 10]),
            password,
            node("button", "Sign in", APP, [100, 100, 60, 20]),
            disabled,
            node("field", "User", APP, [10, 20, 200, 20]),
            node("button", "Other app", OTHER, [10, 200, 60, 20]),
            node("button", "Offscreen", APP, [5000, 5000, 10, 10]),
        ];
        let (table, truncated) = element_table(&[login], APP, [400, 300]);
        let names: Vec<_> = table
            .iter()
            .map(|e| (e.n.unwrap(), e.title.clone().unwrap(), e.enabled))
            .collect();
        assert_eq!(
            names,
            vec![
                (1, "User".to_string(), None),
                (2, "Sign in".to_string(), None),
                (3, "Later".to_string(), Some(false)),
                (4, "Welcome".to_string(), None),
            ]
        );
        assert!(!truncated);
        let many: Vec<AxNode> = (0..200).map(|i| node("button", "b", APP, [i, 0, 1, 1])).collect();
        let (table, truncated) = element_table(&many, APP, [400, 300]);
        assert_eq!((table.len(), truncated), (MAX_ELEMENTS, true));
    }

    #[test]
    fn a_click_presses_the_smallest_control_there() {
        let mut row = node("row", "Report 12", APP, [0, 0, 400, 60]);
        let mut off = node("button", "Later", APP, [300, 10, 50, 20]);
        off.enabled = false;
        row.children = vec![
            node("button", "Save", APP, [100, 10, 80, 30]),
            node("image", "a disk", APP, [130, 15, 20, 20]),
            node("button", "Other app", OTHER, [200, 10, 80, 30]),
            off,
        ];
        let roots = [row, node("text", "Total", APP, [0, 100, 60, 20])];
        for (place, name) in [
            ((140, 25), Some("Save")),
            ((10, 10), Some("Report 12")),
            ((240, 25), Some("Report 12")),
            ((320, 15), Some("Later")),
            ((10, 110), Some("Total")),
            ((10, 80), None),
        ] {
            let (table, _) = element_table(&roots, APP, [400, 300]);
            let there = pressed_at(table, place);
            assert_eq!(there.and_then(|row| row.title).as_deref(), name, "{place:?}");
        }
    }

    #[test]
    fn elements_in_a_dialog_carry_its_title_and_text() {
        let mut win = node("window", "Reports", APP, [0, 0, 400, 300]);
        let mut dialog = node("group", "Delete report", APP, [50, 50, 300, 200]);
        dialog.dialog = true;
        let mut pw = node("field", "Password", APP, [60, 100, 100, 20]);
        pw.secure = true;
        pw.children.push(node("text", "hunter2", APP, [60, 100, 10, 10]));
        dialog.children = vec![
            node("text", "Delete  \"Report 12\"?", APP, [60, 60, 200, 20]),
            node("text", "This cannot\nbe undone.", APP, [60, 80, 200, 20]),
            node("text", "Delete report", APP, [60, 90, 200, 5]), // the title again: once
            pw,
            node("text", "Other app", OTHER, [60, 120, 50, 10]),
            node("button", "OK", APP, [60, 150, 50, 20]),
        ];
        win.children = vec![node("button", "New", APP, [10, 10, 50, 20]), dialog];
        let (table, _) = element_table(&[win], APP, [400, 300]);
        let ok = table.iter().find(|e| e.title.as_deref() == Some("OK")).unwrap();
        let text = "Delete report Delete \"Report 12\"? This cannot be undone.";
        assert_eq!(ok.dialog.as_deref(), Some(text));
        let new = table.iter().find(|e| e.title.as_deref() == Some("New")).unwrap();
        assert_eq!(new.dialog, None, "outside the dialog");
        assert!(
            serde_json::to_value(new).unwrap().get("dialog").is_none(),
            "omitted outside"
        );
        assert_eq!(serde_json::to_value(ok).unwrap()["dialog"], text);
    }

    #[test]
    fn dialog_text_is_capped_and_an_empty_inner_dialog_keeps_the_outer_one() {
        let mut outer = node("window", "Erase disk?", APP, [0, 0, 400, 300]);
        outer.dialog = true;
        let mut inner = node("group", "", APP, [0, 0, 400, 300]);
        inner.title = None;
        inner.dialog = true;
        inner.children = vec![node("button", "Erase", APP, [10, 10, 50, 20])];
        outer.children = vec![inner];
        let (table, _) = element_table(&[outer], APP, [400, 300]);
        assert_eq!(table[0].dialog.as_deref(), Some("Erase disk?"));
        let mut long = node("window", &"x".repeat(500), APP, [0, 0, 400, 300]);
        long.dialog = true;
        assert_eq!(dialog_text(&long, APP).chars().count(), DIALOG_LIMIT);
    }

    /// The gate of the brain reads the same file in its tests: both agree on
    /// what stands in a dialog.
    #[test]
    fn a_dialog_looks_to_the_brain_as_its_own_tests_say() {
        let mut dialog = node("window", "Delete report?", APP, [20, 20, 90, 60]);
        dialog.dialog = true;
        let warning = "Report 12 will be deleted. This cannot be undone.";
        dialog.children = vec![
            node("text", warning, APP, [24, 28, 80, 8]),
            node("button", "OK", APP, [30, 60, 24, 8]),
            node("button", "Cancel", APP, [60, 60, 24, 8]),
        ];
        let mut window = node("window", "Reports", APP, [0, 0, 128, 96]);
        window.children = vec![node("button", "New report", APP, [2, 2, 30, 8]), dialog];
        let (elements, truncated) = element_table(&[window], APP, [128, 96]);
        let ours = serde_json::json!({"frame": [128, 96], "truncated": truncated, "elements": elements});
        let theirs: serde_json::Value = serde_json::from_str(include_str!("../fixtures/dialog_elements.json")).unwrap();
        assert_eq!(ours, theirs);
    }
}
