//! All the windows. Each is made the first time it opens, and is there until
//! the app ends.

use std::cell::{Cell, OnceCell};

use dardo_stage::brand::NAME;
use dardo_system::show_to_others;
use objc2::MainThreadMarker;
use objc2_app_kit::NSWindow;

use crate::draw::{Act, turn};
use crate::shell::{Frame, ManyPages, MenuBox, Moved, OnePage};
use crate::shown::{Content, Pages, Shown, Window};

/// How wide the first steps are.
const FIRST_STEPS: f64 = 548.0;

pub struct Windows {
    act: Act,
    moved: Moved,
    mtm: MainThreadMarker,
    pub menu_box: MenuBox,
    first_steps: OnceCell<OnePage>,
    /// The window with the list, and the page of it that they looked at last.
    pages: OnceCell<ManyPages>,
    at: Cell<Window>,
    /// Of the settings the last one.
    settings: Cell<Window>,
}

impl Windows {
    pub fn new(act: Act, moved: Moved, mtm: MainThreadMarker) -> Windows {
        Windows {
            menu_box: MenuBox::new(&act, moved.clone(), mtm),
            first_steps: OnceCell::new(),
            pages: OnceCell::new(),
            at: Cell::new(Window::General),
            settings: Cell::new(Window::General),
            act,
            moved,
            mtm,
        }
    }

    /// One that nobody has opened is not made for this.
    pub fn shown(&self) -> Vec<Shown> {
        let pages = self.pages.get().map(|pages| &pages.frame);
        let first_steps = self.first_steps.get().map(|one| &one.frame);
        let is_open = |frame: Option<&Frame>| frame.is_some_and(Frame::is_open);
        let all = [
            self.menu_box.is_open().then_some(Shown::Box),
            is_open(pages).then(|| Shown::Window(self.at.get())),
            is_open(first_steps).then_some(Shown::Window(Window::FirstSteps)),
        ];
        all.into_iter().flatten().collect()
    }

    pub fn show(&self, Content { pages, is_from_right }: Content, is_news: bool) {
        let window: &NSWindow = match &pages {
            Pages::Box(_) => self.menu_box.window(),
            Pages::FirstSteps(_) => &self.first_steps().frame.window,
            Pages::Looked(_) => &self.pages().frame.window,
        };
        let all = window.contentView().expect("each is made with its content");
        // First, for what finds its place meanwhile, and once more for what is new.
        turn(&all, is_from_right);
        match pages {
            Pages::Box(page) => self.menu_box.show(page, is_news),
            Pages::FirstSteps(page) => self.first_steps().show(page, is_news),
            Pages::Looked(looked) => self.pages().show(looked, is_news),
        }
        turn(&all, is_from_right);
    }

    /// Whether anybody else has them in a picture of the screen: all that are
    /// made, before the next one of them opens.
    pub fn show_to_others(&self, on: bool) {
        let pages = self.pages.get().map(|pages| &pages.frame);
        let first_steps = self.first_steps.get().map(|one| &one.frame);
        let frames = [pages, first_steps].into_iter().flatten();
        let all = frames.map(|frame| &*frame.window).chain([self.menu_box.window()]);
        all.for_each(|window| show_to_others(window, on));
    }

    /// They look at this one from now on, from its beginning.
    pub fn turn_to(&self, window: Window) -> &Frame {
        if window != Window::FirstSteps {
            let page = match window {
                Window::Settings => self.settings.get(),
                page => page,
            };
            self.at.set(page);
            if page.is_of_the_settings() {
                self.settings.set(page);
            }
            self.pages().begins();
        }
        self.frame(window)
    }

    pub fn frame(&self, window: Window) -> &Frame {
        match window {
            Window::FirstSteps => &self.first_steps().frame,
            _ => &self.pages().frame,
        }
    }

    fn first_steps(&self) -> &OnePage {
        let make = || OnePage::new(NAME, FIRST_STEPS, &self.act, self.moved.clone(), self.mtm);
        self.first_steps.get_or_init(make)
    }

    fn pages(&self) -> &ManyPages {
        let make = || ManyPages::new(&self.act, self.moved.clone(), self.mtm);
        self.pages.get_or_init(make)
    }
}
