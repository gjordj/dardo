//! What the user presses, in every app and in ours.

use std::rc::Rc;

use dardo_app::Wish;
use objc2_app_kit::{NSEvent, NSEventType};

use super::App;
use crate::host::Told;
use crate::own::ESC;
use crate::shortcuts::{self, Key};

/// The places of the keys that move through a menu, as macOS numbers them.
const RETURN: u16 = 36;
const DOWN: u16 = 125;
const UP: u16 = 126;

impl App {
    /// Has the shortcuts that the settings say, and no others.
    pub(super) fn grab(&self) {
        let settings = self.view.borrow().settings.clone();
        let mut own = self.own.borrow_mut();
        let wanted = shortcuts::wanted(&settings, own.is_recording);
        if *self.ours.borrow() != wanted {
            let taken = self.host.grab(&wanted, self.told());
            // While they choose others, nothing is known to be better.
            if !own.is_recording {
                own.keyboard.taken = taken;
            }
            self.ours.replace(wanted);
            // Nobody hears an old one go up.
            if self.talks.take() {
                self.wish(Wish::Talk(false));
            }
        }
        own.look_at_the_talk_keys(&settings);
    }

    fn told(&self) -> Told {
        let me = self.me.clone();
        Rc::new(move |key, is_down| {
            let Some(app) = me.upgrade() else { return };
            match key {
                Key::Talk => {
                    app.talks.set(is_down);
                    app.wish(Wish::Talk(is_down));
                }
                Key::Open if is_down => app.toggle(),
                Key::Stop if is_down => app.wish(Wish::Stop),
                Key::Open | Key::Stop => {}
            }
        })
    }

    /// In one of our windows. `true`: nobody else gets it.
    pub fn key_down(&self, event: &NSEvent) -> bool {
        let flags = event.modifierFlags().0 as u64;
        let is_modifier = event.r#type() == NSEventType::FlagsChanged;
        let keys = shortcuts::from_flags(event.keyCode(), flags);
        if self.own.borrow().is_recording {
            let settings = self.view.borrow().settings.clone();
            self.act(Box::new(move |own| match is_modifier {
                true if shortcuts::are_down(flags) => own.hold(keys.modifiers),
                true => own.let_go(&settings),
                false => own.pressed(keys, &settings),
            }));
            // AppKit wants to know which modifiers are down.
            return !is_modifier;
        }
        if is_modifier || !keys.modifiers.is_empty() {
            return false;
        }
        let menu_box = &self.windows.menu_box;
        match event.keyCode() {
            // It keeps what a window asks about. Return is no yes to it.
            ESC if !menu_box.is_open() => return self.cancel(),
            _ if !menu_box.is_open() => return false,
            ESC => menu_box.close(),
            DOWN => menu_box.step(1),
            UP => menu_box.step(-1),
            RETURN => return menu_box.press(),
            _ => return false,
        }
        true
    }
}
