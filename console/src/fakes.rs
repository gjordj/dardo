//! A screen, an app and hands that are none: one picture, a tree of elements
//! and a list of what would have been posted. They run on any system and
//! touch nothing, for `--fake` and for tests.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use dardo_picture::Picture;
use dardo_protocol::Mode;
use dardo_protocol::brain::AxElement;

use crate::backend::{Accessibility, Backends, Capture, Deed, Desk, Frame, Input, Window, Windows};
use crate::places::{App, Place, Places};
use crate::plan::{Held, Mapping, PlannedEvent};
use crate::privacy::{AxNode, CapturePlan, ProcessProbe, TargetBinding, WindowInfo};

pub const FAKE_SIZE: [u32; 2] = [1280, 800];

/// White, with something blue in the middle that could be a button.
fn screen() -> Picture {
    let of = |width: usize, height: usize, color: [u8; 3]| Picture {
        width,
        height,
        rgb: color.repeat(width * height),
    };
    let [width, height] = FAKE_SIZE.map(|side| side as usize);
    let mut screen = of(width, height, [255; 3]);
    screen.paste(
        &of(160, 40, [32, 80, 192]),
        [560, 380],
        [0, 0, width as i64, height as i64],
    );
    screen
}

pub struct FakeCapture {
    pub screen: Rc<RefCell<Picture>>,
    pub display: [f64; 4],
    pub windows: Vec<WindowInfo>,
    /// The owner the next frames report (Private mode). None = full screen.
    pub owner: Option<TargetBinding>,
    pub grabs: Rc<RefCell<u32>>,
}

impl FakeCapture {
    pub fn new() -> Self {
        FakeCapture {
            screen: Rc::new(RefCell::new(screen())),
            display: [0.0, 0.0, FAKE_SIZE[0].into(), FAKE_SIZE[1].into()],
            windows: Vec::new(),
            owner: None,
            grabs: Rc::new(RefCell::new(0)),
        }
    }
}

impl Default for FakeCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl Capture for FakeCapture {
    fn displays(&self) -> Vec<[f64; 4]> {
        vec![self.display]
    }
    fn windows(&self) -> Vec<WindowInfo> {
        self.windows.clone()
    }
    fn grab(&mut self, _display: u32, plan: &CapturePlan) -> Result<Option<Frame>, String> {
        *self.grabs.borrow_mut() += 1;
        // It stands in for whatever the plan allows; Private-mode frames
        // report the owner the test set.
        let owner = if plan.keep.is_some() { self.owner } else { None };
        Ok(Some(Frame {
            picture: self.screen.borrow().clone(),
            owner,
        }))
    }
}

#[derive(Default)]
pub struct FakeAccessibility {
    pub tree: Rc<RefCell<Vec<AxNode>>>,
    /// What has the keys.
    pub focus: Rc<RefCell<Option<AxNode>>>,
    pub acted: Rc<RefCell<Vec<(String, Deed)>>>,
    pub reads: Rc<RefCell<Vec<TargetBinding>>>,
}

impl Accessibility for FakeAccessibility {
    fn tree(&mut self, target: TargetBinding, _picture: &Mapping) -> Result<Vec<AxNode>, String> {
        self.reads.borrow_mut().push(target);
        Ok(self.tree.borrow().clone())
    }
    fn act(&mut self, _target: TargetBinding, element: &AxElement, deed: &Deed) -> Result<(), String> {
        let name = element.title.clone().or(element.label.clone()).unwrap_or_default();
        self.acted.borrow_mut().push((name, deed.clone()));
        Ok(())
    }
    fn at(&mut self, [x, y]: [f64; 2], _picture: &Mapping) -> Result<Option<AxNode>, String> {
        let is_in = |start: i64, length: i64, place: f64| (start as f64..(start + length) as f64).contains(&place);
        let is_there = |node: &&AxNode| {
            let [left, top, w, h] = node.rect;
            is_in(left, w, x) && is_in(top, h, y)
        };
        Ok(self.tree.borrow().iter().find(is_there).cloned())
    }
    fn focus(&mut self, _picture: &Mapping) -> Result<Option<AxNode>, String> {
        Ok(self.focus.borrow().clone())
    }
}

