//! The AT-SPI bus over zbus (Linux only): the registry's applications, the
//! pid behind each connection, who got the keys, and per-object Accessible,
//! Component, Text, Action and EditableText calls. The rules live in `atspi`.
//!
//! Only the end-to-end test runs this, against at-spi2-core and a GTK app.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use futures_util::future::{join, join5};
use serde::Serialize;
use serde::de::DeserializeOwned;
use zbus::blocking::{Connection, MessageIterator};
use zbus::zvariant::{DynamicType, OwnedObjectPath, OwnedValue, Type, Value};
use zbus::{MatchRule, block_on, message};

use crate::atspi::{NodeInfo, ObjRef, Source, press_action_index, text_length};

const REGISTRY: &str = "org.a11y.atspi.Registry";
const ROOT: &str = "/org/a11y/atspi/accessible/root";
const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const COMPONENT: &str = "org.a11y.atspi.Component";
const TEXT: &str = "org.a11y.atspi.Text";
const EDITABLE: &str = "org.a11y.atspi.EditableText";
const ACTION: &str = "org.a11y.atspi.Action";
const APPLICATION: &str = "org.a11y.atspi.Application";
/// What an app answers instead of an element when there is none.
const NOTHING: &str = "/org/a11y/atspi/null";
/// ATSPI_COORD_TYPE_SCREEN and ATSPI_COORD_TYPE_WINDOW.
const COORD_SCREEN: u32 = 0;
const COORD_WINDOW: u32 = 1;

fn e<E: std::fmt::Display>(err: E) -> String {
    format!("at-spi: {err}")
}

fn element((bus, path): (String, OwnedObjectPath)) -> Option<ObjRef> {
    let path = path.as_str();
    (path != NOTHING).then(|| ObjRef { bus, path: path.into() })
}

pub struct DbusSource {
    conn: Connection,
    /// The process behind each name of the bus. No name is given twice.
    pids: HashMap<String, u32>,
    /// The last element that got the keys.
    keys: Arc<Mutex<Option<ObjRef>>>,
    /// Until when somebody waits for an answer.
    end: Option<Instant>,
}

