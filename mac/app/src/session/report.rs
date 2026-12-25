//! What the brain should know about the Mac besides the picture.

use std::process;
use std::sync::Arc;

use dardo_eyes::{Scope, bundle_of, focus, typing};
use dardo_protocol::Mode;
use dardo_protocol::brain::{self, AxElement, AxFocus, ClientState};
use dardo_system::{Desk, Process};

/// Its programs tell of every field they have.
const OF_THE_SYSTEM: &str = "com.apple.";

/// What the session knows by itself.
#[derive(Default)]
pub struct Known {
    /// Keys and buttons that are down.
    pub down: Vec<String>,
    /// Why no picture leaves, and since when.
    pub hides: Option<String>,
    pub drive: bool,
    /// What an app asks since the last lines.
    pub asks: Option<String>,
}

/// What gets the keys.
#[derive(Clone)]
pub struct Typing {
    /// The bundle id of its app.
    pub bundle: Option<String>,
    pub focus: AxFocus,
}

impl Typing {
    /// It asks accessibility, which may take a moment.
    pub fn find(desk: &Arc<dyn Desk>, scope: Scope) -> Option<Typing> {
        let us = process::id() as i32;
        let is_ours_in_front = matches!(scope, Scope::Screen { front } if front == Some(us));
        let app = typing(desk, scope).or(is_ours_in_front.then_some(us))?;
        // Its last window has closed, and macOS leaves the app in front.
        let nothing = || (is_ours_in_front && app == us).then(no_window);
        let bundle = bundle_of(&**desk, app);
        let mut focus = focus(&desk.elements(app), bundle.as_deref()).or_else(nothing)?;
        let is_over_another = matches!(scope, Scope::Screen { front: Some(front) } if front != app);
        let is_of_the_system = bundle.as_deref().is_some_and(|id| id.starts_with(OF_THE_SYSTEM));
        // An open menu of the menu bar, such as Sound, keeps every key to
        // itself. And Dardo knows of each field that it has: what is typed
        // anywhere else in it is lost.
        if is_over_another && is_of_the_system || app == us {
            focus.takes_text.get_or_insert(false);
        }
        Some(Typing { bundle, focus })
    }

    /// As one of the elements. Nobody asked where it is.
    pub fn element(self) -> AxElement {
        let AxFocus {
            role,
            title,
            context,
            takes_text,
            hidden,
            ..
        } = self.focus;
        AxElement {
            role,
            title: Some(title).filter(|title| !title.is_empty()),
            dialog: context,
            app: self.bundle,
            takes_text,
            hidden,
            ..AxElement::default()
        }
    }
}

fn no_window() -> AxFocus {
    AxFocus {
        role: "AXApplication".into(),
        title: String::new(),
        context: None,
        takes_text: None,
        after_cmd: None,
        hidden: None,
    }
}

/// Where the agent works.
pub struct Work<'a> {
    pub mode: Mode,
    /// The only app it sees and works in.
    pub only_app: Option<&'a str>,
    /// The process whose windows the pictures show.
    pub shared: Option<Process>,
    /// The app behind the others that the last line went to.
    pub behind: Option<Process>,
}