/// Records what would be posted and what the agent would hold. `fail_after`
/// makes the next post stop after that many events, like a SendInput call
/// that Windows cuts short; the fake then releases, as a real backend must.
#[derive(Default)]
pub struct FakeInput {
    pub posted: Rc<RefCell<Vec<(Mode, PlannedEvent)>>>,
    pub held: Rc<RefCell<Held>>,
    /// Every release, with what it let go of.
    pub released: Rc<RefCell<Vec<Vec<String>>>>,
    pub fail_after: Rc<RefCell<Option<usize>>>,
}

impl Input for FakeInput {
    fn post(&mut self, events: &[PlannedEvent], mode: Mode, _target: Option<TargetBinding>) -> Result<(), String> {
        assert!(
            !mode.posts_nothing(),
            "dry-run and guide must never reach an input backend"
        );
        let cut = self.fail_after.borrow_mut().take();
        for e in events.iter().take(cut.unwrap_or(usize::MAX)) {
            self.posted.borrow_mut().push((mode, e.clone()));
            self.held.borrow_mut().apply(e);
        }
        if cut.is_some_and(|n| n < events.len()) {
            self.release_all()?;
            return Err("input: blocked part way (fake)".into());
        }
        Ok(())
    }
    fn held(&self) -> Vec<String> {
        self.held.borrow().names()
    }
    fn release_all(&mut self) -> Result<Vec<String>, String> {
        let ups = self.held.borrow().release_events();
        self.release_with(ups)
    }
    fn let_go(&mut self) -> Result<Vec<String>, String> {
        let ups = self.held.borrow().let_go_events();
        self.release_with(ups)
    }
}

impl FakeInput {
    fn release_with(&mut self, ups: Vec<PlannedEvent>) -> Result<Vec<String>, String> {
        let names = self.held.borrow().names();
        let mode = self.posted.borrow().last().map(|(m, _)| *m).unwrap_or(Mode::Drive);
        self.posted.borrow_mut().extend(ups.into_iter().map(|e| (mode, e)));
        self.held.borrow_mut().clear();
        self.released.borrow_mut().push(names.clone());
        Ok(names)
    }
}

#[derive(Default, Clone)]
pub struct FakeProbe {
    pub alive: Rc<RefCell<HashMap<u32, u64>>>,
    /// Which program each of them runs, for those of whom it is known.
    pub programs: Rc<RefCell<HashMap<u32, String>>>,
}

impl ProcessProbe for FakeProbe {
    fn start_time(&self, pid: u32) -> Option<u64> {
        self.alive.borrow().get(&pid).copied()
    }
    fn program(&self, pid: u32) -> Option<String> {
        self.programs.borrow().get(&pid).cloned()
    }
}

/// A desktop with one window, of a program that is not in its list of apps.
pub struct FakeDesk {
    pub places: Places,
    /// `None` for a system that tells nobody.
    pub windows: Option<Windows>,
    /// What the system says of the terminal, if it can tell.
    pub terminal: Option<u64>,
    /// What the system says when something is to start.
    pub refuses: Option<String>,
    pub trouble: Option<String>,
    /// What starts is in front at once.
    pub comes_up: bool,
    pub started: Vec<Place>,
    pub brought: Vec<u64>,
    /// Those that never come to the front when they are asked to.
    pub stuck: Vec<u64>,
}

/// Its window.
pub const FAKE_TERMINAL: u64 = 1;

impl FakeDesk {
    pub fn new() -> FakeDesk {
        let app = |name: &str| App {
            names: vec![name.into()],
            also: vec![],
            start: name.to_lowercase(),
        };
        let terminal = Window {
            id: FAKE_TERMINAL,
            program: vec!["terminal".into()],
            title: "Dardo".into(),
        };
        FakeDesk {
            places: Places {
                folders: vec![],
                apps: ["Notes", "Mail", "Google Chrome"].map(app).into(),
                pages: vec![app("Sound")],
            },
            windows: Some(Windows {
                front: Some(FAKE_TERMINAL),
                all: vec![terminal],
            }),
            terminal: None,
            refuses: None,
            trouble: None,
            comes_up: true,
            started: vec![],
            brought: vec![],
            stuck: vec![],
        }
    }

