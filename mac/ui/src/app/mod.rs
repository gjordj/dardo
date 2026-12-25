//! What the windows know and do. All that the app says comes in here, and all
//! that the user does.

mod asked;
mod finding;
mod keys;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dardo_app::{Shortcut, View, Wish};
use dardo_language::texts;
use dardo_system::spawn_on_main;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSMenu, NSWindow};
use objc2_foundation::NSTimer;
use tokio::sync::mpsc::UnboundedSender;

use crate::clock::Clock;
use crate::draw::Act;
use crate::host::Host;
use crate::own::{Own, Todo};
use crate::pages::first_steps;
use crate::pages::how::how;
use crate::pages::limits::beside_the_icon;
use crate::place::{Display, below};
use crate::shell::{Icon, menu};
use crate::shortcuts::Key;
use crate::shown::{Shown, Window};
use crate::windows::Windows;

pub use asked::Asked;

/// AppKit calls back while it shows something: nothing is borrowed then.
pub struct App {
    me: Weak<App>,
    mtm: MainThreadMarker,
    host: Rc<dyn Host>,
    view: RefCell<View>,
    own: RefCell<Own>,
    /// `None`: the user has quit.
    wishes: RefCell<Option<UnboundedSender<Wish>>>,
    /// The shortcuts that are ours now.
    ours: RefCell<Vec<(Key, Shortcut)>>,
    /// They hold the one to talk.
    talks: Cell<bool>,
    /// What the user saw a moment ago.
    seen: RefCell<Vec<Shown>>,
    /// There while the user sees what macOS allows.
    each_second: RefCell<Option<Retained<NSTimer>>>,
    act: Act,
    icon: Option<Icon>,
    windows: Windows,
}

impl App {
    pub fn new(host: Rc<dyn Host>, wishes: UnboundedSender<Wish>, mtm: MainThreadMarker) -> Rc<App> {
        let app = Rc::new_cyclic(|me: &Weak<App>| {
            let app = me.clone();
            let act: Act = Rc::new(move |what| {
                if let Some(app) = app.upgrade() {
                    app.act(what);
                }
            });
            let app = me.clone();
            let moved = Rc::new(move || {
                if let Some(app) = app.upgrade() {
                    app.moved();
                }
            });
            let mut own = Own::default();
            own.keyboard.dictates = host.dictates();
            App {
                me: me.clone(),
                mtm,
                view: RefCell::default(),
                own: RefCell::new(own),
                wishes: RefCell::new(Some(wishes)),
                ours: RefCell::default(),
                talks: Cell::new(false),
                seen: RefCell::default(),
                each_second: RefCell::default(),
                icon: host.status_item().and_then(|item| Icon::new(item, &act, mtm)),
                windows: Windows::new(act.clone(), moved, mtm),
                act,
                host,
            }
        });
        // The first layout takes AppKit its time: now, and not when the user
        // waits for the box.
        if let Some(display) = app.host.displays().first() {
            app.draw(Shown::Box, true);
            app.windows.menu_box.place(None, *display);
        }
        app
    }

    /// The app says how things are now.
    pub fn hear(&self, view: View) {
        self.own.borrow_mut().hear(&view);
        self.view.replace(view);
        self.follow(true);
    }

    /// The user did something with a control.
    fn act(&self, what: Box<dyn FnOnce(&mut Own)>) {
        what(&mut self.own.borrow_mut());
        self.follow(false);
    }

    /// A window has closed.
    fn moved(&self) {
        self.follow(true);
        let app = self.me.clone();
        // In a moment: another one of ours may open in its place, or they went to
        // another app and macOS has yet to say so.
        spawn_on_main(self.mtm, async move {
            if let Some(app) = app.upgrade().filter(|app| app.shown().is_empty()) {
                app.host.leave();
            }
        });
    }

    /// Does what comes of it, and shows how things are then.
    fn follow(&self, is_news: bool) {
        loop {
            self.look();
            self.grab();
            let todo = std::mem::take(&mut self.own.borrow_mut().todo);
            if todo.is_empty() {
                break;
            }
            todo.into_iter().for_each(|one| self.does(one));
        }
        self.show(is_news);
    }

