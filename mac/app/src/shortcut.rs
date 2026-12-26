//! What the user presses in any app, which keys they can have for it, and how
//! keys look on the keyboard.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::str::FromStr;

use dardo_hands::{Stroke, keys};
use dardo_language::Texts as All;
use dardo_language::keys::{Does, Names, Texts};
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
        Modifier::ALL.into_iter().find(|modifier| modifier.key() == key)
    }

    /// In a line of the agent.
    fn key(self) -> &'static str {
        match self {
            Modifier::Control => "control",
            Modifier::Option => "option",
            Modifier::Shift => "shift",
            Modifier::Command => "cmd",
        }
    }

    fn sign(self) -> char {
        match self {
            Modifier::Control => '⌃',
            Modifier::Option => '⌥',
            Modifier::Shift => '⇧',
            Modifier::Command => '⌘',
        }
    }

    fn cap(self, all: &All) -> Cap {
        Cap {
            sign: Some(self.sign()),
            name: all.writing.small(&called(self.key(), &all.keys.names)),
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

/// Why they cannot have some keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// One alone goes down all day long.
    OneAlone,
    /// It is the one that stops everything.
    Esc,
    /// It opens something of Dardo already.
    IsOurs(Shortcut),
    /// They would press it while they write.
    WouldType,
    IsOfMacos(Shortcut, Does),
}

/// What macOS and nearly every app do with them.
const TAKEN: [(&str, Does); 37] = [
    ("cmd+space", Does::Spotlight),
    ("control+space", Does::SwitchesTheKeyboard),
    ("control+option+space", Does::SwitchesTheKeyboard),
    ("option+cmd+space", Does::SearchesInFinder),
    ("control+cmd+space", Does::Emoji),
    ("cmd+tab", Does::SwitchesTheApp),
    ("shift+cmd+tab", Does::SwitchesTheApp),
    ("cmd+`", Does::SwitchesTheWindow),
    ("cmd+q", Does::Quits),
    ("shift+cmd+q", Does::LogsOut),
    ("control+cmd+q", Does::LocksTheScreen),
    ("cmd+w", Does::ClosesTheWindow),
    ("cmd+h", Does::Hides),
    ("option+cmd+h", Does::HidesTheOthers),
    ("cmd+m", Does::Minimizes),
    ("cmd+,", Does::OpensTheSettings),
    ("control+cmd+f", Does::FillsTheScreen),
    ("cmd+c", Does::Copies),
    ("cmd+v", Does::Pastes),
    ("cmd+x", Does::Cuts),
    ("cmd+z", Does::Undoes),
    ("shift+cmd+z", Does::Redoes),
    ("cmd+a", Does::SelectsAll),
    ("cmd+s", Does::Saves),
    ("cmd+p", Does::Prints),
    ("cmd+n", Does::MakesANewOne),
    ("cmd+o", Does::Opens),
    ("cmd+f", Does::Finds),
    ("cmd+t", Does::OpensATab),
    ("shift+cmd+3", Does::TakesAScreenshot),
    ("shift+cmd+4", Does::TakesAScreenshot),
    ("shift+cmd+5", Does::TakesAScreenshot),
    ("shift+cmd+/", Does::Helps),
    ("control+up", Does::MissionControl),
    ("control+down", Does::AppExpose),
    ("control+left", Does::SwitchesTheSpace),
    ("control+right", Does::SwitchesTheSpace),
];

impl Shortcut {
    /// Opens the box of its icon, from any app, and closes it.
    pub fn open() -> Shortcut {
        Shortcut::of("shift+cmd+space")
    }

    fn of(text: &str) -> Shortcut {
        text.parse().expect("a test reads them")
    }

    /// As macOS writes it: "⌃⇧Space".
    pub fn shown(&self, names: &Names) -> String {
        let modifiers: String = self.modifiers.iter().map(|modifier| modifier.sign()).collect();
        let key = self.code.map(|code| called(&key_at(code), names));
        modifiers + &key.unwrap_or_default()
    }

    /// For a screen reader: "Control, Shift and Space".
    pub fn words(&self, all: &All) -> String {
        let modifiers = self.modifiers.iter().map(|modifier| Cow::from(modifier.key()));
        let keys = modifiers.chain(self.code.map(key_at));
        let names: Vec<String> = keys.map(|key| called(&key, &all.keys.names)).collect();
        all.writing.and(&names)
    }

    /// Its keys as they are on the keyboard.
    pub fn caps(&self, all: &All) -> Vec<Cap> {
        let modifiers = self.modifiers.iter().map(|modifier| modifier.cap(all));
        modifiers.chain(self.code.map(|code| cap(&key_at(code), all))).collect()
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
        keys::flags_of(self.modifiers.iter().map(|modifier| modifier.key()))
    }

    /// Why the user cannot have it. `others`: what they already use in
    /// Dardo.
    pub fn refusal(&self, others: &[Shortcut]) -> Option<Refusal> {
        let Some(code) = self.code else {
            return (self.modifiers.len() < 2).then_some(Refusal::OneAlone);
        };
        let key = key_at(code);
        if key == "escape" {
            return Some(Refusal::Esc);
        }
        if others.contains(self) {
            return Some(Refusal::IsOurs(self.clone()));
        }
        let types = self.modifiers.iter().all(|m| *m == Modifier::Shift);
        if types && !is_function_key(&key) {
            return Some(Refusal::WouldType);
        }
        let text = String::from(self.clone());
        let (_, does) = TAKEN.iter().find(|(taken, _)| *taken == text)?;
        Some(Refusal::IsOfMacos(self.clone(), *does))
    }
}

impl Refusal {
    pub fn words(&self, texts: &Texts) -> String {
        match self {
            Refusal::OneAlone => texts.one_alone.into(),
            Refusal::Esc => texts.stops.into(),
            Refusal::IsOurs(keys) => texts.are_ours(&keys.shown(&texts.names)),
            Refusal::WouldType => texts.would_type.into(),
            Refusal::IsOfMacos(keys, does) => texts.are_of_macos(texts.used_for.what(*does), &keys.shown(&texts.names)),
        }
    }
}

fn key_at(code: u16) -> Cow<'static, str> {
    match keys::name(code) {
        Some(name) => name.into(),
        None => format!("key{code}").into(),
    }
}

