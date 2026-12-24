//! What the user presses in any app, which keys they can have for it, and how
//! keys look on the keyboard.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use dardo_hands::{Stroke, keys};
use dardo_lines::keys::{Key, combo, is_modifier, key, unside};
use dardo_stage::keys::{Cap, Keys};
use serde::{Deserialize, Serialize};

/// In the order macOS shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modifier {
    Control,
    Option,
    Shift,
    Command,
}

impl Modifier {
    pub const ALL: [Modifier; 4] = [Modifier::Control, Modifier::Option, Modifier::Shift, Modifier::Command];

    /// The key of a line, on the left or on the right, if it is one of them.
    fn of(key: &str) -> Option<Modifier> {
        let key = unside(key);
        Modifier::ALL.into_iter().find(|modifier| modifier.names().0 == key)
    }

    /// Its key in a line of the agent, its symbol and its name.
    fn names(self) -> (&'static str, char, &'static str) {
        match self {
            Modifier::Control => ("control", '⌃', "Control"),
            Modifier::Option => ("option", '⌥', "Option"),
            Modifier::Shift => ("shift", '⇧', "Shift"),
            Modifier::Command => ("cmd", '⌘', "Command"),
        }
    }

    pub fn cap(self) -> Cap {
        let (_, sign, name) = self.names();
        Cap {
            sign: Some(sign),
            name: name.to_lowercase(),
        }
    }
}

/// In the settings it is `control+shift+space`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Shortcut {
    /// The place of the key, as macOS numbers them. `None`: the modifiers alone,
    /// which only the keys to talk can be.
    pub code: Option<u16>,
    pub modifiers: BTreeSet<Modifier>,
}

/// It mutes and unmutes, and held while muted it is there to say one thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TalkKey {
    ControlTwice,
    Keys(Shortcut),
}

/// What macOS and nearly every app do with them.
const TAKEN: [(&str, &str); 37] = [
    ("cmd+space", "Spotlight"),
    ("control+space", "switching the keyboard"),
    ("control+option+space", "switching the keyboard"),
    ("option+cmd+space", "Finder search"),
    ("control+cmd+space", "Emoji & Symbols"),
    ("cmd+tab", "the app switcher"),
    ("shift+cmd+tab", "the app switcher"),
    ("cmd+`", "switching windows"),
    ("cmd+q", "Quit"),
    ("shift+cmd+q", "Log Out"),
    ("control+cmd+q", "Lock Screen"),
    ("cmd+w", "Close Window"),
    ("cmd+h", "Hide"),
    ("option+cmd+h", "Hide Others"),
    ("cmd+m", "Minimize"),
    ("cmd+,", "Settings in every app"),
    ("control+cmd+f", "Full Screen"),
    ("cmd+c", "Copy"),
    ("cmd+v", "Paste"),
    ("cmd+x", "Cut"),
    ("cmd+z", "Undo"),
    ("shift+cmd+z", "Redo"),
    ("cmd+a", "Select All"),
    ("cmd+s", "Save"),
    ("cmd+p", "Print"),
    ("cmd+n", "New"),
    ("cmd+o", "Open"),
    ("cmd+f", "Find"),
    ("cmd+t", "New Tab"),
    ("shift+cmd+3", "Screenshot"),
    ("shift+cmd+4", "Screenshot"),
    ("shift+cmd+5", "Screenshot"),
    ("shift+cmd+/", "Help"),
    ("control+up", "Mission Control"),
    ("control+down", "App Exposé"),
    ("control+left", "switching Spaces"),
    ("control+right", "switching Spaces"),
];

impl Shortcut {
    /// Opens the box of its icon, from any app, and closes it.
    pub fn open() -> Shortcut {
        Shortcut::of("shift+cmd+space")
    }

    fn of(text: &str) -> Shortcut {
        text.parse().expect("a test reads them")
    }

