//! What only the windows know, and what the user has just asked them for.

use std::collections::BTreeSet;

use dardo_app::{Modifier, Refusal, Settings, Shortcut, TalkKey, View, Wish};
use dardo_language::ENGLISH;
use dardo_voice::{Input, login_item};

use crate::clock::Clock;
use crate::pages::first_steps;
use crate::shortcuts::{Key, Keyboard};
use crate::shown::Window;

/// The place of its key, as macOS numbers them.
pub const ESC: u16 = 53;

/// Everything a control can change by itself.
pub struct Own {
    pub clock: Clock,
    pub keyboard: Keyboard,
    pub login: Login,
    pub microphones: Vec<Input>,

    /// What they look for in the history.
    pub search: String,
    /// And among all that they can say.
    pub say: String,
    /// They see what the versions before the last ones brought, too.
    pub older: bool,
    /// Which of what they asked for they look at there, by when they said it. `None`:
    /// they see all of them.
    pub order: Option<f64>,
    /// It asks them there whether to delete it all.
    pub forgets: bool,

    /// What they write to have it among their words.
    pub new_word: String,
    /// The shortcut that they write.
    pub shortcut: Draft,

    /// The next keys they press are the ones to talk.
    pub is_recording: bool,
    /// Why the last ones cannot be.
    pub refusal: Option<Refusal>,
    /// What they have pressed since no modifier was down. `None`: none is.
    pub held: Option<Shortcut>,

    /// The app could do nothing without the first steps when it spoke last.
    pub was_needed: bool,
    /// And they waited for Claude Code, or were in their browser for it.
    pub was_waiting: bool,
    /// And it wanted to know where the icon is.
    pub was_sought: bool,
    /// What the app knows of the talk keys.
    pub talk_keys: Option<Result<TalkKey, String>>,

    /// For whoever holds the windows, in this order.
    pub todo: Vec<Todo>,
}

/// A shortcut that says a word for something longer, as the sentence that asks
/// for it.
#[derive(Default)]
pub struct Draft {
    pub text: String,
    /// What they say for the one that this is to be in place of.
    pub of: Option<String>,
    /// They pressed Return. Until they go on they see what is wrong with it.
    pub is_entered: bool,
}

/// Whether the app opens when the user logs in.
pub struct Login {
    pub state: login_item::State,
    pub trouble: Option<Trouble>,
}

/// It is not as they wanted.
pub struct Trouble {
    pub wanted: bool,
    /// What macOS says of it.
    pub why: String,
}

pub enum Todo {
    Wish(Wish),
    /// The box, or no box any more.
    Toggle,
    Open(Window),
    Copy(String),
    /// A page of the web, in their browser.
    Browse(String),
    OpenAtLogin(bool),
    Close(Window),
    /// The app hears where the icon is.
    Icon,
    /// Quit, and come back.
    Restart,
    Quit,
}

impl Default for Own {
    fn default() -> Own {
        Own {
            clock: Clock {
                now: 0.0,
                offset: |_| 0.0,
                is_twelve_hours: false,
                language: None,
            },
            keyboard: Keyboard::default(),
            login: Login {
                state: login_item::State::Off,
                trouble: None,
            },
            microphones: vec![],
            search: String::new(),
            say: String::new(),
            older: false,
            order: None,
            forgets: false,
            new_word: String::new(),
            shortcut: Draft::default(),
            is_recording: false,
            refusal: None,
            held: None,
            was_needed: false,
            was_waiting: false,
            was_sought: false,
            talk_keys: None,
            todo: vec![],
        }
    }
}

