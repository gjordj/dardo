//! The names of keys.

use dardo_text::text::{lower, strip};

/// One of [`KEYS`].
pub type Key = &'static str;

/// Every key that a line can press.
#[rustfmt::skip]
pub const KEYS: &[Key] = &[
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m",
    "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z",
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
    "=", "+", "-", "]", "[", "'", ";", "\\", ",", "/", ".", "`",
    "return", "tab", "space", "delete", "forwarddelete", "escape",
    "left", "right", "up", "down", "home", "end", "pageup", "pagedown",
    "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
    "help", "capslock",
    "volumeup", "volumedown", "mute", "brightnessup", "brightnessdown", "playpause", "nexttrack", "previoustrack",
    "cmd", "shift", "option", "control", "fn",
    "rightcmd", "rightshift", "rightoption", "rightcontrol",
];

/// Characters that type as Return: line feed, carriage return, Enter
/// (U+0003), vertical tab, form feed, the file/group/record separators, next
/// line, and the Unicode line and paragraph separators.
pub const LINE_BREAKS: &[char] = &[
    '\n', '\r', '\x03', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
];

#[rustfmt::skip]
const MEDIA: &[Key] = &[
    "volumeup", "volumedown", "mute", "brightnessup", "brightnessdown", "playpause", "nexttrack", "previoustrack",
];

#[rustfmt::skip]
const MODIFIERS: &[Key] = &[
    "cmd", "shift", "option", "control", "fn",
    "rightcmd", "rightshift", "rightoption", "rightcontrol",
];

/// Other names that models use.
const ALIASES: &[(Key, &[&str])] = &[
    ("cmd", &["command", "meta", "super", "win", "⌘"]),
    ("shift", &["⇧"]),
    ("option", &["alt", "opt", "⌥"]),
    ("control", &["ctrl", "ctl", "⌃"]),
    ("rightcmd", &["rightwin"]),
    ("rightoption", &["rightalt"]),
    ("rightcontrol", &["rightctrl"]),
    ("return", &["enter", "ret", "↩"]),
    ("space", &["spacebar"]),
    ("delete", &["backspace", "bksp"]),
    ("forwarddelete", &["del"]),
    ("escape", &["esc"]),
    ("left", &["arrowleft"]),
    ("right", &["arrowright"]),
    ("up", &["arrowup"]),
    ("down", &["arrowdown"]),
    ("pageup", &["pgup", "page_up"]),
    ("pagedown", &["pgdn", "page_down"]),
    ("-", &["minus"]),
    ("+", &["plus"]),
    ("=", &["equal", "equals"]),
    (",", &["comma"]),
    (".", &["period"]),
    ("/", &["slash"]),
    ("\\", &["backslash"]),
    (";", &["semicolon"]),
    ("'", &["quote"]),
    ("`", &["backtick", "grave"]),
];

/// The key with this name, or with another one that models use. `windows`: the key that says Delete deletes forwards,
/// as it does there.
pub fn key(name: &str, windows: bool) -> Option<Key> {
    let name = lower(strip(name));
    if windows && name == "delete" {
        return Some("forwarddelete");
    }
    let alias = || ALIASES.iter().find(|(_, others)| others.contains(&name.as_str()));
    let key = KEYS.iter().find(|key| **key == name).copied();
    key.or_else(|| alias().map(|(key, _)| *key))
}

/// `cmd+shift+t`. `None`: one of them is no key.
pub fn combo(text: &str, windows: bool) -> Option<Vec<Key>> {
    let text = strip(text).replace(' ', "");
    // The last `+` of `cmd++` is a key.
    let (names, plus) = match text.strip_suffix("++") {
        Some(names) => (names, Some("+")),
        None => (text.as_str(), None),
    };
    names.split('+').chain(plus).map(|name| key(name, windows)).collect()
}

pub fn is_modifier(key: Key) -> bool {
    MODIFIERS.contains(&key)
}

/// Sound, brightness and music: the key is for the computer, whatever app is in front, and no app sees it.
pub fn is_media(key: &str) -> bool {
    MEDIA.contains(&key)
}

/// A Mac takes a picture of its whole screen with them, whatever app is in front, and needs no more of the user. The
/// other keys for a screenshot wait for their hand.
pub fn is_screenshot(keys: &[Key]) -> bool {
    let mut keys: Vec<&str> = keys
        .iter()
        .map(|key| unside(key))
        .filter(|key| *key != "control")
        .collect();
    keys.sort_unstable();
    keys == ["3", "cmd", "shift"]
}

/// The same with Control: the picture goes into the clipboard, and macOS shows nobody that it did.
pub fn copies_the_screen(keys: &[Key]) -> bool {
    is_screenshot(keys) && keys.iter().any(|key| unside(key) == "control")
}

/// What is gone after some keys of a Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closes {
    /// A tab, a window or all windows of an app.
    Window,
    App,
}

pub fn closes(keys: &[Key]) -> Option<Closes> {
    let mut keys: Vec<&str> = keys.iter().map(|key| unside(key)).collect();
    keys.sort_unstable();
    match keys[..] {
        ["cmd", "w"] | ["cmd", "shift", "w"] | ["cmd", "option", "w"] => Some(Closes::Window),
        ["cmd", "q"] => Some(Closes::App),
        _ => None,
    }
}

