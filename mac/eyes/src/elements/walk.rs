//! A walk through the windows of an app for what can be used or read in a
//! picture.

use std::collections::HashSet;
use std::rc::Rc;

use dardo_lines::buttons::plain;
use dardo_lines::secrets::{Secret, is_filled};
use dardo_protocol::brain::{AxElement, Hidden};
use dardo_system::{Attribute, Facts, Handle, Mapping, Point, Rect};

use super::Row;
use super::context::{NAME, cut, dialog_around, dialog_text, is_dialog, layer_of, own_name};
use super::open::open_containers;
use crate::budget::Budget;
use crate::closed::is_a_closed_page;
use crate::secrets::as_it_was;

/// What an element has from what it is in.
#[derive(Clone, Default)]
pub(super) struct Around {
    /// The nearest container with a name, for an element without one.
    pub ancestor: String,
    pub dialog: String,
    pub layer: Option<&'static str>,
    /// It is in something that opened in a web page: the walk began there, and did not come through that page.
    pub opened_in_a_page: bool,
}

struct Step {
    element: Handle,
    /// The number of the window that it is in, or of what is open.
    window: usize,
    around: Rc<Around>,
    /// The row of the control that it is in.
    of: Option<usize>,
    /// It opened over the app, and this is its own turn.
    is_open: bool,
    /// The walk came through a page on its way there.
    is_in_a_page: bool,
}

/// At most so many of the elements in these windows of an app, and of what is
/// open over them, and whether there may be more.
pub(super) fn walk(
    app: &Handle,
    windows: Vec<Handle>,
    picture: Mapping,
    most: usize,
    budget: Budget,
) -> (Vec<Row>, bool) {
    let open = open_containers(app, &windows)
        .into_iter()
        .map(|(open, opened_in_a_page)| {
            let around = Around {
                dialog: dialog_around(&open, false),
                opened_in_a_page,
                ..Around::default()
            };
            (open, around)
        });
    walk_through(open.collect(), windows, picture, most, budget)
}

/// The same of what is open, each with what is around it, and then of windows,
/// the front one first.
pub(super) fn walk_through(
    open: Vec<(Handle, Around)>,
    windows: Vec<Handle>,
    picture: Mapping,
    most: usize,
    mut budget: Budget,
) -> (Vec<Row>, bool) {
    let nothing = Rc::new(Around::default());
    let windows = windows.into_iter().zip(open.len()..).map(|(element, window)| Step {
        element,
        window,
        around: nothing.clone(),
        of: None,
        is_open: false,
        is_in_a_page: false,
    });
    let opened = open.iter().zip(0..).map(|((open, around), window)| Step {
        element: open.clone(),
        window,
        around: Rc::new(around.clone()),
        of: None,
        is_open: true,
        is_in_a_page: false,
    });
    // The last one is next.
    let mut left: Vec<Step> = opened.chain(windows).collect();
    left.reverse();
    let mut rows: Vec<Row> = Vec::new();
    let mut places: Vec<Inside> = Vec::new();
    let mut is_cut = false;
    while let Some(Step {
        element,
        window,
        around,
        of,
        is_open,
        is_in_a_page,
    }) = left.pop()
    {
        if rows.len() == most || !budget.take() {
            is_cut = true;
            break;
        }
        if !is_open && open.iter().any(|(open, _)| open.is(&*element)) {
            continue;
        }
        let Some((facts, children)) = element.facts_and_children() else {
            continue;
        };
        let facts = as_it_was(&element, facts);
        // In an open menu there is each one it could open, and it is nowhere.
        let is_closed = facts.role == "AXMenu" && around.layer == Some("menu") && !facts.area.is_some_and(shows);
        let is_page = facts.role == "AXWebArea";
        if facts.is_secret() || is_closed || is_page && !is_in_a_page && is_a_closed_page(&element) {
            continue;
        }
        let around = match layer_of(&facts) {
            Some(layer) if around.layer != Some(layer) => Rc::new(Around {
                layer: Some(layer),
                ..(*around).clone()
            }),
            _ => around,
        };
        let written = || Some(element.value().unwrap_or_default());
        let info = describe(&facts, written, &around, picture);
        if let Some((control, text)) = of.zip(info.as_ref().and_then(text_of)) {
            rows[control].info.first_text.get_or_insert(text);
        }
        let place = Inside { window, of };
        // The texts of a control that is not listed are those of no other one.
        let of = match is_usable(&facts) {
            true => info.is_some().then_some(rows.len()),
            false => of,
        };
        if !children.is_empty() && !facts.takes_text() {
            let inside = inside(&element, &facts, &around);
            let children = shown(&element, &facts).unwrap_or(children);
            left.extend(children.into_iter().rev().map(|element| Step {
                element,
                window,
                around: inside.clone(),
                of,
                is_open: false,
                is_in_a_page: is_in_a_page || is_page,
            }));
        }
        if let Some(mut info) = info {
            // The brain asks it of fields only, and a window has hundreds of other things.
            let in_page = facts.takes_text() && (is_in_a_page || around.opened_in_a_page);
            info.in_page = in_page.then_some(true);
            rows.push(Row { info, element, facts });
            places.push(place);
        }
    }
    (without_cards(rows, &places), is_cut)
}

