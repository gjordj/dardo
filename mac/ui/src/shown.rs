//! What the user sees, and what somebody has to find out for it first.

use dardo_app::View;
use dardo_stage::brand::NAME;

use crate::own::Own;
use crate::page::Page;
use crate::pages::{first_steps, history, menu_box, my_words, settings, shortcuts};

/// A page that the user looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Box,
    Window(Window),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Settings,
    MyWords,
    Shortcuts,
    History,
    FirstSteps,
}

/// All there is to say of a window that is one page.
#[derive(Clone, Copy)]
pub struct Plain {
    pub window: Window,
    pub title: &'static str,
    pub width: f64,
    page: fn(&View, &Own) -> Page,
    needs: &'static [Need],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// What macOS allows. It changes while they look, and nobody tells.
    Permissions,
    /// Whether macOS dictates with the keys that mute it.
    Keyboard,
    Microphones,
    /// Whether the app opens when they log in.
    Login,
    /// Whether there is a newer version.
    Version,
}

/// What is in it, as values.
pub enum Content {
    Box(Page),
    Plain(Plain, Page),
    History {
        search: Page,
        /// And which of them they look at.
        orders: (Page, Option<usize>),
        forget: Page,
        order: Page,
    },
}

impl Window {
    /// In the order they have above: each is found by its number.
    pub const ALL: [Window; 5] = [
        Window::Settings,
        Window::MyWords,
        Window::Shortcuts,
        Window::History,
        Window::FirstSteps,
    ];

    /// Another window is another line here. `None`: the history is more than one
    /// page.
    pub fn plain(self) -> Option<Plain> {
        match self {
            Window::Settings => self.one(
                settings::TITLE,
                500.0,
                settings::page,
                &[Need::Login, Need::Microphones, Need::Version],
            ),
            Window::MyWords => self.one(my_words::TITLE, 380.0, my_words::page, &[]),
            Window::Shortcuts => self.one(shortcuts::TITLE, 500.0, shortcuts::page, &[]),
            Window::FirstSteps => self.one(NAME, 548.0, |view, _| first_steps::page(view), &[Need::Permissions]),
            Window::History => None,
        }
    }

    fn one(
        self,
        title: &'static str,
        width: f64,
        page: fn(&View, &Own) -> Page,
        needs: &'static [Need],
    ) -> Option<Plain> {
        Some(Plain {
            window: self,
            title,
            width,
            page,
            needs,
        })
    }
}

impl Shown {
    pub fn content(self, view: &View, own: &Own) -> Content {
        let window = match self {
            Shown::Box => return Content::Box(menu_box::page(view, own)),
            Shown::Window(window) => window,
        };
        match window.plain() {
            Some(plain) => Content::Plain(plain, (plain.page)(view, own)),
            None => Content::History {
                search: history::search(own),
                orders: history::orders(view, own),
                forget: history::forget(view, own),
                order: history::order(view, own),
            },
        }
    }

    pub fn needs(self) -> &'static [Need] {
        match self {
            Shown::Box => &[Need::Keyboard],
            Shown::Window(window) => window.plain().map(|plain| plain.needs).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_that_shows_it_finds_it_out() {
        let who = |need: Need| {
            let all = [Shown::Box].into_iter().chain(Window::ALL.map(Shown::Window));
            all.filter(move |shown| shown.needs().contains(&need))
                .collect::<Vec<_>>()
        };
        let [settings, first_steps] = [Window::Settings, Window::FirstSteps].map(Shown::Window);
        assert_eq!(who(Need::Permissions), [first_steps]);
        assert_eq!(who(Need::Keyboard), [Shown::Box]);
        assert_eq!(who(Need::Microphones), [settings]);
        assert_eq!(who(Need::Login), [settings]);
        assert_eq!(who(Need::Version), [settings]);
    }

    #[test]
    fn every_window_is_found_by_its_number() {
        for (number, window) in Window::ALL.into_iter().enumerate() {
            assert_eq!(window as usize, number, "{window:?}");
        }
    }
}