/// What is selected leaves its field with them, all of them down together: into the clipboard, or into a search, a note or
/// a window that shows it. `on_mac`: elsewhere Control does what Cmd does there.
pub fn take_out<'a>(keys: impl IntoIterator<Item = &'a str>, on_mac: bool) -> bool {
    let down: Vec<&str> = keys.into_iter().map(unside).collect();
    let is_down = |key| down.contains(&key);
    let copies = is_down("c") || is_down("x");
    match on_mac {
        true => {
            // What to search for is the same in every app, and a Mac offers a search in the web and a note.
            let takes = copies || is_down("e") || is_down("shift") && (is_down("l") || is_down("y"));
            // It explains a word in a window. And what Control+K deletes is there for Control+Y.
            let shows = is_down("control") && is_down("d");
            is_down("cmd") && (takes || shows) || is_down("control") && is_down("k")
        }
        false => is_down("control") && copies || is_down("shift") && is_down("forwarddelete"),
    }
}

/// `cmd` for `rightcmd`: the one on the left does the same.
pub fn unside(key: &str) -> &str {
    key.strip_prefix("right").filter(|left| !left.is_empty()).unwrap_or(key)
}

/// `cmd+shift+t`, which [`combo`] reads as the same keys everywhere.
pub fn joined(keys: &[Key]) -> String {
    let names: Vec<&str> = keys.iter().map(|key| written(key)).collect();
    names.join("+")
}

/// The name that means this key in every line: `delete` is another one on Windows, and some signs are part of how a line
/// is written.
pub(crate) fn written(key: Key) -> &'static str {
    match key {
        "delete" => "backspace",
        "+" => "plus",
        "," => "comma",
        "`" => "backtick",
        _ => key,
    }
}

pub fn has_line_break(text: &str) -> bool {
    text.contains(LINE_BREAKS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_keys_take_out_what_is_selected() {
        let take_out = |keys: &str, on_mac: bool| super::take_out(combo(keys, !on_mac).unwrap(), on_mac);
        for keys in [
            "cmd+c",
            "rightcmd+x",
            "cmd+option+c",
            "cmd+e",
            "cmd+shift+l",
            "cmd+shift+y",
            "cmd+control+d",
            "control+k",
        ] {
            assert!(take_out(keys, true), "{keys}");
        }
        for keys in ["ctrl+c", "rightctrl+x", "ctrl+shift+c", "shift+forwarddelete"] {
            assert!(take_out(keys, false), "{keys}");
        }
        for keys in [
            "cmd+a",
            "cmd+v",
            "cmd+z",
            "cmd+l",
            "cmd+shift+z",
            "control+a",
            "c",
            "shift+x",
            "delete",
            "return",
        ] {
            assert!(!take_out(keys, true), "{keys}");
        }
        for keys in ["ctrl+a", "ctrl+v", "cmd+c", "ctrl+k", "forwarddelete"] {
            assert!(!take_out(keys, false), "{keys}");
        }
    }

    #[test]
    fn a_key_has_many_names() {
        for (name, windows, expected) in [
            (" Ctrl ", false, Some("control")),
            ("A", false, Some("a")),
            ("\u{212a}", false, Some("k")),
            ("⌘", false, Some("cmd")),
            ("delete", false, Some("delete")),
            ("delete", true, Some("forwarddelete")),
            ("backspace", true, Some("delete")),
            ("", false, None),
            ("any", false, None),
        ] {
            assert_eq!(key(name, windows), expected, "{name}");
        }
        assert!(ALIASES.iter().all(|(key, _)| KEYS.contains(key)));
        assert!(MODIFIERS.iter().chain(MEDIA).all(|key| KEYS.contains(key)));
    }

    #[test]
    fn a_screenshot_is_of_the_whole_screen() {
        let takes_one = |keys| is_screenshot(&combo(keys, false).unwrap());
        let copies = |keys| copies_the_screen(&combo(keys, false).unwrap());
        for (keys, is_copied) in [
            ("cmd+shift+3", false),
            ("shift+rightcmd+3", false),
            ("ctrl+cmd+shift+3", true),
            ("rightctrl+cmd+shift+3", true),
        ] {
            assert!(takes_one(keys), "{keys}");
            assert_eq!(copies(keys), is_copied, "{keys}");
        }
        for keys in [
            "cmd+shift+4",
            "cmd+shift+5",
            "cmd+3",
            "shift+3",
            "3",
            "cmd+shift+option+3",
            "ctrl+cmd+shift+4",
        ] {
            assert!(!takes_one(keys) && !copies(keys), "{keys}");
        }
    }

    #[test]
    fn some_keys_close_what_is_in_front() {
        for (keys, expected) in [
            ("cmd+w", Some(Closes::Window)),
            ("w+rightcmd", Some(Closes::Window)),
            ("shift+cmd+w", Some(Closes::Window)),
            ("cmd+alt+w", Some(Closes::Window)),
            ("cmd+q", Some(Closes::App)),
            // A word is gone in a terminal.
            ("ctrl+w", None),
            ("cmd+ctrl+q", None),
            ("w", None),
        ] {
            assert_eq!(closes(&combo(keys, false).unwrap()), expected, "{keys}");
        }
    }

    #[test]
    fn keys_go_down_together() {
        for (text, expected) in [
            ("cmd+shift+T", Some(vec!["cmd", "shift", "t"])),
            ("cmd + page up", Some(vec!["cmd", "pageup"])),
            ("cmd++", Some(vec!["cmd", "+"])),
            ("plus", Some(vec!["+"])),
            ("volumeup+volumeup", Some(vec!["volumeup", "volumeup"])),
            ("+", None),
            ("++", None),
            ("cmd+", None),
            ("cmd+nope", None),
        ] {
            assert_eq!(combo(text, false), expected, "{text}");
        }
    }
}