/// Its name, or the letter or the sign that it has.
fn called(key: &str, names: &Names) -> String {
    let name = match key {
        "control" => names.control,
        "option" => names.option,
        "shift" => names.shift,
        "cmd" => names.command,
        "space" => names.space,
        "return" => names.returns,
        "tab" => names.tab,
        "escape" => names.esc,
        "delete" => names.delete,
        "forwarddelete" => names.forward_delete,
        "home" => names.home,
        "end" => names.end,
        "pageup" => names.page_up,
        "pagedown" => names.page_down,
        "capslock" => names.caps_lock,
        "help" => names.help,
        "mute" => names.mute,
        "volumeup" => names.volume_up,
        "volumedown" => names.volume_down,
        "brightnessup" => names.brightness_up,
        "brightnessdown" => names.brightness_down,
        "playpause" => names.play,
        "nexttrack" => names.next_track,
        "previoustrack" => names.previous_track,
        "left" => "←",
        "right" => "→",
        "down" => "↓",
        "up" => "↑",
        _ => {
            return match key.strip_prefix("key") {
                Some(number) => names.numbered(number),
                None => key[..1].to_uppercase() + &key[1..],
            };
        }
    };
    name.into()
}

/// What is printed on a key.
fn cap(key: &str, all: &All) -> Cap {
    if let Some(modifier) = Modifier::of(key) {
        return modifier.cap(all);
    }
    let name = called(key, &all.keys.names);
    // A letter is a capital there, and a word has none.
    let is_word = name.chars().count() > 1 && !is_function_key(key);
    let name = if is_word { all.writing.small(&name) } else { name };
    Cap { sign: None, name }
}

/// Those that a line of the agent names, such as `cmd+shift+t`. `None`: it names
/// none, as where they are hidden.
pub(crate) fn caps(line: &str, all: &All) -> Option<Vec<Cap>> {
    let mut keys = combo(line, false)?;
    // First those that change what the others do, as macOS shows them.
    keys.sort_by_key(|key: &Key| (!is_modifier(key), Modifier::of(key)));
    Some(keys.into_iter().map(|key| cap(key, all)).collect())
}