    fn does(&self, todo: Todo) {
        match todo {
            Todo::Wish(wish) => self.wish(wish),
            Todo::Toggle => self.clicked(),
            Todo::Open(window) => {
                self.open(window, true);
            }
            Todo::Copy(text) => self.host.copy(&text),
            Todo::Browse(page) => self.host.browse(&page),
            Todo::OpenAtLogin(on) => self.later(self.host.open_at_login(on), |own, login| own.login = login),
            Todo::Close(window) => self.windows.frame(window).close(),
            Todo::Icon => {
                let displays = self.host.displays();
                let place = self.icon.as_ref().and_then(|icon| icon.place(&displays));
                self.wish(Wish::Icon(place.and_then(|(icon, _)| below(icon, &displays))));
            }
            Todo::Restart => {
                self.host.come_back();
                self.host.quit();
            }
            Todo::Quit => self.host.quit(),
        }
    }

    fn wish(&self, wish: Wish) {
        if let Some(wishes) = &*self.wishes.borrow() {
            // An app that is gone has nothing to do any more.
            let _ = wishes.send(wish);
        }
    }

    /// The user quits: nobody wishes for anything any more, and the app puts
    /// everything back.
    pub fn end(&self) {
        self.wishes.take();
    }

    /// Of the program, for the keys of its menus.
    pub fn menu(&self) -> Retained<NSMenu> {
        let texts = texts(self.view.borrow().shown_in);
        menu::main(&self.act, &texts.menu, self.mtm)
    }

    /// The app was opened while it runs.
    pub fn open_again(&self) {
        let is_new = first_steps::is_needed(&self.view.borrow());
        self.open(if is_new { Window::FirstSteps } else { Window::Settings }, true);
        self.follow(true);
    }

    fn toggle(&self) {
        if self.windows.menu_box.is_open() {
            self.windows.menu_box.close();
        } else {
            self.open_box();
        }
    }

    /// On the icon.
    pub fn clicked(&self) {
        if !self.windows.menu_box.has_just_closed() {
            self.toggle();
        }
    }

    /// `None`: there is no display.
    fn open_box(&self) -> Option<&NSWindow> {
        let displays = self.host.displays();
        let under_the_pointer = Display::at(self.host.pointer(), &displays)?;
        let icon = self.icon.as_ref().and_then(|icon| icon.place(&displays));
        let (under, display) = match icon {
            Some((icon, display)) => (Some(icon), display),
            None => (None, *under_the_pointer),
        };
        // It has all it shows, and its size, before anybody sees it.
        self.draw(Shown::Box, true);
        let window = self.windows.menu_box.open(under, display);
        self.host.front(window);
        self.follow(true);
        Some(window)
    }

    fn open(&self, window: Window, in_front: bool) -> &NSWindow {
        let frame = self.windows.turn_to(window);
        if in_front {
            self.windows.menu_box.close();
        }
        frame.opens();
        self.show(true);
        match in_front {
            true => self.host.front(&frame.window),
            false => self.host.behind(&frame.window),
        }
        &frame.window
    }

    pub fn shown(&self) -> Vec<Shown> {
        self.windows.shown()
    }

    /// Only what is open: nobody sees the rest.
    fn show(&self, is_news: bool) {
        self.windows.show_to_others(self.view.borrow().settings.in_screenshots);
        for shown in self.shown() {
            self.draw(shown, is_news);
        }
        if let Some(icon) = &self.icon {
            let view = self.view.borrow();
            let used = beside_the_icon(&view, || self.clock());
            icon.show(view.status(), &how(&view), used.as_ref());
        }
    }

    fn clock(&self) -> Clock {
        Clock {
            language: self.view.borrow().shown_in,
            ..self.host.clock()
        }
    }

    fn draw(&self, shown: Shown, is_news: bool) {
        self.own.borrow_mut().clock = self.clock();
        let content = shown.content(&self.view.borrow(), &self.own.borrow());
        self.windows.show(content, is_news);
    }
}