/// Where a row was found.
struct Inside {
    window: usize,
    /// The row of the control that it is in.
    of: Option<usize>,
}

/// Beside the number of a card "Month" is that of the card. That number can come after it.
fn without_cards(mut rows: Vec<Row>, places: &[Inside]) -> Vec<Row> {
    let of_a_card = rows
        .iter()
        .zip(places)
        .filter(|(row, _)| row.facts.hides() == Some(Secret::Card));
    let windows: HashSet<usize> = of_a_card.map(|(_, place)| place.window).collect();
    if windows.is_empty() {
        return rows;
    }
    let beside = |(row, place): &(&mut Row, &Inside)| {
        windows.contains(&place.window) && row.facts.hides().is_none() && row.facts.may_be_of_a_card()
    };
    for (row, _) in rows.iter_mut().zip(places).filter(beside) {
        let chosen = row.info.value.take();
        let state = state(chosen.as_deref());
        row.info.hidden = Some(state);
        // Some lists are called what is chosen in them.
        let tells = |title: &mut String| state == Hidden::Filled && Some(&*title) == chosen.as_ref();
        row.info.title.take_if(tells);
        row.info.first_text = None;
        row.facts.found = Some(Secret::Card);
    }
    // What is chosen in a list can be a text in it.
    let is_told: Vec<bool> = places
        .iter()
        .map(|place| place.of.is_none_or(|of| rows[of].info.hidden.is_none()))
        .collect();
    let told = rows.into_iter().zip(is_told).filter(|(_, is_told)| *is_told);
    told.map(|(row, _)| row).collect()
}

/// What is in it nobody is told, but whether something is. Of a password not even that.
pub(super) fn is_only_named(facts: &Facts) -> bool {
    matches!(facts.hides(), Some(Secret::Card | Secret::Code))
}

/// All that is told of what somebody has written there.
pub(super) fn state(written: Option<&str>) -> Hidden {
    match written.is_some_and(is_filled) {
        true => Hidden::Filled,
        false => Hidden::Empty,
    }
}

/// Of a list its header and the rows that show: a thousand notes take longer
/// than anybody waits. `None`: it does not say, or is no list.
fn shown(list: &Handle, facts: &Facts) -> Option<Vec<Handle>> {
    if !matches!(facts.role.as_str(), "AXTable" | "AXOutline") {
        return None;
    }
    let mut read = list.read(&["AXHeader", "AXVisibleRows"]).into_iter();
    let header = read.next()?.and_then(Attribute::element);
    let rows = read.next()??.elements().filter(|rows| !rows.is_empty())?;
    Some(header.into_iter().chain(rows).collect())
}

fn inside(container: &Handle, facts: &Facts, around: &Rc<Around>) -> Rc<Around> {
    let ancestor = match (facts.role.as_str(), own_name(facts)) {
        // The title of a document says nothing of the buttons around it.
        ("AXWindow", _) => "",
        (_, "") => &around.ancestor,
        (_, name) => cut(name, NAME),
    };
    let dialog = is_dialog(facts).then(|| dialog_text(container, facts));
    if dialog.is_none() && ancestor == around.ancestor {
        return around.clone();
    }
    Rc::new(Around {
        ancestor: ancestor.to_string(),
        dialog: dialog.unwrap_or_else(|| around.dialog.clone()),
        layer: around.layer,
        opened_in_a_page: around.opened_in_a_page,
    })
}