/// The key that stops things, as it is on every keyboard of a Mac.
pub(crate) fn esc() -> Cap {
    Cap {
        sign: None,
        name: "esc".into(),
    }
}

impl TalkKey {
    /// macOS tells no window of these, so only the guard hears them.
    pub fn need_the_guard(&self) -> bool {
        match self {
            TalkKey::ControlTwice => true,
            TalkKey::Keys(keys) => keys.alone().is_some(),
        }
    }

    /// In a sentence.
    pub fn shown(&self, texts: &Texts) -> String {
        match self {
            TalkKey::ControlTwice => texts.control_twice.into(),
            TalkKey::Keys(keys) => keys.shown(&texts.names),
        }
    }

    /// Without signs, as in [`Shortcut::words`].
    pub fn words(&self, all: &All) -> String {
        match self {
            TalkKey::ControlTwice => all.keys.control_twice.into(),
            TalkKey::Keys(keys) => keys.words(all),
        }
    }

    /// As they are on the keyboard.
    pub fn keys(&self, all: &All) -> Keys {
        match self {
            TalkKey::ControlTwice => Keys::Twice(Modifier::Control.cap(all)),
            TalkKey::Keys(keys) => Keys::Together(keys.caps(all)),
        }
    }
}

impl From<Shortcut> for String {
    fn from(shortcut: Shortcut) -> String {
        let modifiers = shortcut.modifiers.iter().map(|m| Cow::from(m.key()));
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
            match Modifier::ALL.into_iter().find(|m| m.key() == name) {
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
    use dardo_language::{ENGLISH, Written};

    use super::*;

    fn english() -> &'static Texts {
        &ENGLISH.keys
    }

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
            let told = (shortcut.shown(&english().names), shortcut.words(ENGLISH));
            assert_eq!(told, (shown.to_owned(), words.to_owned()));
            let json = serde_json::to_string(&shortcut).unwrap();
            assert_eq!(serde_json::from_str::<Shortcut>(&json).unwrap(), shortcut);
        }
        let open = Shortcut {
            code: Some(49),
            modifiers: [Modifier::Command, Modifier::Shift].into(),
        };
        assert_eq!(Shortcut::open(), open);
        assert_eq!(serde_json::to_string(&open).unwrap(), "\"shift+cmd+space\"");
        for bad in ["a+b", "cmd+a+b", "", "cmd+", "cmd+nothing"] {
            assert!(bad.parse::<Shortcut>().is_err(), "{bad}");
        }
    }

    /// The signs are the same everywhere, and the names are not.
    #[test]
    fn they_are_called_as_their_keyboard_calls_them() {
        let keys = TalkKey::Keys(Shortcut::open());
        for (language, shown, words, printed_on_them, twice) in [
            (
                "en",
                "⇧⌘Space",
                "Shift, Command and Space",
                "⇧shift ⌘command space",
                "Control twice",
            ),
            (
                "es",
                "⇧⌘Espacio",
                "Mayúsculas, Comando y Espacio",
                "⇧mayúsculas ⌘comando espacio",
                "Control dos veces",
            ),
        ] {
            let all = Written::of(language).unwrap().texts();
            let texts = &all.keys;
            assert_eq!((&*keys.shown(texts), &*keys.words(all)), (shown, words));
            assert_eq!(printed(Shortcut::open().caps(all)), printed_on_them);
            let control = TalkKey::ControlTwice;
            assert_eq!((&*control.shown(texts), &*control.words(all)), (twice, twice));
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
            assert_eq!(printed(Shortcut::of(text).caps(ENGLISH)), expected);
        }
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
            let caps = caps(line, ENGLISH);
            assert_eq!(caps.map(printed).as_deref(), expected, "{line}");
        }
    }

    #[test]
    fn what_something_else_needs_is_refused() {
        let why = |text: &str| {
            let refusal = Shortcut::of(text).refusal(&[Shortcut::open()]);
            refusal.expect(text).words(english())
        };
        for (text, _) in TAKEN {
            assert!(why(text).contains(" is used by macOS for "), "{text}");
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
            assert_eq!(
                alone.refusal(&[]),
                Some(Refusal::OneAlone),
                "nobody could press it any more"
            );
        }
    }
}
