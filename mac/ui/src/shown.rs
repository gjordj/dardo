//! What the user sees, and what somebody has to find out for it first.

use dardo_app::View;
use dardo_language::texts;
use dardo_language::window::Texts;

use crate::own::Own;
use crate::page::{Control, Do, Entry, Group, Page, Sign, head, search};
use crate::pages::{
    before_it_acts, first_steps, general, history, menu_box, my_words, news, privacy, say, shortcuts, version,
};

/// A page that the user looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Box,
    Window(Window),
}

/// What opens by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    // The pages of one window, in the order that they have in its list. Each is found
    // by its number.
    Say,
    News,
    MyWords,
    Shortcuts,
    History,
    General,
    BeforeItActs,
    Privacy,
    /// A window of its own.
    FirstSteps,
    /// Of the pages of the settings the one that they looked at last.
    Settings,
}

type Name = fn(&Texts) -> &'static str;

/// Its sign in the list, its name, and what is on it.
type Listed = (Sign, Name, On);

#[derive(Clone, Copy)]
enum On {
    One(fn(&View, &Own) -> Page),
    /// It is more than one page.
    More(fn(&View, &Own) -> Body),
}

/// The list of the pages: those that belong together, under a name.
const LIST: [(Name, &[Window]); 3] = [
    (|texts| texts.learn, &[Window::Say, Window::News]),
    (
        |texts| texts.yours,
        &[Window::MyWords, Window::Shortcuts, Window::History],
    ),
    (
        |texts| texts.settings,
        &[Window::General, Window::BeforeItActs, Window::Privacy],
    ),
];

impl Window {
    /// So many of them are in the list.
    pub const LISTED: usize = Window::FirstSteps as usize;

    /// Another page is another line here, and its place in `LIST`.
    fn listed(self) -> Option<Listed> {
        let listed: Listed = match self {
            Window::Say => (Sign::Spark, |texts| texts.say, On::One(say::page)),
            Window::News => (Sign::Gift, |texts| texts.news, On::One(news::page)),
            Window::MyWords => (Sign::Words, |texts| texts.my_words, On::One(my_words::page)),
            Window::Shortcuts => (Sign::Shortcuts, |texts| texts.shortcuts, On::One(shortcuts::page)),
            Window::History => (Sign::History, |texts| texts.history, On::More(history::body)),
            Window::General => (Sign::Microphone, |texts| texts.general, On::One(general::page)),
            Window::BeforeItActs => (Sign::Timer, |texts| texts.before_it_acts, On::One(before_it_acts::page)),
            Window::Privacy => (Sign::Shield, |texts| texts.privacy, On::One(privacy::page)),
            Window::FirstSteps | Window::Settings => return None,
        };
        Some(listed)
    }

    /// At the other end of its title.
    fn beside(self, view: &View, own: &Own) -> Option<Control> {
        let texts = &texts(view.shown_in).window;
        match self {
            Window::Say => {
                let typed = |text, own: &mut Own| own.say = text;
                Some(search(&own.say, texts.search, typed).named(texts.search_say))
            }
            Window::History => Some(history::beside(view, own)),
            _ => None,
        }
    }

    pub fn is_of_the_settings(self) -> bool {
        matches!(self, Window::General | Window::BeforeItActs | Window::Privacy)
    }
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
pub struct Content {
    pub pages: Pages,
    /// One reads all of it from there.
    pub is_from_right: bool,
}

pub enum Pages {
    Box(Page),
    FirstSteps(Page),
    Looked(Looked),
}

/// The window with the list, and the page of it that they look at.
pub struct Looked {
    pub window: Window,
    pub title: &'static str,
    /// And what VoiceOver calls it.
    pub list: (&'static str, Vec<Group>),
    /// Under the list.
    pub foot: Page,
    /// The title, and what stands at its other end.
    pub head: Page,
    pub body: Body,
}

pub enum Body {
    /// One scrolls it when it is long.
    Page(Page),
    /// So many rows that only those one sees are made, and what stays in sight under
    /// them.
    Long {
        /// What VoiceOver calls them.
        name: &'static str,
        rows: Page,
        under: Page,
    },
}

impl Looked {
    fn of(window: Window, (_, name, on): Listed, view: &View, own: &Own) -> Looked {
        let texts = &texts(view.shown_in).window;
        let title = name(texts);
        let row = match window.beside(view, own) {
            Some(beside) => head(title).with(beside),
            None => head(title),
        };
        Looked {
            window,
            title,
            list: (texts.pages, groups(texts, window)),
            foot: version::foot(view),
            head: Page::from([row]),
            body: match on {
                On::One(page) => Body::Page(page(view, own)),
                On::More(body) => body(view, own),
            },
        }
    }
}

/// `at`: the page that they look at.
fn groups(texts: &Texts, at: Window) -> Vec<Group> {
    let entry = |window: &Window| {
        let window = *window;
        let (sign, name, _) = window.listed()?;
        Some(Entry {
            name: name(texts),
            sign,
            is_chosen: window == at,
            open: Do::new(move |(), own: &mut Own| own.open(window)),
        })
    };
    let groups = LIST.iter().map(|(name, pages)| Group {
        name: name(texts),
        pages: pages.iter().filter_map(entry).collect(),
    });
    groups.collect()
}

impl Shown {
    pub fn content(self, view: &View, own: &Own) -> Content {
        Content {
            pages: self.pages(view, own),
            is_from_right: texts(view.shown_in).writing.is_from_right,
        }
    }