    /// A window comes up on top of the others.
    pub fn shows(&mut self, id: u64, program: &str, title: &str) {
        let windows = self.windows.get_or_insert_default();
        let window = Window {
            id,
            program: vec![program.into()],
            title: title.into(),
        };
        windows.all.retain(|other| other.id != id);
        windows.all.insert(0, window);
    }
}

impl Default for FakeDesk {
    fn default() -> Self {
        Self::new()
    }
}

impl Desk for Rc<RefCell<FakeDesk>> {
    fn places(&mut self) -> Places {
        self.borrow().places.clone()
    }
    fn start(&mut self, place: &Place) -> Result<(), String> {
        let mut desk = self.borrow_mut();
        desk.started.push(place.clone());
        if let Some(why) = &desk.refuses {
            return Err(why.clone());
        }
        if let Place::App(app) | Place::Page(app) = place
            && desk.comes_up
        {
            let id = FAKE_TERMINAL + desk.started.len() as u64;
            desk.shows(id, &app.start, app.name());
            desk.windows.get_or_insert_default().front = Some(id);
        }
        Ok(())
    }
    fn trouble(&mut self) -> Option<String> {
        self.borrow().trouble.clone()
    }
    fn windows(&mut self) -> Option<Windows> {
        self.borrow().windows.clone()
    }
    fn terminal(&mut self) -> Option<u64> {
        self.borrow().terminal
    }
    fn bring(&mut self, window: u64) {
        let mut desk = self.borrow_mut();
        desk.brought.push(window);
        let comes = !desk.stuck.contains(&window);
        if let Some(windows) = desk.windows.as_mut().filter(|_| comes) {
            windows.front = Some(window);
            windows.all.sort_by_key(|other| other.id != window);
        }
    }
}

/// Handles to inspect the fakes after they are boxed into `Backends`.
pub struct FakeHandles {
    pub screen: Rc<RefCell<Picture>>,
    pub grabs: Rc<RefCell<u32>>,
    pub tree: Rc<RefCell<Vec<AxNode>>>,
    pub focus: Rc<RefCell<Option<AxNode>>>,
    pub acted: Rc<RefCell<Vec<(String, Deed)>>>,
    pub ax_reads: Rc<RefCell<Vec<TargetBinding>>>,
    pub posted: Rc<RefCell<Vec<(Mode, PlannedEvent)>>>,
    pub held: Rc<RefCell<Held>>,
    pub released: Rc<RefCell<Vec<Vec<String>>>>,
    pub fail_after: Rc<RefCell<Option<usize>>>,
    pub alive: Rc<RefCell<HashMap<u32, u64>>>,
    pub programs: Rc<RefCell<HashMap<u32, String>>>,
    pub desk: Rc<RefCell<FakeDesk>>,
}

/// Fake backends. `target` makes the fake capture report frames from that
/// app instance and lists one window for it; it is also alive in the probe.
pub fn backends(target: Option<TargetBinding>) -> (Backends, FakeHandles) {
    let mut capture = FakeCapture::new();
    let probe = FakeProbe::default();
    if let Some(t) = target {
        capture.owner = Some(t);
        capture.windows.push(WindowInfo {
            owner: t,
            rect: [100.0, 100.0, 800.0, 500.0],
            on_screen: true,
        });
        probe.alive.borrow_mut().insert(t.pid, t.start_time);
    }
    let ax = FakeAccessibility::default();
    let input = FakeInput::default();
    let desk = Rc::new(RefCell::new(FakeDesk::new()));
    let handles = FakeHandles {
        screen: capture.screen.clone(),
        grabs: capture.grabs.clone(),
        tree: ax.tree.clone(),
        focus: ax.focus.clone(),
        acted: ax.acted.clone(),
        ax_reads: ax.reads.clone(),
        posted: input.posted.clone(),
        held: input.held.clone(),
        released: input.released.clone(),
        fail_after: input.fail_after.clone(),
        alive: probe.alive.clone(),
        programs: probe.programs.clone(),
        desk: desk.clone(),
    };
    (
        Backends {
            capture: Box::new(capture),
            ax: Box::new(ax),
            input: Box::new(input),
            probe: Box::new(probe),
            desk: Box::new(desk),
        },
        handles,
    )
}