impl Work<'_> {
    /// Its only app, else the one in front.
    pub fn app(&self, desk: &dyn Desk) -> Option<i32> {
        match self.only_app {
            Some(name) => self
                .shared
                .map(|shared| shared.pid)
                .or(desk.app(name).map(|app| app.pid)),
            None => desk.front().map(|app| app.pid),
        }
    }

    /// Whose keys its lines press. `None`: its app is not there. In Background
    /// they go to the app last worked in, else to whatever has the keys.
    pub fn scope(&self, desk: &dyn Desk) -> Option<Scope> {
        let behind = self.behind.filter(|_| self.mode == Mode::Background);
        match (self.only_app, behind) {
            (Some(_), _) => self.app(desk).map(Scope::App),
            (None, Some(behind)) => Some(Scope::App(behind.pid)),
            (None, None) => {
                let [front, active] = [desk.front(), desk.active()].map(|app| Some(app?.pid));
                Some(match front {
                    // A helper that nobody sees has the keys. The hands take them back before they type.
                    Some(front) if active != Some(front) => Scope::App(front),
                    _ => Scope::Screen { front },
                })
            }
        }
    }

    /// What it may see and click: all that is on the screen, or its only app.
    pub fn sees(&self, desk: &dyn Desk) -> Option<Scope> {
        let app = self.app(desk);
        match self.only_app {
            Some(_) => app.map(Scope::App),
            None => Some(Scope::Screen { front: app }),
        }
    }

    pub fn report(&self, desk: &dyn Desk, typing: Option<Typing>, known: Known) -> ClientState {
        // The name of another app is nothing the brain may know.
        let front = desk
            .front()
            .filter(|front| self.only_app.is_none() || self.app(desk) == Some(front.pid));
        let (bundle, focus) = typing.map(|typing| (typing.bundle, typing.focus)).unzip();
        let pointer = desk.pointer();
        ClientState {
            held: known.down,
            frontmost_app: front.map(|front| front.name),
            frontmost_bundle: bundle.flatten(),
            pointer: brain::Point {
                x: pointer.x.round(),
                y: pointer.y.round(),
            },
            drive_consent: Some(known.drive),
            ax_focus: focus,
            frames_held: known.hides,
            app_asks: known.asks,
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_lines::itself;
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{Attribute, Point, Rect, Unanswered};

    use super::*;

    const EDITOR: i32 = 10;
    const CHAT: i32 = 11;

    fn process(pid: i32) -> Process {
        Process { pid, started: 1 }
    }

    /// The editor is in front of the chat.
    fn desk() -> FakeDesk {
        let desk = FakeDesk::new();
        desk.open_app(CHAT, "Chat", "org.example.chat");
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.point(Point::new(10.4, 20.6));
        desk
    }

    fn anywhere(mode: Mode) -> Work<'static> {
        Work {
            mode,
            only_app: None,
            shared: None,
            behind: None,
        }
    }

    fn front(work: &Work) -> Option<String> {
        work.report(&desk(), None, Known::default()).frontmost_app
    }

    /// The app with the keys, and its field.
    fn typing(desk: FakeDesk, work: &Work) -> Option<(String, String)> {
        let desk: Arc<dyn Desk> = Arc::new(desk);
        let typing = Typing::find(&desk, work.scope(&*desk)?)?;
        Some((typing.bundle?, typing.focus.title))
    }

    /// Each app has its caret in a field of its own.
    fn with_fields(desk: FakeDesk) -> FakeDesk {
        for app in desk.apps() {
            let field = FakeElement::new("AXTextField").titled(&format!("In {}", app.name));
            let root = FakeElement::new("AXApplication").of(app.pid);
            let root = root.with("AXFocusedUIElement", Attribute::Element(field));
            desk.describe(app.pid, root);
        }
        desk
    }

    #[test]
    fn the_brain_knows_what_is_in_front_and_what_is_down() {
        let focus = AxFocus {
            role: "AXTextField".into(),
            title: "Search".into(),
            context: None,
            takes_text: Some(true),
            after_cmd: Some("c_1".into()),
            hidden: None,
        };
        let known = Known {
            down: vec!["shift".into()],
            hides: Some("a password field".into()),
            drive: true,
            asks: Some("Save it?".into()),
        };
        let typing = Typing {
            bundle: Some("org.example.search".into()),
            focus: focus.clone(),
        };
        let report = anywhere(Mode::Drive).report(&desk(), Some(typing), known);
        assert_eq!(report.frontmost_app.as_deref(), Some("Editor"));
        assert_eq!(report.frontmost_bundle.as_deref(), Some("org.example.search"));
        assert_eq!((report.pointer.x, report.pointer.y), (10.0, 21.0));
        assert_eq!((report.held, report.ax_focus), (vec!["shift".to_string()], Some(focus)));
        assert_eq!(report.frames_held.as_deref(), Some("a password field"));
        assert_eq!(report.drive_consent, Some(true));
        assert_eq!(report.app_asks.as_deref(), Some("Save it?"));
    }

    #[test]
    fn with_an_app_to_work_in_no_other_one_is_named() {
        let only = |name, shared| Work {
            only_app: Some(name),
            shared,
            ..anywhere(Mode::Drive)
        };
        assert_eq!(front(&only("Chat", None)), None);
        assert_eq!(front(&only("editor", None)).as_deref(), Some("Editor"));
        // Another program of that name is not the one in the pictures.
        assert_eq!(front(&only("Editor", Some(process(12)))), None);
        assert_eq!(only("Chat", None).app(&desk()), Some(CHAT));
        assert_eq!(only("Chat", Some(process(12))).app(&desk()), Some(12));
        assert_eq!(anywhere(Mode::Drive).app(&desk()), Some(EDITOR));
    }

    #[test]
    fn it_sees_the_whole_screen_or_its_only_app() {
        let sees = |work: Work| work.sees(&desk());
        assert_eq!(sees(anywhere(Mode::Drive)), Some(Scope::Screen { front: Some(EDITOR) }));
        let only = |name| Work {
            only_app: Some(name),
            ..anywhere(Mode::Drive)
        };
        assert_eq!(sees(only("Chat")), Some(Scope::App(CHAT)));
        assert_eq!(sees(only("Nobody")), None, "and not what is there instead");
        let nobody = anywhere(Mode::Drive).sees(&FakeDesk::new());
        assert_eq!(nobody, Some(Scope::Screen { front: None }));
    }

    #[test]
    fn the_keys_are_with_the_app_that_types_and_not_with_the_one_in_front() {
        const SEARCH: i32 = 12;
        let chat = || Some(("org.example.chat".into(), "In Chat".into()));
        let editor = || Some(("org.example.editor".into(), "In Editor".into()));
        let with_search = |typing| {
            let desk = desk();
            desk.open_app(SEARCH, "Search", "org.example.search");
            desk.bring_forward(EDITOR);
            desk.say_who_types(Ok(Some(typing)));
            with_fields(desk)
        };
        let drive = anywhere(Mode::Drive);
        assert_eq!(typing(with_search(EDITOR), &drive), editor());
        let search = Some(("org.example.search".into(), "In Search".into()));
        assert_eq!(typing(with_search(SEARCH), &drive), search, "it opened over the editor");

        let behind = |mode| Work {
            behind: Some(process(CHAT)),
            ..anywhere(mode)
        };
        assert_eq!(typing(with_search(EDITOR), &behind(Mode::Background)), chat());
        assert_eq!(typing(with_search(EDITOR), &behind(Mode::Drive)), editor());
        let only = |name| Work {
            only_app: Some(name),
            ..anywhere(Mode::Drive)
        };
        assert_eq!(typing(with_search(SEARCH), &only("Chat")), chat());
        assert_eq!(typing(with_search(SEARCH), &only("Nobody")), None);
    }

    #[test]
    fn a_helper_that_nobody_sees_has_no_field_of_theirs() {
        const HELPER: i32 = 12;
        let desk = desk();
        desk.open_window(1, EDITOR, Rect::new(0.0, 0.0, 500.0, 500.0));
        desk.open_app(HELPER, "Mouse", "org.example.mouse");
        desk.leave_the_dock(HELPER);
        desk.say_who_types(Ok(Some(HELPER)));
        let drive = anywhere(Mode::Drive);
        let report = drive.report(&desk, None, Known::default());
        assert_eq!(report.frontmost_app.as_deref(), Some("Editor"));
        assert_eq!(drive.sees(&desk), Some(Scope::Screen { front: Some(EDITOR) }));
        let editor = ("org.example.editor".into(), "In Editor".into());
        assert_eq!(typing(with_fields(desk), &drive), Some(editor));
    }

    /// They beep, and the message stays unwritten.
    #[test]
    fn a_menu_of_the_menu_bar_keeps_the_keys_to_itself() {
        const OVER: i32 = 12;
        let takes_text = |bundle: &str, role: &str, front: i32| {
            let desk = desk();
            desk.open_app(OVER, "Over", bundle);
            desk.bring_forward(front);
            desk.say_who_types(Ok(Some(OVER)));
            let root = FakeElement::new("AXApplication").of(OVER);
            let focused = Attribute::Element(FakeElement::new(role));
            desk.describe(OVER, root.with("AXFocusedUIElement", focused));
            let desk: Arc<dyn Desk> = Arc::new(desk);
            let scope = anywhere(Mode::Drive).scope(&*desk).unwrap();
            Typing::find(&desk, scope).unwrap().focus.takes_text
        };
        assert_eq!(takes_text("com.apple.controlcenter", "AXWindow", EDITOR), Some(false));
        assert_eq!(takes_text("com.apple.Spotlight", "AXTextField", EDITOR), Some(true));
        // Another app may not say that it has a field.
        assert_eq!(takes_text("org.example.launcher", "AXWindow", EDITOR), None);
        assert_eq!(takes_text("com.apple.finder", "AXOutline", OVER), None);
    }

    /// A message for the terminal under the settings was typed into them, and
    /// lost.
    #[test]
    fn in_a_window_of_dardo_a_text_goes_into_a_field_or_nowhere() {
        const OTHER: i32 = 12;
        let us = process::id() as i32;
        let takes_text = |typing, focused: Option<&str>| {
            let desk = desk();
            desk.open_app(OTHER, "Launcher", "org.example.launcher");
            desk.open_app(us, "Dardo", "org.example.dardo");
            desk.say_who_types(typing);
            let mut root = FakeElement::new("AXApplication").of(us);
            if let Some(role) = focused {
                root = root.with("AXFocusedUIElement", Attribute::Element(FakeElement::new(role)));
            }
            desk.describe(us, root);
            let search = Attribute::Element(FakeElement::new("AXTextField"));
            let other = FakeElement::new("AXApplication").of(OTHER);
            desk.describe(OTHER, other.with("AXFocusedUIElement", search));
            let desk: Arc<dyn Desk> = Arc::new(desk);
            let scope = anywhere(Mode::Drive).scope(&*desk).unwrap();
            Typing::find(&desk, scope).map(|typing| typing.focus.takes_text)
        };
        let ours = Ok(Some(us));
        assert_eq!(takes_text(ours, Some("AXTextField")), Some(Some(true)));
        assert_eq!(takes_text(ours, Some("AXWindow")), Some(Some(false)));
        assert_eq!(takes_text(ours, None), Some(Some(false)), "its last window has closed");
        let nobody = Err(Unanswered::NoReply);
        assert_eq!(takes_text(nobody, None), Some(Some(false)), "and the Mac does not say");
        assert_eq!(
            takes_text(Ok(Some(OTHER)), None),
            Some(Some(true)),
            "it opened over ours"
        );
    }

    /// The brain knows it by this name, and the user is asked before it changes
    /// something there.
    #[test]
    fn what_has_the_keys_in_dardo_is_said_to_be_of_it() {
        let us = process::id() as i32;
        let desk = desk();
        desk.open_app(us, "Dardo", "org.example.dardo");
        let switch = Attribute::Element(FakeElement::new("AXCheckBox"));
        let root = FakeElement::new("AXApplication").of(us);
        desk.describe(us, root.with("AXFocusedUIElement", switch));
        let (bundle, _) = typing(desk, &anywhere(Mode::Drive)).unwrap();
        assert_eq!(bundle, itself::BUNDLE);
    }

    #[test]
    fn nobody_is_told_of_a_field_that_may_not_have_the_keys() {
        let work = anywhere(Mode::Drive);
        let area = Rect::new(0.0, 0.0, 100.0, 100.0);
        let desk = || with_fields(desk());
        let shown = desk();
        shown.open_window(1, EDITOR, area);
        assert!(
            typing(shown, &work).is_some(),
            "the system does not say, but nothing is over it"
        );
        let covered = desk();
        covered.open_window(1, EDITOR, area);
        covered.float_window(2, CHAT, area);
        assert_eq!(typing(covered, &work), None);
    }

    #[test]
    fn what_has_the_keys_is_an_element_of_its_app() {
        let typing = |title: &str| Typing {
            bundle: Some("com.apple.Notes".into()),
            focus: AxFocus {
                role: "AXTextArea".into(),
                title: title.into(),
                context: Some("New note".into()),
                takes_text: Some(true),
                after_cmd: None,
                hidden: None,
            },
        };
        let field = typing("Note").element();
        assert_eq!((&*field.role, field.title.as_deref()), ("AXTextArea", Some("Note")));
        assert_eq!(field.dialog.as_deref(), Some("New note"));
        assert_eq!(field.app.as_deref(), Some("com.apple.Notes"));
        assert_eq!(field.takes_text, Some(true));
        assert_eq!(typing("").element().title, None);
    }
}