    /// For a screen reader: "Control, Shift and Space".
    pub fn words(&self) -> String {
        let modifiers = self.modifiers.iter().map(|m| m.names().2.to_owned());
        let mut names: Vec<_> = modifiers.chain(self.code.map(shown_key)).collect();
        let last = names.pop().unwrap_or_default();
        match names.is_empty() {
            true => last,
            false => format!("{} and {last}", names.join(", ")),
        }
    }

    /// Its keys as they are on the keyboard.
    pub fn caps(&self) -> Vec<Cap> {
        let modifiers = self.modifiers.iter().map(|modifier| modifier.cap());
        modifiers.chain(self.code.map(|code| cap(&key_at(code)))).collect()
    }

    /// What an event says while the modifiers are down, when they come alone.
    pub fn alone(&self) -> Option<u64> {
        self.code.is_none().then(|| self.flags())
    }

    /// The same when a key comes with them.
    pub fn stroke(&self) -> Option<Stroke> {
        let flags = self.flags();
        self.code.map(|code| Stroke { code, flags })
    }

    fn flags(&self) -> u64 {
        keys::flags_of(self.modifiers.iter().map(|modifier| modifier.names().0))
    }

    /// Why the user cannot have it. `others`: what they already use in
    /// Dardo.
    pub fn refusal(&self, others: &[Shortcut]) -> Option<String> {
        let Some(code) = self.code else {
            // One alone goes down all day long.
            let is_one = self.modifiers.len() < 2;
            return is_one.then(|| "Press another key with them, such as Space or a letter.".into());
        };
        let key = key_at(code);
        if key == "escape" {
            return Some("Esc is kept for stopping: Esc twice always stops everything.".into());
        }
        if others.contains(self) {
            return Some(format!(
                "{self} is already a Dardo shortcut. Each one needs its own keys."
            ));
        }
        let types = self.modifiers.iter().all(|m| *m == Modifier::Shift);
        if types && !is_function_key(&key) {
            return Some("Add ⌃, ⌥ or ⌘ so normal typing never triggers it.".into());
        }
        let text = String::from(self.clone());
        let (_, what) = TAKEN.iter().find(|(taken, _)| *taken == text)?;
        Some(format!("{self} is used by macOS for {what}."))
    }
}

fn key_at(code: u16) -> Cow<'static, str> {
    match keys::name(code) {
        Some(name) => name.into(),
        None => format!("key{code}").into(),
    }
}

fn shown_key(code: u16) -> String {
    shown(&key_at(code))
}

fn shown(key: &str) -> String {
    match key {
        "escape" => "Esc".into(),
        "forwarddelete" => "Fwd Delete".into(),
        "pageup" => "Page Up".into(),
        "pagedown" => "Page Down".into(),
        "capslock" => "Caps Lock".into(),
        "volumeup" => "Volume Up".into(),
        "volumedown" => "Volume Down".into(),
        "brightnessup" => "Brightness Up".into(),
        "brightnessdown" => "Brightness Down".into(),
        "playpause" => "Play/Pause".into(),
        "nexttrack" => "Next Track".into(),
        "previoustrack" => "Previous Track".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "down" => "↓".into(),
        "up" => "↑".into(),
        _ => match key.strip_prefix("key") {
            Some(code) => format!("Key {code}"),
            None => key[..1].to_uppercase() + &key[1..],
        },
    }
}

/// What is printed on a key.
fn cap(key: &str) -> Cap {
    if let Some(modifier) = Modifier::of(key) {
        return modifier.cap();
    }
    let name = shown(key);
    // A letter is a capital there, and a word has none.
    let is_word = name.chars().count() > 1 && !is_function_key(key);
    let name = if is_word { name.to_lowercase() } else { name };
    Cap { sign: None, name }
}

/// Those that a line of the agent names, such as `cmd+shift+t`. `None`: it names
/// none, as where they are hidden.
pub(crate) fn caps(line: &str) -> Option<Vec<Cap>> {
    let mut keys = combo(line, false)?;
    // First those that change what the others do, as macOS shows them.
    keys.sort_by_key(|key: &Key| (!is_modifier(key), Modifier::of(key)));
    Some(keys.into_iter().map(cap).collect())
}