impl DbusSource {
    /// Connect to the accessibility bus (its address comes from the session
    /// bus), turning toolkit accessibility on for apps that wait for it. The
    /// desktop keeps it on afterwards. `patience`: a busy application must not
    /// stall the client for longer.
    pub fn connect(patience: Duration) -> Result<DbusSource, String> {
        let session = Connection::session().map_err(e)?;
        // org.a11y.Status.IsEnabled = true: GTK4 and Qt only expose their
        // trees once an assistive technology is announced. Best effort.
        let _ = session.call_method(
            Some("org.a11y.Bus"),
            "/org/a11y/bus",
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &("org.a11y.Status", "IsEnabled", Value::from(true)),
        );
        let address: String = session
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some("org.a11y.Bus"),
                "GetAddress",
                &(),
            )
            .map_err(e)?
            .body()
            .deserialize()
            .map_err(e)?;
        let conn = zbus::blocking::connection::Builder::address(address.as_str())
            .map_err(e)?
            .method_timeout(patience)
            .build()
            .map_err(e)?;
        Ok(DbusSource {
            conn,
            pids: HashMap::new(),
            keys: Arc::default(),
            end: None,
        })
    }

    /// Hears from now on which element gets the keys.
    pub fn follow_the_keys(&self) -> Result<(), String> {
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .interface("org.a11y.atspi.Event.Object")
            .map_err(e)?
            .member("StateChanged")
            .map_err(e)?
            .arg(0, "focused")
            .map_err(e)?
            .build();
        let told = MessageIterator::for_match_rule(rule, &self.conn, None).map_err(e)?;
        // Qt only tells it when somebody has asked for it. The others always do.
        let asked = &("object:state-changed:focused",);
        let _: Result<(), String> = self.call(REGISTRY, "/org/a11y/atspi/registry", REGISTRY, "RegisterEvent", asked);
        let keys = self.keys.clone();
        let follow = move || {
            for message in told.flatten() {
                // What comes after these two is another thing in each toolkit.
                let said = message.body().deserialize_unchecked::<(String, i32)>();
                let header = message.header();
                if let (Ok((_, 1)), Some(bus), Some(path)) = (said, header.sender(), header.path())
                    && let Ok(mut keys) = keys.lock()
                {
                    *keys = Some(ObjRef {
                        bus: bus.to_string(),
                        path: path.to_string(),
                    });
                }
            }
        };
        let thread = thread::Builder::new().name("dardo-keys".into()).spawn(follow);
        thread.map(|_| ()).map_err(e)
    }

    async fn ask<B, R>(&self, dest: &str, path: &str, iface: &str, method: &str, body: &B) -> Result<R, String>
    where
        B: Serialize + DynamicType,
        R: DeserializeOwned + Type,
    {
        if self.end.is_some_and(|end| Instant::now() >= end) {
            return Err(e("nobody waits for it any more"));
        }
        let bus = self.conn.inner();
        let reply = bus.call_method(Some(dest), path, Some(iface), method, body).await;
        reply.map_err(e)?.body().deserialize::<R>().map_err(e)
    }

    async fn property<T>(&self, dest: &str, path: &str, iface: &str, name: &str) -> Result<T, String>
    where
        T: TryFrom<OwnedValue>,
        T::Error: std::fmt::Display,
    {
        let asked = (iface, name);
        let value: OwnedValue = self
            .ask(dest, path, "org.freedesktop.DBus.Properties", "Get", &asked)
            .await?;
        T::try_from(value).map_err(e)
    }

    /// `[x, y, w, h]`. `None`: it has no place.
    async fn extents(&self, o: &ObjRef, of: u32) -> Option<[i32; 4]> {
        let asked = (of,);
        let place = self
            .ask::<_, (i32, i32, i32, i32)>(&o.bus, &o.path, COMPONENT, "GetExtents", &asked)
            .await;
        place.ok().map(|(x, y, w, h)| [x, y, w, h])
    }

    fn call<B, R>(&self, dest: &str, path: &str, iface: &str, method: &str, body: &B) -> Result<R, String>
    where
        B: Serialize + DynamicType,
        R: DeserializeOwned + Type,
    {
        block_on(self.ask(dest, path, iface, method, body))
    }

    fn prop<T>(&self, dest: &str, path: &str, iface: &str, name: &str) -> Result<T, String>
    where
        T: TryFrom<OwnedValue>,
        T::Error: std::fmt::Display,
    {
        block_on(self.property(dest, path, iface, name))
    }

    fn below(&self, bus: &str, path: &str) -> Result<Vec<ObjRef>, String> {
        let kids: Vec<(String, OwnedObjectPath)> = self.call(bus, path, ACCESSIBLE, "GetChildren", &())?;
        Ok(kids.into_iter().filter_map(element).collect())
    }

    /// Application names for `--private`, with each application's pid.
    pub fn app_names(&mut self) -> Vec<(u32, String)> {
        let mut out = Vec::new();
        for app in self.apps().unwrap_or_default() {
            if let (Some(pid), Some(name)) = (
                self.pid(&app.bus),
                self.prop::<String>(&app.bus, &app.path, ACCESSIBLE, "Name").ok(),
            ) {
                out.push((pid, name));
            }
        }
        out
    }
}

impl Source for DbusSource {
    fn apps(&mut self) -> Result<Vec<ObjRef>, String> {
        self.below(REGISTRY, ROOT)
    }

    fn pid(&mut self, bus: &str) -> Option<u32> {
        if let Some(pid) = self.pids.get(bus) {
            return Some(*pid);
        }
        let pid = self.call(
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "GetConnectionUnixProcessID",
            &(bus,),
        );
        let pid = pid.ok()?;
        self.pids.insert(bus.into(), pid);
        Some(pid)
    }

