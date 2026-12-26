//! What is open over an app: its menus, popovers, sheets and dialogs. Found
//! without walking the app, so that no limit cuts them.

use dardo_system::{Attribute, Facts, Handle};

use super::context::layer_of;
use super::walk::shows;
use crate::secrets::WEB_AREA;

/// How far up from the element with the keys what opened is looked for.
const PARENTS: usize = 16;

/// Each with whether it opened in a web page.
pub(super) fn open_containers(app: &Handle, windows: &[Handle]) -> Vec<(Handle, bool)> {
    let mut open: Vec<(Handle, bool)> = Vec::new();
    let mut add = |element: Handle, facts: &Facts, in_a_page: bool| {
        // A menu that is closed is there too, and nowhere.
        let shows = facts.area.is_some_and(shows);
        if layer_of(facts).is_some() && shows && !open.iter().any(|(known, _)| known.is(&*element)) {
            open.push((element, in_a_page));
        }
    };
    // Menus of a right click and of a pop-up button.
    for child in app.children() {
        if let Some(facts) = child.facts() {
            add(child, &facts, false);
        }
    }
    for window in windows {
        let Some((facts, children)) = window.facts_and_children() else {
            continue;
        };
        add(window.clone(), &facts, false);
        for child in children {
            if let Some(facts) = child.facts() {
                add(child, &facts, false);
            }
        }
    }
    for child in open_in_menu_bar(app) {
        if let Some(facts) = child.facts() {
            add(child, &facts, false);
        }
    }
    // The keys go to what just opened, wherever it is: also deep in a page.
    let mut around_keys = app.focused().into_iter().flat_map(|focused| focused.outwards());
    for _ in 0..PARENTS {
        let Some((element, facts)) = around_keys.next() else {
            break;
        };
        if layer_of(&facts).is_some() {
            add(element, &facts, around_keys.any(|(_, facts)| facts.role == WEB_AREA));
            break;
        }
        if matches!(facts.role.as_str(), "AXWindow" | "AXApplication") {
            break;
        }
    }
    open
}

fn open_in_menu_bar(app: &Handle) -> Vec<Handle> {
    let items = app.element("AXMenuBar").map(|bar| bar.children()).unwrap_or_default();
    let menus = |item: Handle| {
        let mut read = item.read(&["AXSelected", "AXChildren"]).into_iter().flatten();
        match (read.next(), read.next()) {
            (Some(Attribute::Flag(true)), Some(Attribute::Elements(menus))) => menus,
            _ => Vec::new(),
        }
    };
    items.into_iter().flat_map(menus).collect()
}
