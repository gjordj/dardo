//! All the windows. Each is made the first time it opens, and is there until
//! the app ends.

use std::cell::OnceCell;

use dardo_system::show_to_others;
use objc2::MainThreadMarker;

use crate::draw::Act;
use crate::shell::{Frame, History, MenuBox, Moved, OnePage};
use crate::shown::{Content, Plain, Shown, Window};

pub struct Windows {
    act: Act,
    moved: Moved,
    mtm: MainThreadMarker,
    pub menu_box: MenuBox,
    /// Each at the number of its window.
    plain: [OnceCell<OnePage>; Window::ALL.len()],
    history: OnceCell<History>,
}

impl Windows {
    pub fn new(act: Act, moved: Moved, mtm: MainThreadMarker) -> Windows {
        Windows {
            menu_box: MenuBox::new(&act, moved.clone(), mtm),
            plain: Default::default(),
            history: OnceCell::new(),
            act,
            moved,
            mtm,
        }
    }

    pub fn shown(&self) -> Vec<Shown> {
        let menu_box = self.menu_box.is_open().then_some(Shown::Box);
        let windows = Window::ALL.into_iter().filter(|window| self.is_open(*window));
        menu_box.into_iter().chain(windows.map(Shown::Window)).collect()
    }

    /// One that nobody has opened is not made for this.
    fn is_open(&self, window: Window) -> bool {
        let frame = match window.plain() {
            Some(plain) => self.plain[plain.window as usize].get().map(|one| &one.frame),
            None => self.history.get().map(|history| &history.frame),
        };
        frame.is_some_and(Frame::is_open)
    }

    pub fn show(&self, content: Content, is_news: bool) {
        match content {
            Content::Box(page) => self.menu_box.show(page, is_news),
            Content::Plain(plain, page) => self.one_page(plain).show(page, is_news),
            Content::History {
                search,
                orders,
                forget,
                order,
            } => self.history().show([search, forget, order], orders, is_news),
        }
    }

    /// Whether anybody else has them in a picture of the screen: all that are
    /// made, before the next one of them opens.
    pub fn show_to_others(&self, on: bool) {
        let plain = self.plain.iter().filter_map(OnceCell::get).map(|one| &one.frame);
        let history = self.history.get().map(|history| &history.frame);
        let frames = plain.chain(history).map(|frame| &*frame.window);
        let all = frames.chain([self.menu_box.window()]);
        all.for_each(|window| show_to_others(window, on));
    }

    /// It comes to the front, with what it shows in its place.
    pub fn reveal(&self, window: Window) {
        if window == Window::History {
            self.history().reveal();
        }
    }

    pub fn frame(&self, window: Window) -> &Frame {
        match window.plain() {
            Some(plain) => &self.one_page(plain).frame,
            None => &self.history().frame,
        }
    }

    fn one_page(&self, plain: Plain) -> &OnePage {
        let make = || OnePage::new(plain.title, plain.width, &self.act, self.moved.clone(), self.mtm);
        self.plain[plain.window as usize].get_or_init(make)
    }

    fn history(&self) -> &History {
        self.history
            .get_or_init(|| History::new(&self.act, self.moved.clone(), self.mtm))
    }
}