/// The key that stops things, as it is on the keyboard.
pub(crate) fn esc() -> Cap {
    Cap {
        sign: None,
        name: "esc".into(),
    }
}

impl TalkKey {
    /// Without signs, as in [`Shortcut::words`].
    pub fn words(&self) -> String {
        match self {
            TalkKey::ControlTwice => self.to_string(),
            TalkKey::Keys(keys) => keys.words(),
        }
    }

    /// As they are on the keyboard.
    pub fn keys(&self) -> Keys {
        match self {
            TalkKey::ControlTwice => Keys::Twice(Modifier::Control.cap()),
            TalkKey::Keys(keys) => Keys::Together(keys.caps()),
        }
    }
}

impl fmt::Display for TalkKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TalkKey::ControlTwice => f.write_str("Control twice"),
            TalkKey::Keys(keys) => keys.fmt(f),
        }
    }
}

/// As macOS writes it: "⌃⇧Space".
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let modifiers: String = self.modifiers.iter().map(|m| m.names().1).collect();
        write!(f, "{modifiers}{}", self.code.map(shown_key).unwrap_or_default())
    }
}

impl From<Shortcut> for String {
    fn from(shortcut: Shortcut) -> String {
        let modifiers = shortcut.modifiers.iter().map(|m| Cow::from(m.names().0));
        let names: Vec<_> = modifiers.chain(shortcut.code.map(key_at)).collect();
        names.join("+")
    }
}

impl TryFrom<String> for Shortcut {
    type Error = String;

    fn try_from(text: String) -> Result<Shortcut, String> {
        text.parse()
    }
}

impl FromStr for Shortcut {
    type Err = String;

    fn from_str(text: &str) -> Result<Shortcut, String> {
        let unknown = || format!("{text:?} is not a shortcut");
        let mut modifiers = BTreeSet::new();
        let mut codes = vec![];
        for part in text.split('+') {
            let part = part.to_lowercase();
            let name = key(&part, false).unwrap_or(&part);
            match Modifier::ALL.into_iter().find(|m| m.names().0 == name) {
                Some(modifier) => drop(modifiers.insert(modifier)),
                None => codes.push(code(name).ok_or_else(unknown)?),
            }
        }
        let code = match codes[..] {
            [] => None,
            [code] => Some(code),
            _ => return Err(unknown()),
        };
        Ok(Shortcut { code, modifiers })
    }
}

fn is_function_key(key: &str) -> bool {
    key.strip_prefix('f').is_some_and(|n| n.parse::<u8>().is_ok())
}