/// To click on or to write in, and not only to read.
pub(super) fn is_usable(facts: &Facts) -> bool {
    facts.takes_text() || facts.is_control() || matches!(facts.role.as_str(), "AXCell" | "AXRow")
}

/// Of a text what it says first.
fn text_of(info: &AxElement) -> Option<String> {
    let value = info.value.as_deref().filter(|_| info.role == "AXStaticText")?;
    first_line(value).map(str::to_string)
}

/// The first line that says something. One with only a sign is an icon.
fn first_line(text: &str) -> Option<&str> {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| !plain(line).is_empty())
}

/// `written`: what is written in it, unless that is nobody's business. Of what [`is_only_named`] it goes no further.
/// `None`: nothing to use or to read, or not in the picture.
pub(super) fn describe(
    facts: &Facts,
    written: impl FnOnce() -> Option<String>,
    around: &Around,
    picture: Mapping,
) -> Option<AxElement> {
    let is_field = facts.is_field();
    let is_listed = is_field
        || facts.is_control()
        || matches!(facts.role.as_str(), "AXStaticText" | "AXCell" | "AXRow" | "AXImage");
    let [x, y, w, h] = place(facts.area.filter(|_| is_listed)?, picture)?;
    let written = written();
    let hidden = is_only_named(facts).then(|| state(written.as_deref()));
    let value = written.as_deref().unwrap_or_default();
    // Of a field that nobody read, its kind says enough.
    let is_known = !value.is_empty() || is_field && written.is_none();
    let is_named = [&facts.title, &facts.label, &facts.placeholder, &facts.id]
        .iter()
        .any(|name| !name.is_empty());
    let ancestor = match is_named || !facts.help.is_empty() {
        true => "",
        false => &around.ancestor,
    };
    // A control without a name is still one to click on when something says
    // what it is.
    let has_a_hint = facts.is_control() && !(facts.help.is_empty() && ancestor.is_empty());
    let some = |text: &str| (!text.is_empty()).then(|| text.to_string());
    // Each line of a name is a text by itself.
    let first_text = first_line(own_name(facts)).filter(|line| *line != own_name(facts).trim());
    (is_named || is_known || has_a_hint).then(|| AxElement {
        role: reported_role(facts).to_string(),
        title: some(&facts.title),
        label: some(&facts.label),
        placeholder: some(&facts.placeholder),
        id: some(&facts.id),
        value: some(cut(value, NAME)).filter(|_| hidden.is_none()),
        hidden,
        help: some(cut(&facts.help, NAME)),
        ancestor: some(ancestor),
        dialog: some(&around.dialog),
        layer: around.layer.map(str::to_string),
        first_text: first_text.map(|line| cut(line, NAME).to_string()),
        enabled: (!facts.enabled).then_some(false),
        x,
        y,
        w,
        h,
        ..AxElement::default()
    })
}

/// In pixels of the picture, cut off where it ends. Not of what starts
/// outside of it, or does not show.
pub(super) fn place(area: Rect, picture: Mapping) -> Option<[i64; 4]> {
    if !shows(area) {
        return None;
    }
    let (x, y) = picture.in_picture(Point::new(area.x, area.y))?;
    let end = Point::new(
        area.right().min(picture.area.right() - 0.5),
        area.bottom().min(picture.area.bottom() - 0.5),
    );
    let (right, bottom) = picture.in_picture(end)?;
    Some([x, y, (right - x).max(1), (bottom - y).max(1)])
}

/// Less is nothing to see.
pub(super) fn shows(area: Rect) -> bool {
    area.w > 1.0 && area.h > 1.0
}

/// A search field says so in its subrole. The brain lets Return in one go
/// without asking, and never because of a label.
pub(super) fn reported_role(facts: &Facts) -> &str {
    match (facts.role.as_str(), facts.subrole.as_str()) {
        _ if facts.is_secret() => "AXSecureTextField",
        ("AXTextField", "AXSearchField") => "AXSearchField",
        (role, _) => role,
    }
}
