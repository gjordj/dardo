//! What has the keys.

use dardo_console::plan::Mapping;
use dardo_console::privacy::{AxNode, ProcessProbe, TargetBinding};

use super::around::{outwards, tell};
use super::roles::{has_state, is_list, state};
use super::{Shown, Source, role_of};

/// The element that has the keys, without what is written in it, and a password
/// as one. `front`: the window that gets them, where the desktop says it. Else
/// its app has to, and nobody knows where on the screen it is. `None`: nobody
/// can say what has them.
pub fn focus(
    src: &mut dyn Source,
    probe: &dyn ProcessProbe,
    front: Option<&Shown>,
    picture: &Mapping,
) -> Option<AxNode> {
    let keys = src.last_focused()?;
    // It can have lost them, and nobody else says that it got them.
    if !has_state(&src.info(&keys).ok()?.states, state::FOCUSED) {
        return None;
    }
    let chain = outwards(src, &keys)?;
    let ((_, info), (window, said)) = (chain.first()?, chain.last()?);
    let pid = src.pid(&window.bus)?;
    let owner = TargetBinding {
        pid,
        start_time: probe.start_time(pid)?,
    };
    let is_in_front = match front {
        Some(front) => front.owner == owner,
        None => has_state(&said.states, state::ACTIVE),
    };
    if !is_in_front {
        return None;
    }
    let area = front.and_then(|front| front.place_of(info));
    let mut node = tell(src, probe, &chain, owner, area, picture)?;
    node.role = match role_of(info) {
        // Somebody writes in it, and it is no field: a text, a box of a page.
        "group" | "image" | "text" | "window" if has_state(&info.states, state::EDITABLE) => "document",
        // It does not say what in it has them.
        "group" if !is_list(info.role) => "pane",
        role => role,
    }
    .into();
    // Else the brain looks after every text whether it has taken that.
    node.takes_text = (node.role == "document").then_some(true);
    Some(node)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atspi::roles::ROLE_PANEL;
    use crate::atspi::testing::{APP, FakeBus, alive, obj};

    const WINDOW: Shown = Shown {
        owner: APP,
        inside: [100, 100, 400, 300],
        whole: [100, 100, 400, 300],
    };

    /// An app where that one got the keys.
    fn on(path: &str) -> FakeBus {
        let mut bus = FakeBus::fixture();
        bus.set(path, state::FOCUSED);
        bus.keys = Some(obj(":1.5", path));
        bus
    }

    fn keys(bus: &mut FakeBus, front: Option<&Shown>) -> Option<AxNode> {
        let picture = Mapping {
            region: [0.0, 0.0, 800.0, 600.0],
            frame: [400, 300],
        };
        let found = focus(bus, &alive(), front, &picture);
        assert!(bus.text_reads.is_empty(), "what is written there is nobody's business");
        found
    }

    fn field(name: &str, rect: [i64; 4]) -> AxNode {
        AxNode {
            role: "field".into(),
            title: Some(name.into()),
            enabled: true,
            owner: Some(APP),
            rect,
            ..AxNode::default()
        }
    }

    #[test]
    fn the_field_that_has_the_keys_is_told_and_a_password_as_one() {
        let name = field("Name", [55, 55, 100, 12]);
        assert_eq!(keys(&mut on("/name"), Some(&WINDOW)), Some(name));
        let password = AxNode {
            secure: true,
            ..field("Password", [55, 70, 100, 12])
        };
        assert_eq!(keys(&mut on("/pw"), Some(&WINDOW)), Some(password));
    }

    #[test]
    fn nobody_can_say_it_once_the_keys_are_elsewhere() {
        assert_eq!(
            keys(&mut FakeBus::fixture(), Some(&WINDOW)),
            None,
            "nothing got them yet"
        );
        let mut lost = FakeBus::fixture();
        lost.keys = Some(obj(":1.5", "/name"));
        assert_eq!(keys(&mut lost, Some(&WINDOW)), None);
        let other = Shown {
            owner: TargetBinding { pid: 20, start_time: 9 },
            ..WINDOW
        };
        assert_eq!(keys(&mut on("/name"), Some(&other)), None, "another app is in front");
    }

    #[test]
    fn on_wayland_the_app_itself_says_that_it_is_in_front() {
        assert_eq!(keys(&mut on("/name"), None), None);
        let mut bus = on("/name");
        bus.set("/w", state::ACTIVE);
        assert_eq!(keys(&mut bus, None), Some(field("Name", [0; 4])), "nobody knows where");
    }

    /// The brain asks what Return and Delete do there by what it is.
    #[test]
    fn what_has_the_keys_and_is_no_control_says_what_it_takes() {
        const LIST: u32 = 31;
        const SECTION: u32 = 85;
        for (role, is_editable, told) in [
            (SECTION, true, "document"),
            (SECTION, false, "pane"),
            (ROLE_PANEL, false, "pane"),
            (LIST, false, "group"),
        ] {
            let mut bus = FakeBus::fixture();
            bus.put("/it", role, "Message", [110, 250, 200, 24], &[]);
            bus.show("/it");
            bus.set("/it", state::FOCUSED);
            if is_editable {
                bus.set("/it", state::EDITABLE);
            }
            bus.keys = Some(obj(":1.5", "/it"));
            let it = keys(&mut bus, Some(&WINDOW)).unwrap();
            let takes_text = is_editable.then_some(true);
            assert_eq!((&*it.role, it.takes_text), (told, takes_text), "{role}");
        }
    }
}
