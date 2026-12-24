//! A made-up accessibility bus.

use std::collections::HashMap;
use std::time::Instant;

use dardo_console::privacy::{ProcessProbe, TargetBinding};

use super::roles::{ROLE_PAGE_TAB, ROLE_PASSWORD_TEXT, state};
use super::{NodeInfo, ObjRef, Source};

/// A scripted AT-SPI bus: two applications, one of them the target.
#[derive(Default)]
pub struct FakeBus {
    pub pids: HashMap<String, u32>,
    pub nodes: HashMap<ObjRef, (NodeInfo, Vec<ObjRef>, Option<String>)>,
    /// What an element says it is in, when that one does not tell of it.
    pub parents: HashMap<ObjRef, ObjRef>,
    /// The last one that got the keys.
    pub keys: Option<ObjRef>,
    pub text_reads: Vec<ObjRef>,
    pub info_reads: Vec<ObjRef>,
    pub acted: Vec<(String, ObjRef)>,
}

pub fn obj(bus: &str, path: &str) -> ObjRef {
    ObjRef {
        bus: bus.into(),
        path: path.into(),
    }
}

pub fn showing() -> Vec<u32> {
    vec![
        (1 << state::ENABLED) | (1 << state::SENSITIVE) | (1 << state::SHOWING),
        0,
    ]
}

/// The target of the fixture.
pub const APP: TargetBinding = TargetBinding { pid: 10, start_time: 7 };

/// The processes of the fixture.
pub fn alive() -> Alive {
    Alive(HashMap::from([(10, 7), (20, 9)]))
}

impl FakeBus {
    /// One more element of the target.
    pub fn put(&mut self, path: &str, role: u32, name: &str, place: [i32; 4], inside: &[&str]) {
        let inside = inside.iter().map(|path| obj(":1.5", path)).collect();
        self.add(obj(":1.5", path), "", role, name, place, inside, None);
    }

    /// Puts it into the window of the target, on top of what is there.
    pub fn show(&mut self, path: &str) {
        let inside = &mut self.nodes.get_mut(&obj(":1.5", "/w")).unwrap().1;
        inside.insert(0, obj(":1.5", path));
    }

    pub fn change(&mut self, path: &str, change: impl FnOnce(&mut NodeInfo)) {
        change(&mut self.nodes.get_mut(&obj(":1.5", path)).unwrap().0);
    }

    pub fn set(&mut self, path: &str, state: u32) {
        self.change(path, |info| info.states[0] |= 1 << state);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        o: ObjRef,
        role_name: &str,
        role: u32,
        name: &str,
        ext: [i32; 4],
        kids: Vec<ObjRef>,
        text: Option<&str>,
    ) {
        let mut interfaces = vec![
            "org.a11y.atspi.Accessible".to_string(),
            "org.a11y.atspi.Component".to_string(),
        ];
        if text.is_some() {
            interfaces.push("org.a11y.atspi.Text".into());
            interfaces.push("org.a11y.atspi.EditableText".into());
        }
        let info = NodeInfo {
            role,
            role_name: role_name.into(),
            name: name.into(),
            description: String::new(),
            states: if role_name == "application" {
                vec![0, 0]
            } else {
                showing()
            },
            interfaces,
            extents: Some(ext),
            in_window: None,
        };
        self.nodes.insert(o, (info, kids, text.map(str::to_string)));
    }