impl Own {
    pub fn wish(&mut self, wish: Wish) {
        self.todo.push(Todo::Wish(wish));
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Settings) + Send + 'static) {
        self.wish(Wish::Change(Box::new(change)));
    }

    /// The history opens with all of them, and not with the one that they looked at.
    pub fn open(&mut self, window: Window) {
        self.order = None;
        self.todo.push(Todo::Open(window));
    }

    pub fn copy(&mut self, text: String) {
        self.todo.push(Todo::Copy(text));
    }

    /// The app says elsewhere too which they are, or why they do not work.
    pub fn look_at_the_talk_keys(&mut self, settings: &Settings) {
        let keys = settings.talk_key();
        // The reason is for `dardo doctor`: they read it in the box, in their language.
        let trouble = self.keyboard.trouble(&keys, &ENGLISH.keys);
        let keys = trouble.map_or(Ok(keys), Err);
        if self.talk_keys.as_ref() != Some(&keys) {
            self.talk_keys = Some(keys.clone());
            self.wish(Wish::TalkKeys(keys));
        }
    }

    /// Esc leaves the ones to talk as they were, and after keys that cannot be
    /// it waits for others.
    pub fn pressed(&mut self, keys: Shortcut, settings: &Settings) {
        if !self.is_recording {
            return;
        }
        if let Some(held) = &mut self.held {
            held.code = keys.code;
        }
        if keys.code == Some(ESC) && keys.modifiers.is_empty() {
            return self.record(false);
        }
        let others = [Key::Open, Key::Stop];
        let others = others.map(|other| other.shortcut(settings));
        let others: Vec<_> = others.into_iter().flatten().collect();
        self.refusal = keys.refusal(&others);
        if self.refusal.is_none() {
            self.is_recording = false;
            self.change(move |settings| settings.talk = Some(keys));
        }
    }

    /// Some modifier is down, and these are all that are.
    pub fn hold(&mut self, modifiers: BTreeSet<Modifier>) {
        let held = self.held.get_or_insert_default();
        // While they let go of them, they mean the ones that were down before.
        if !modifiers.is_subset(&held.modifiers) {
            held.modifiers = modifiers;
        }
    }

    /// No modifier is down any more. Without another key they are the ones.
    pub fn let_go(&mut self, settings: &Settings) {
        let held = self.held.take();
        if let Some(alone) = held.filter(|held| held.code.is_none()) {
            self.pressed(alone, settings);
        }
    }

    pub fn record(&mut self, on: bool) {
        self.is_recording = on;
        self.refusal = None;
        self.held = None;
    }

    /// They see something else now, press Esc or say "cancel": what a page waited
    /// for does not come. Whether one waited.
    pub fn turn_away(&mut self) -> bool {
        let waited = self.is_recording || self.forgets || self.shortcut.is_entered;
        self.record(false);
        self.forgets = false;
        self.shortcut.is_entered = false;
        waited
    }

    /// What cannot wait for the user to look for it opens by itself, and goes
    /// once it is done.
    pub fn hear(&mut self, view: &View) {
        let is_needed = first_steps::is_needed(view);
        match (std::mem::replace(&mut self.was_needed, is_needed), is_needed) {
            (false, true) => self.open(Window::FirstSteps),
            (true, false) => self.todo.push(Todo::Close(Window::FirstSteps)),
            _ => {}
        }
        // From wherever they were, they come back to what is next.
        let waits = view.claude.as_ref().is_some_and(|claude| claude.comes);
        if std::mem::replace(&mut self.was_waiting, waits) && !waits && is_needed {
            self.open(Window::FirstSteps);
        }
        if !std::mem::replace(&mut self.was_sought, view.seeks_icon) && view.seeks_icon {
            self.todo.push(Todo::Icon);
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_app::Missing;

    use super::*;
    use crate::testing::samples::{installed, ready, without_claude};

    #[test]
    fn the_first_steps_open_by_themselves_once_and_go_once_they_are_done() {
        let mut own = Own::default();
        let mut comes_of = |view: &View| {
            own.hear(view);
            std::mem::take(&mut own.todo)
        };
        let nobody_knows_who_gets_it = View {
            sharing: None,
            ..installed()
        };
        assert!(comes_of(&nobody_knows_who_gets_it).is_empty());
        assert!(matches!(comes_of(&installed())[..], [Todo::Open(Window::FirstSteps)]));
        assert!(comes_of(&installed()).is_empty(), "they closed them");
        assert!(matches!(comes_of(&ready())[..], [Todo::Close(Window::FirstSteps)]));
        assert!(comes_of(&ready()).is_empty(), "they may read them again");
        let somebody_new_gets_it = View { asks: true, ..ready() };
        assert!(matches!(
            comes_of(&somebody_new_gets_it)[..],
            [Todo::Open(Window::FirstSteps)]
        ));
    }

    #[test]
    fn once_claude_code_has_come_they_come_back_to_what_is_next() {
        let mut own = Own::default();
        let mut comes_of = |view: &View| {
            own.hear(view);
            std::mem::take(&mut own.todo)
        };
        let is_back = |todo: &[Todo]| matches!(todo, [Todo::Open(Window::FirstSteps)]);
        let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
        assert!(
            is_back(&comes_of(&without_claude(program, false))),
            "it is the first of all"
        );
        assert!(comes_of(&without_claude(program, true)).is_empty());
        assert!(comes_of(&without_claude(sign_in, true)).is_empty(), "it goes on");
        assert!(is_back(&comes_of(&without_claude(None, false))));
        for missing in [program, sign_in] {
            assert!(comes_of(&without_claude(missing, true)).is_empty());
            assert!(is_back(&comes_of(&without_claude(missing, false))), "it did not work");
        }
        assert!(comes_of(&without_claude(sign_in, true)).is_empty());
        let nothing_is_next = View {
            claude: without_claude(None, false).claude,
            ..ready()
        };
        assert!(matches!(
            comes_of(&nothing_is_next)[..],
            [Todo::Close(Window::FirstSteps)]
        ));
    }

    #[test]
    fn the_app_hears_once_where_the_icon_is_each_time_it_asks() {
        let mut own = Own::default();
        let mut comes_of = |seeks_icon: bool| {
            let view = View { seeks_icon, ..ready() };
            own.hear(&view);
            std::mem::take(&mut own.todo)
        };
        for _ in 0..2 {
            assert!(comes_of(false).is_empty());
            assert!(matches!(comes_of(true)[..], [Todo::Icon]));
            assert!(comes_of(true).is_empty());
        }
    }

    #[test]
    fn the_app_hears_once_which_the_talk_keys_are_or_why_they_do_not_work() {
        let mut own = Own::default();
        let settings = Settings::default();
        own.look_at_the_talk_keys(&settings);
        own.look_at_the_talk_keys(&settings);
        assert!(matches!(own.wishes()[..], [Wish::TalkKeys(Ok(TalkKey::ControlTwice))]));
        own.keyboard.dictates = true;
        own.look_at_the_talk_keys(&settings);
        assert!(matches!(&own.wishes()[..], [Wish::TalkKeys(Err(why))] if why.starts_with("macOS starts")));
    }
}