    /// Everything is asked at once: one by one an app would be asked hundreds
    /// of times for what is around a button.
    fn info(&mut self, o: &ObjRef) -> Result<NodeInfo, String> {
        let (b, p) = (o.bus.as_str(), o.path.as_str());
        let kind = join5(
            self.ask::<_, Vec<String>>(b, p, ACCESSIBLE, "GetInterfaces", &()),
            self.ask::<_, u32>(b, p, ACCESSIBLE, "GetRole", &()),
            self.ask::<_, String>(b, p, ACCESSIBLE, "GetRoleName", &()),
            self.ask::<_, Vec<u32>>(b, p, ACCESSIBLE, "GetState", &()),
            self.extents(o, COORD_SCREEN),
        );
        let names = join(
            self.property::<String>(b, p, ACCESSIBLE, "Name"),
            self.property::<String>(b, p, ACCESSIBLE, "Description"),
        );
        let (kind, (name, description)) = block_on(join(kind, names));
        let (interfaces, role, role_name, states, extents) = kind;
        let is_nowhere = matches!(extents, Some([0, 0, ..]));
        Ok(NodeInfo {
            role: role?,
            role_name: role_name?,
            name: name.unwrap_or_default(),
            description: description.unwrap_or_default(),
            states: states?,
            interfaces: interfaces?,
            extents,
            in_window: is_nowhere.then(|| block_on(self.extents(o, COORD_WINDOW))).flatten(),
        })
    }

    fn children(&mut self, o: &ObjRef) -> Result<Vec<ObjRef>, String> {
        self.below(&o.bus, &o.path)
    }

    fn parent(&mut self, o: &ObjRef) -> Result<Option<ObjRef>, String> {
        self.prop(&o.bus, &o.path, ACCESSIBLE, "Parent").map(element)
    }

    fn at(&mut self, o: &ObjRef, [x, y]: [i32; 2], in_window: bool) -> Option<ObjRef> {
        let of = if in_window { COORD_WINDOW } else { COORD_SCREEN };
        let there = self.call(&o.bus, &o.path, COMPONENT, "GetAccessibleAtPoint", &(x, y, of));
        there.ok().and_then(element)
    }

    fn last_focused(&mut self) -> Option<ObjRef> {
        self.keys.lock().ok()?.clone()
    }

    fn until(&mut self, end: Instant) {
        self.end = Some(end);
    }

    fn text(&mut self, o: &ObjRef, max: i32) -> Option<String> {
        self.call(&o.bus, &o.path, TEXT, "GetText", &(0i32, max)).ok()
    }

    fn do_action(&mut self, o: &ObjRef, preferred: &[&str]) -> Result<(), String> {
        let actions: Vec<(String, String, String)> = self.call(&o.bus, &o.path, ACTION, "GetActions", &())?;
        if actions.is_empty() {
            return Err("not_in_background: the element has no action".into());
        }
        // GetActions lists the names in the desktop's language; GetName(i)
        // is the untranslated one that `preferred` holds.
        let localized: Vec<String> = actions.iter().map(|a| a.0.clone()).collect();
        let untranslated = |i: i32| -> Option<String> { self.call(&o.bus, &o.path, ACTION, "GetName", &(i,)).ok() };
        // Only a known press-like action: the first action of an unknown
        // element could do anything (delete, expand, open a menu).
        let index = press_action_index(actions.len(), &localized, untranslated, preferred)
            .ok_or("not_in_background: the element has no press action")?;
        let ok: bool = self.call(&o.bus, &o.path, ACTION, "DoAction", &(index,))?;
        if ok {
            Ok(())
        } else {
            Err("bad_command: the action was refused".into())
        }
    }

    fn grab_focus(&mut self, o: &ObjRef) -> Result<(), String> {
        let ok: bool = self.call(&o.bus, &o.path, COMPONENT, "GrabFocus", &())?;
        if ok {
            Ok(())
        } else {
            Err("bad_command: focus was refused".into())
        }
    }

    fn insert_text(&mut self, o: &ObjRef, text: &str) -> Result<(), String> {
        let caret: i32 = self.prop(&o.bus, &o.path, TEXT, "CaretOffset").unwrap_or(-1);
        let position = if caret >= 0 {
            caret
        } else {
            self.prop(&o.bus, &o.path, TEXT, "CharacterCount").unwrap_or(0)
        };
        let toolkit: String = self.prop(&o.bus, ROOT, APPLICATION, "ToolkitName").unwrap_or_default();
        let length = text_length(text, &toolkit) as i32;
        let ok: bool = self.call(&o.bus, &o.path, EDITABLE, "InsertText", &(position, text, length))?;
        if ok {
            Ok(())
        } else {
            Err("bad_command: the field refused the text".into())
        }
    }
}