    /// Target app `:1.5` (pid 10): window > [Name entry, password, Go button, hidden panel > secret button,
    /// a plug embedded from the other app, a plug on the target's second connection `:1.7`].
    /// Other app `:1.9` (pid 20): one button.
    pub fn fixture() -> FakeBus {
        let mut b = FakeBus::default();
        b.pids.insert(":1.5".into(), 10);
        b.pids.insert(":1.7".into(), 10);
        b.pids.insert(":1.9".into(), 20);
        let root = "/org/a11y/atspi/accessible/root";
        b.add(
            obj(":1.5", root),
            "application",
            75,
            "gtk_fixture",
            [0, 0, 0, 0],
            vec![obj(":1.5", "/w")],
            None,
        );
        b.add(
            obj(":1.5", "/w"),
            "frame",
            23,
            "Dardo Fixture",
            [100, 100, 400, 300],
            vec![
                obj(":1.5", "/name"),
                obj(":1.5", "/pw"),
                obj(":1.5", "/go"),
                obj(":1.5", "/hidden"),
                obj(":1.9", "/b"),
                obj(":1.7", "/plug"),
            ],
            None,
        );
        b.add(
            obj(":1.7", "/plug"),
            "push button",
            43,
            "Plug",
            [110, 210, 80, 30],
            vec![],
            None,
        );
        b.add(
            obj(":1.5", "/name"),
            "text",
            61,
            "Name",
            [110, 110, 200, 24],
            vec![],
            Some("Ada"),
        );
        b.add(
            obj(":1.5", "/pw"),
            "password text",
            ROLE_PASSWORD_TEXT,
            "Password",
            [110, 140, 200, 24],
            vec![obj(":1.5", "/pw/inner")],
            Some("hunter2"),
        );
        b.add(
            obj(":1.5", "/pw/inner"),
            "label",
            29,
            "inner",
            [110, 140, 10, 10],
            vec![],
            None,
        );
        b.add(
            obj(":1.5", "/go"),
            "push button",
            43,
            "Go",
            [110, 170, 80, 30],
            vec![],
            None,
        );
        b.add(
            obj(":1.5", "/hidden"),
            "panel",
            39,
            "Hidden",
            [0, 0, 10, 10],
            vec![obj(":1.5", "/secret")],
            None,
        );
        b.nodes.get_mut(&obj(":1.5", "/hidden")).unwrap().0.states = vec![1 << state::ENABLED, 0];
        b.add(
            obj(":1.5", "/secret"),
            "push button",
            43,
            "Secret",
            [0, 0, 10, 10],
            vec![],
            None,
        );
        b.add(
            obj(":1.9", root),
            "application",
            75,
            "other",
            [0, 0, 0, 0],
            vec![obj(":1.9", "/b")],
            None,
        );
        b.add(
            obj(":1.9", "/b"),
            "push button",
            43,
            "Other app",
            [0, 0, 50, 20],
            vec![],
            None,
        );
        b
    }
}

impl Source for FakeBus {
    fn apps(&mut self) -> Result<Vec<ObjRef>, String> {
        let root = "/org/a11y/atspi/accessible/root";
        let mut apps: Vec<ObjRef> = self
            .pids
            .keys()
            .map(|b| obj(b, root))
            .filter(|o| self.nodes.contains_key(o))
            .collect();
        apps.sort_by(|a, b| a.bus.cmp(&b.bus));
        Ok(apps)
    }
    fn pid(&mut self, bus: &str) -> Option<u32> {
        self.pids.get(bus).copied()
    }
    fn info(&mut self, o: &ObjRef) -> Result<NodeInfo, String> {
        self.info_reads.push(o.clone());
        self.nodes.get(o).map(|n| n.0.clone()).ok_or("gone".into())
    }
    fn children(&mut self, o: &ObjRef) -> Result<Vec<ObjRef>, String> {
        self.nodes.get(o).map(|n| n.1.clone()).ok_or("gone".into())
    }
    fn parent(&mut self, o: &ObjRef) -> Result<Option<ObjRef>, String> {
        let around = self.nodes.iter().find(|(_, node)| node.1.contains(o));
        Ok(self.parents.get(o).or(around.map(|(around, _)| around)).cloned())
    }
    /// As GTK 3 does: the first one that is there, and of a tab its page.
    fn at(&mut self, o: &ObjRef, [x, y]: [i32; 2], in_window: bool) -> Option<ObjRef> {
        let (info, inside, _) = self.nodes.get(o)?;
        let is_there = |child: &&ObjRef| {
            let told = self.nodes.get(*child).map(|(info, ..)| match in_window {
                true => info.in_window,
                false => info.extents,
            });
            let area = told.flatten();
            area.is_some_and(|[left, top, w, h]| (left..left + w).contains(&x) && (top..top + h).contains(&y))
        };
        match info.role {
            ROLE_PAGE_TAB => inside.first().cloned(),
            _ => inside.iter().find(is_there).cloned(),
        }
    }
    fn last_focused(&mut self) -> Option<ObjRef> {
        self.keys.clone()
    }
    fn until(&mut self, _: Instant) {}
    fn text(&mut self, o: &ObjRef, _max: i32) -> Option<String> {
        self.text_reads.push(o.clone());
        self.nodes.get(o).and_then(|n| n.2.clone())
    }
    fn do_action(&mut self, o: &ObjRef, _preferred: &[&str]) -> Result<(), String> {
        self.acted.push(("press".into(), o.clone()));
        Ok(())
    }
    fn grab_focus(&mut self, o: &ObjRef) -> Result<(), String> {
        self.acted.push(("focus".into(), o.clone()));
        Ok(())
    }
    fn insert_text(&mut self, o: &ObjRef, text: &str) -> Result<(), String> {
        self.acted.push((format!("insert {text}"), o.clone()));
        Ok(())
    }
}

pub struct Alive(pub HashMap<u32, u64>);

impl ProcessProbe for Alive {
    fn start_time(&self, pid: u32) -> Option<u64> {
        self.0.get(&pid).copied()
    }
}