fn code(key: &str) -> Option<u16> {
    let number = || key.strip_prefix("key")?.parse().ok();
    keys::code(key).or_else(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_written_and_shown() {
        for (text, shown, words) in [
            ("ctrl+space", "⌃Space", "Control and Space"),
            ("cmd+option+k", "⌥⌘K", "Option, Command and K"),
            ("control+option+cmd+.", "⌃⌥⌘.", "Control, Option, Command and ."),
            ("f13", "F13", "F13"),
            ("cmd+left", "⌘←", "Command and ←"),
            ("cmd+key10", "⌘Key 10", "Command and Key 10"),
            ("cmd+option+shift", "⌥⇧⌘", "Option, Shift and Command"),
            ("control+cmd", "⌃⌘", "Control and Command"),
        ] {
            let shortcut = Shortcut::of(text);
            assert_eq!((&*shortcut.to_string(), &*shortcut.words()), (shown, words));
            let json = serde_json::to_string(&shortcut).unwrap();
            assert_eq!(serde_json::from_str::<Shortcut>(&json).unwrap(), shortcut);
        }
        let open = Shortcut {
            code: Some(49),
            modifiers: [Modifier::Command, Modifier::Shift].into(),
        };
        assert_eq!(Shortcut::open(), open);
        assert_eq!(serde_json::to_string(&open).unwrap(), "\"shift+cmd+space\"");
        let keys = TalkKey::Keys(open);
        assert_eq!(
            (&*keys.to_string(), &*keys.words()),
            ("⇧⌘Space", "Shift, Command and Space")
        );
        assert_eq!(TalkKey::ControlTwice.words(), "Control twice");
        for bad in ["a+b", "cmd+a+b", "", "cmd+", "cmd+nothing"] {
            assert!(bad.parse::<Shortcut>().is_err(), "{bad}");
        }
    }

    /// `⇧shift ⌘command T`.
    fn printed(caps: Vec<Cap>) -> String {
        let caps = caps.into_iter();
        let caps = caps.map(|Cap { sign, name }| sign.map_or(name.clone(), |sign| format!("{sign}{name}")));
        caps.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn its_keys_are_named_as_on_the_keyboard() {
        for (text, expected) in [
            ("option+space", "⌥option space"),
            ("cmd+shift+option+ctrl+k", "⌃control ⌥option ⇧shift ⌘command K"),
            ("cmd+.", "⌘command ."),
            ("option+f13", "⌥option F13"),
            ("cmd+left", "⌘command ←"),
            ("cmd+escape", "⌘command esc"),
            ("cmd+shift+option", "⌥option ⇧shift ⌘command"),
        ] {
            assert_eq!(printed(Shortcut::of(text).caps()), expected);
        }
        assert_eq!(TalkKey::ControlTwice.keys(), Keys::Twice(Modifier::Control.cap()));
    }

    #[test]
    fn so_are_those_of_a_line() {
        for (line, expected) in [
            ("cmd+shift+t", Some("⇧shift ⌘command T")),
            ("rightcmd+c", Some("⌘command C")),
            ("shift+fn+f5", Some("fn ⇧shift F5")),
            ("return", Some("return")),
            ("escape", Some("esc")),
            // What one deletes with backwards.
            ("backspace", Some("delete")),
            ("cmd+plus", Some("⌘command +")),
            ("down+down", Some("↓ ↓")),
            ("volumeup", Some("volume up")),
            ("nexttrack", Some("next track")),
            ("(1 letter)", None),
            ("#3", None),
            ("mouse", None),
            ("all", None),
        ] {
            assert_eq!(caps(line).map(printed).as_deref(), expected, "{line}");
        }
    }

    #[test]
    fn what_something_else_needs_is_refused() {
        let why = |text: &str| Shortcut::of(text).refusal(&[Shortcut::open()]).expect(text);
        for (text, what) in TAKEN {
            assert!(why(text).ends_with(&format!("is used by macOS for {what}.")), "{text}");
        }
        assert_eq!(why("cmd+space"), "⌘Space is used by macOS for Spotlight.");
        assert!(why("control+escape").contains("Esc twice"));
        assert!(why("k").contains("normal typing") && why("shift+k").contains("normal typing"));
        assert!(why("shift+cmd+space").contains("already a Dardo shortcut"));
        for fine in ["f13", "option+cmd+k", "control+option+cmd+.", "control+shift+space"] {
            assert_eq!(Shortcut::of(fine).refusal(&[Shortcut::open()]), None);
        }
        assert_eq!(Shortcut::open().refusal(&[]), None);
    }

    #[test]
    fn two_modifiers_are_keys_like_others_and_one_is_not() {
        let k = Stroke {
            code: 40,
            flags: 0x18_0000,
        };
        for (text, alone, stroke) in [
            ("option+shift+cmd", Some(0x1A_0000), None),
            ("control+option", Some(0xC_0000), None),
            ("option+cmd+k", None, Some(k)),
        ] {
            let keys = Shortcut::of(text);
            assert_eq!((keys.alone(), keys.stroke()), (alone, stroke), "{text}");
            assert_eq!(keys.refusal(&[Shortcut::open()]), None, "{text}");
        }
        for one in Modifier::ALL {
            let alone = Shortcut {
                code: None,
                modifiers: [one].into(),
            };
            let why = alone.refusal(&[]).expect("nobody could press it any more");
            assert_eq!(why, "Press another key with them, such as Space or a letter.");
        }
    }
}
