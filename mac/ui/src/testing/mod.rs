//! What a user does with a page, without a window, and the windows without
//! the user's screen.

mod picture;
pub mod samples;

use dardo_app::{Settings, View, Wish};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSButton, NSColor};
use objc2_foundation::NSSize;

use crate::page::{Control, Kind, Page, Seconds, ToPress};
use crate::pages::limits::beside_the_icon;
use crate::shell::icon::dress;

pub use crate::app::App;
pub use crate::draw::{Act, Floor, List, Sheet, turn};
pub use crate::own::{Draft, Own, Todo};
pub use crate::run::run_on;
pub use crate::shown::{Body, Content, Looked, Pages, Shown, Window};
pub use crate::windows::Windows;
pub use picture::OffScreen;

/// What there is of it in the menu bar, without one, and how large that is.
pub fn in_the_menu_bar(view: &View, own: &Own, mtm: MainThreadMarker) -> (Retained<NSButton>, NSSize) {
    let button = NSButton::new(mtm);
    // What stands in the menu bar has the colour of its letters.
    button.setContentTintColor(Some(&NSColor::labelColor()));
    button.setBordered(false);
    let used = beside_the_icon(view, || own.clock);
    let number = used.as_ref().map_or("", |(number, _)| number);
    dress(&button, view.status(), number);
    let size = NSSize::new(button.fittingSize().width, 24.0);
    (button, size)
}

/// What a page is made of.
pub mod page {
    pub use crate::page::*;
}

/// The Mac the windows are on.
pub mod host {
    pub use crate::clock::Clock;
    pub use crate::host::*;
    pub use crate::own::Login;
    pub use crate::place::Display;
    pub use crate::shortcuts::Key;
    pub use crate::this_mac::ThisMac;
}

impl Page {
    /// All there is to read, in its order.
    pub fn words(&self) -> Vec<&str> {
        let texts = self.0.iter().flat_map(|row| [&*row.words, &*row.then, &*row.note]);
        texts.filter(|text| !text.is_empty()).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    fn find(&self, name: &str) -> Option<&Kind> {
        let controls = self.0.iter().flat_map(|row| &row.controls);
        let Control { kind, .. } = controls.into_iter().find(|control| control.name == name)?;
        Some(kind)
    }

    fn control(&self, name: &str) -> &Kind {
        let names = || {
            self.0
                .iter()
                .flat_map(|row| &row.controls)
                .map(|control| &*control.name)
        };
        self.find(name)
            .unwrap_or_else(|| panic!("no {name:?} in {:?}", names().collect::<Vec<_>>()))
    }

    pub fn press(&self, name: &str, own: &mut Own) {
        match self.control(name) {
            Kind::Button { press, .. } => press.run((), own),
            _ => panic!("{name:?} is no button"),
        }
    }

    /// The words of a row, which can be clicked.
    pub fn open(&self, words: &str, own: &mut Own) {
        let row = self.0.iter().find(|row| row.words == words);
        let press = row.and_then(|row| row.press.as_ref());
        press.unwrap_or_else(|| panic!("{words:?} opens nothing")).run((), own);
    }

    pub fn write(&self, name: &str, text: &str, own: &mut Own) {
        match self.control(name) {
            Kind::Field { typed, .. } => typed.run(text.into(), own),
            _ => panic!("{name:?} is no field"),
        }
    }

    pub fn enter(&self, name: &str, own: &mut Own) {
        match self.control(name) {
            Kind::Field { entered, .. } => entered.run((), own),
            _ => panic!("{name:?} is no field"),
        }
    }

    pub fn is_on(&self, name: &str) -> bool {
        match self.control(name) {
            Kind::Switch { is_on, .. } => *is_on,
            _ => panic!("{name:?} is no switch"),
        }
    }

    pub fn turn(&self, name: &str, on: bool, own: &mut Own) {
        match self.control(name) {
            Kind::Switch { turn, .. } => turn.run(on, own),
            _ => panic!("{name:?} is no switch"),
        }
    }

    pub fn seconds(&self, name: &str) -> Seconds {
        match self.control(name) {
            Kind::Seconds { seconds, .. } => *seconds,
            _ => panic!("{name:?} has no seconds"),
        }
    }

    pub fn set(&self, name: &str, seconds: u8, own: &mut Own) {
        match self.control(name) {
            Kind::Seconds { set, .. } => set.run(seconds, own),
            _ => panic!("{name:?} has no seconds"),
        }
    }

    /// The options, or the ways, and the one that is chosen.
    pub fn options(&self, name: &str) -> (Vec<&str>, Option<&str>) {
        let (options, chosen): (Vec<&str>, _) = match self.control(name) {
            Kind::Choice { options, chosen, .. } => (options.iter().map(|option| &*option.words).collect(), chosen),
            Kind::Ways { ways, chosen, .. } => (ways.iter().map(|(_, words)| &**words).collect(), chosen),
            _ => panic!("{name:?} is no choice"),
        };
        let chosen = chosen.map(|place| options[place]);
        (options, chosen)
    }

    /// What each option shows in place of its words.
    pub fn keys(&self, name: &str) -> Vec<Option<&ToPress>> {
        match self.control(name) {
            Kind::Choice { options, .. } => options.iter().map(|option| option.keys.as_ref()).collect(),
            _ => panic!("{name:?} is no choice"),
        }
    }

    pub fn choose(&self, name: &str, option: &str, own: &mut Own) {
        let (options, _) = self.options(name);
        let place = options.iter().position(|one| *one == option);
        let place = place.unwrap_or_else(|| panic!("no {option:?} in {options:?}"));
        if let Kind::Choice { choose, .. } | Kind::Ways { choose, .. } = self.control(name) {
            choose.run(place, own);
        }
    }
}

impl Own {
    /// What has gone to the app since the last time.
    pub fn wishes(&mut self) -> Vec<Wish> {
        let mut wishes = vec![];
        for todo in std::mem::take(&mut self.todo) {
            match todo {
                Todo::Wish(wish) => wishes.push(wish),
                other => self.todo.push(other),
            }
        }
        wishes
    }

    /// These settings, once the app has done what the user wants.
    pub fn changed(&mut self, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        for wish in self.wishes() {
            match wish {
                Wish::Change(change) => change(&mut settings),
                _ => panic!("it is no change of the settings"),
            }
        }
        settings
    }
}