    fn pages(self, view: &View, own: &Own) -> Pages {
        let Shown::Window(window) = self else {
            return Pages::Box(menu_box::page(view, own));
        };
        match window.listed() {
            Some(listed) => Pages::Looked(Looked::of(window, listed, view, own)),
            None => Pages::FirstSteps(first_steps::page(view)),
        }
    }

    pub fn needs(self) -> &'static [Need] {
        match self {
            Shown::Box => &[Need::Keyboard],
            Shown::Window(Window::FirstSteps) => &[Need::Permissions],
            Shown::Window(Window::General) => &[Need::Version, Need::Login, Need::Microphones],
            // The version is under the list, whatever they look at.
            Shown::Window(_) => &[Need::Version],
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;

    use super::*;
    use crate::own::Todo;
    use crate::testing::samples::ready;

    fn listed() -> Vec<Window> {
        LIST.iter().flat_map(|(_, pages)| pages.to_vec()).collect()
    }

    fn looked(window: Window, view: &View, own: &Own) -> Looked {
        match Shown::Window(window).pages(view, own) {
            Pages::Looked(looked) => looked,
            _ => panic!("{window:?} is in the list"),
        }
    }

    #[test]
    fn every_page_is_found_by_its_number_and_stands_there_in_the_list() {
        let numbers = listed().into_iter().map(|window| window as usize);
        assert_eq!(numbers.collect::<Vec<_>>(), (0..Window::LISTED).collect::<Vec<_>>());
        assert!(listed().into_iter().all(|window| window.listed().is_some()));
        for window in [Window::FirstSteps, Window::Settings] {
            assert!(window.listed().is_none());
        }
    }

    #[test]
    fn a_click_in_the_list_opens_the_page_and_one_sees_which_it_is() {
        for language in Written::all() {
            let view = View {
                shown_in: Some(language),
                ..ready()
            };
            for window in listed() {
                let mut own = Own {
                    order: Some(1.0),
                    ..Own::default()
                };
                let looked = looked(window, &view, &own);
                let (_, groups) = looked.list;
                let entries = groups.iter().flat_map(|group| &group.pages);
                let chosen: Vec<&Entry> = entries.filter(|entry| entry.is_chosen).collect();
                assert_eq!(chosen.len(), 1);
                assert_eq!(chosen[0].name, looked.title);
                assert_eq!(looked.head.words()[0], looked.title);
                chosen[0].open.run((), &mut own);
                assert!(matches!(own.todo[..], [Todo::Open(opened)] if opened == window));
                assert_eq!(own.order, None, "all of them, and not one from before");
            }
            let looked = looked(Window::Say, &view, &Own::default());
            let names: Vec<&str> = looked.list.1.iter().map(|group| group.name).collect();
            let texts = &language.texts().window;
            assert_eq!(names, [texts.learn, texts.yours, texts.settings]);
        }
    }

    #[test]
    fn two_pages_have_a_field_to_look_for_something_beside_their_title() {
        let (view, mut own) = (ready(), Own::default());
        for window in listed() {
            let head = looked(window, &view, &own).head;
            let has_one = matches!(window, Window::Say | Window::History);
            assert_eq!(head.0[0].controls.len(), usize::from(has_one), "{window:?}");
        }
        let head = looked(Window::Say, &view, &own).head;
        head.write("Search what you can say", "the volume", &mut own);
        assert_eq!((&*own.say, &*own.search), ("the volume", ""));
    }

    #[test]
    fn a_page_that_shows_it_finds_it_out() {
        let pages: Vec<Shown> = listed().into_iter().map(Shown::Window).collect();
        let first_steps = Shown::Window(Window::FirstSteps);
        let who = |need: Need| {
            let all = [Shown::Box, first_steps].into_iter().chain(pages.clone());
            all.filter(move |shown| shown.needs().contains(&need))
                .collect::<Vec<_>>()
        };
        let general = Shown::Window(Window::General);
        assert_eq!(who(Need::Permissions), [first_steps]);
        assert_eq!(who(Need::Keyboard), [Shown::Box]);
        assert_eq!(who(Need::Microphones), [general]);
        assert_eq!(who(Need::Login), [general]);
        assert_eq!(who(Need::Version), pages, "it stands under the list");
    }
}
