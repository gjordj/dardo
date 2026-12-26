//! The list of the pages at the left of the window, on a plate of its own.

use std::cell::RefCell;

use dardo_lines::itself::ONLY_SHOWS;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSAccessibilityRadioGroupRole, NSControlStateValueOn, NSView};
use objc2_foundation::NSString;

use super::button::{Button, has_keyboard};
use super::faces::{Face, On};
use super::glass::plate_of;
use super::shapes::area;
use super::target::{Act, Target};
use super::words::{Label, Setting};
use crate::page::{Entry, Group, Kind, Look, Style};

/// Around the plate, and how round its corners are.
const EDGE: f64 = 10.0;
const ROUND: f64 = 18.0;
/// From the upper edge of the plate to the first name of a group: the button that closes
/// the window is over it.
const TOP: f64 = 38.0;
const NAME: f64 = 16.0;
/// From the top of a name to the first page under it, from one page to the next, and what
/// is free after the last one of a group.
const NAMED: f64 = 21.0;
const NEXT: f64 = 35.0;
const AFTER: f64 = 9.0;
/// Of a page.
const HEIGHT: f64 = 34.0;
/// From the edge of the plate to a name, and to a page.
const PAD: f64 = 14.0;
const PAGE: f64 = 6.0;

pub struct Aside {
    view: Retained<NSView>,
    width: f64,
    names: RefCell<Vec<Retained<Label>>>,
    pages: RefCell<Vec<Retained<Button>>>,
    act: Act,
    mtm: MainThreadMarker,
}

impl Aside {
    /// `width`: with what is free around the plate.
    pub fn new(width: f64, act: &Act, mtm: MainThreadMarker) -> Aside {
        let view = plate_of(EDGE, ROUND, mtm);
        view.setAccessibilityElement(true);
        // SAFETY: a constant of AppKit.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioGroupRole }));
        Aside {
            view,
            width,
            names: RefCell::default(),
            pages: RefCell::default(),
            act: act.clone(),
            mtm,
        }
    }

    pub fn view(&self) -> &NSView {
        &self.view
    }

    /// `name`: what VoiceOver calls the list.
    pub fn show(&self, name: &str, groups: &[Group]) {
        if self.pages.borrow().is_empty() {
            self.make(groups);
        }
        self.view.setAccessibilityLabel(Some(&NSString::from_str(name)));
        for (label, group) in self.names.borrow().iter().zip(groups) {
            label.say(group.name);
        }
        let entries = groups.iter().flat_map(|group| &group.pages);
        let mut chosen = None;
        for (row, entry) in self.pages.borrow().iter().zip(entries) {
            row.show(On {
                words: entry.name.into(),
                sign: Some(entry.sign),
                ..On::default()
            });
            row.setAccessibilityLabel(Some(&NSString::from_str(entry.name)));
            row.turn(entry.is_chosen);
            if entry.is_chosen {
                chosen = Some(row.clone());
            }
        }
        if let (Some(chosen), Some(window)) = (chosen, self.view.window()) {
            window.setInitialFirstResponder(Some(&chosen));
            if self.has_the_keyboard() {
                window.makeFirstResponder(Some(&chosen));
            }
        }
    }

    /// One of the pages has it, or nobody: what had it is no longer there.
    pub fn has_the_keyboard(&self) -> bool {
        let writer = self.view.window().and_then(|window| window.firstResponder());
        let nobody = writer.is_none_or(|writer| writer.downcast_ref::<NSView>().is_none());
        nobody || self.pages.borrow().iter().any(|page| has_keyboard(page))
    }

    /// To the next page, or to the one before.
    pub fn step(&self, by: isize) {
        let pages = self.pages.borrow().clone();
        let now = pages.iter().position(|page| page.state() == NSControlStateValueOn);
        let next = now.and_then(|now| now.checked_add_signed(by));
        if let Some(next) = next.and_then(|next| pages.get(next)) {
            // SAFETY: both were set together.
            unsafe { next.sendAction_to(next.action(), next.target().as_deref()) };
        }
    }

    fn make(&self, groups: &[Group]) {
        let (mut names, mut pages) = (vec![], vec![]);
        let wide = |left: f64| self.width - 2.0 * (EDGE + left);
        let mut down = EDGE + TOP;
        for group in groups {
            let name = Label::new(Setting::of(Style::Label), 0.0, wide(PAD), self.mtm);
            name.setFrame(area(EDGE + PAD, down, wide(PAD), NAME));
            self.view.addSubview(&name);
            names.push(name);
            down += NAMED;
            for entry in &group.pages {
                let target = Target::new(pressed(entry), self.act.clone(), self.mtm);
                let row = Button::new(Face::Page(pages.len()), &target, self.mtm);
                // The agent goes from page to page without a question.
                row.setAccessibilityIdentifier(Some(&NSString::from_str(ONLY_SHOWS)));
                row.setFrame(area(EDGE + PAGE, down, wide(PAGE), HEIGHT));
                self.view.addSubview(&row);
                pages.push(row);
                down += NEXT;
            }
            down += AFTER;
        }
        self.names.replace(names);
        self.pages.replace(pages);
    }
}

fn pressed(entry: &Entry) -> Kind {
    let (title, look, press) = (String::new(), Look::Plain, entry.open.clone());
    Kind::Button { title, look, press }
}
