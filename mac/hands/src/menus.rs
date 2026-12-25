//! The commands in the menus of an app: read there, and chosen, without a menu that opens.

use std::iter;
use std::time::Instant;

use dardo_lines::called::plain;
use dardo_lines::keys::{Key, joined, key};
use dardo_lines::way::titles;
use dardo_system::{Attribute, Handle};

use crate::keys;

const READ: [&str; 6] = [
    "AXTitle",
    "AXEnabled",
    "AXChildren",
    "AXMenuItemCmdChar",
    "AXMenuItemCmdVirtualKey",
    "AXMenuItemCmdModifiers",
];

#[derive(Clone)]
pub struct MenuCommand {
    pub title: String,
    /// The titles of the menus that it is in, the outer one first.
    pub menus: Vec<String>,
    /// They do the same: `cmd+shift+s`.
    pub keys: Option<String>,
    pub is_disabled: bool,
    item: Handle,
}

/// Nothing is at the end of that way.
#[derive(Debug, PartialEq)]
pub(crate) struct NotThere {
    /// The last menu on it that is there. `None`: not even the first is.
    pub menu: Option<String>,
    /// What can be chosen in that one, or in the bar.
    pub titles: Vec<String>,
}

/// Something in a menu or in the bar.
struct Item {
    command: MenuCommand,
    /// What it opens.
    menu: Option<Handle>,
}

impl MenuCommand {
    /// Its app does it, as after a click on it.
    pub(crate) fn choose(&self) -> bool {
        self.item.perform("AXPress")
    }
}

/// All of them, with those that are dim. `None`: there is no time for that, and one that is missing may have the same
/// name.
pub fn commands(app: &Handle, until: Instant) -> Option<Vec<MenuCommand>> {
    let mut commands = vec![];
    for (place, Item { command, menu }) in bar(app).into_iter().enumerate() {
        // From the menu of the app itself the services of all others open.
        let goes_deeper = place > 0;
        if let Some(menu) = menu {
            read_all(&menu, &[command.title], goes_deeper, until, &mut commands)?;
        }
    }
    Some(commands)
}

/// `None`: there is no time for it.
fn read_all(
    menu: &Handle,
    menus: &[String],
    goes_deeper: bool,
    until: Instant,
    commands: &mut Vec<MenuCommand>,
) -> Option<()> {
    for item in menu.children() {
        if Instant::now() >= until {
            return None;
        }
        let Some(Item { command, menu }) = Item::read(item, menus) else {
            continue;
        };
        match menu {
            None => commands.push(command),
            Some(menu) if goes_deeper => {
                let before = commands.len();
                let menus = [menus, &[command.title]].concat();
                read_all(&menu, &menus, goes_deeper, until, commands)?;
                // Nobody gets into a menu that is dim.
                for inside in &mut commands[before..] {
                    inside.is_disabled |= command.is_disabled;
                }
            }
            Some(_) => {}
        }
    }
    Some(())
}

/// What is at the end of that way: `File > Export as PDF…`.
pub fn command(app: &Handle, way: &str) -> Option<MenuCommand> {
    find(app, way).ok()
}

pub(crate) fn find(app: &Handle, way: &str) -> Result<MenuCommand, NotThere> {
    let (mut items, mut menus) = (bar(app), vec![]);
    let mut titles = titles(way).into_iter().peekable();
    while let Some(title) = titles.next() {
        let (title, menu) = match called(title, &items) {
            Some(Item { command, menu: None }) if titles.peek().is_none() => return Ok(command.clone()),
            Some(Item {
                command,
                menu: Some(menu),
            }) => (command.title.clone(), menu.clone()),
            // Nothing is called so, or it opens nothing.
            _ => break,
        };
        menus.push(title);
        items = inside(&menu, &menus);
    }
    let usable = items.into_iter().filter(|item| !item.command.is_disabled);
    Err(NotThere {
        menu: menus.pop(),
        titles: usable.map(|item| item.command.title).collect(),
    })
}

/// The one with that title, or else with nearly that one: in other letters, or without the "…".
fn called<'a>(title: &str, items: &'a [Item]) -> Option<&'a Item> {
    let wanted = plain(title);
    let fit = |Item { command, .. }: &Item| {
        let is_other = command.title != title;
        let is_near = !wanted.is_empty() && plain(&command.title) == wanted;
        (!is_other || is_near).then_some((is_other, command.is_disabled))
    };
    let fitting = items.iter().filter_map(|item| Some((fit(item)?, item)));
    fitting.min_by_key(|(fit, _)| *fit).map(|(_, item)| item)
}

/// The menus of the app. The first in the bar is the same in every app, and none of its own.
fn bar(app: &Handle) -> Vec<Item> {
    let bar = app.element("AXMenuBar").map(|bar| bar.children()).unwrap_or_default();
    let its_own = bar.into_iter().skip(1);
    its_own.filter_map(|item| Item::read(item, &[])).collect()
}

fn inside(menu: &Handle, menus: &[String]) -> Vec<Item> {
    let items = menu.children().into_iter();
    items.filter_map(|item| Item::read(item, menus)).collect()
}

impl Item {
    /// `None`: it has no title, as the line between two others.
    fn read(item: Handle, menus: &[String]) -> Option<Item> {
        let mut read = item.read(&READ).into_iter();
        let mut next = || read.next().flatten();
        let title = next().and_then(Attribute::text)?.trim().to_owned();
        let is_disabled = next().and_then(Attribute::flag) == Some(false);
        let menu = next().and_then(Attribute::elements).unwrap_or_default();
        let [sign, code, held] = [next(), next(), next()].map(|said| said.and_then(Attribute::text));
        let keys = shortcut(
            &sign.unwrap_or_default(),
            code.and_then(|code| code.parse().ok()),
            held.and_then(|held| held.parse().ok()).unwrap_or_default(),
        );
        (!title.is_empty()).then(|| Item {
            command: MenuCommand {
                title,
                menus: menus.to_vec(),
                keys,
                is_disabled,
                item,
            },
            menu: menu.into_iter().next(),
        })
    }
}

/// As `press` takes it. `sign`: what is on its last key, or else that is known by its number. `held`: the others, as
/// accessibility tells them.
fn shortcut(sign: &str, code: Option<u16>, held: u8) -> Option<String> {
    let by_sign = match sign {
        "\u{8}" | "\u{7f}" => Some("delete"),
        "\r" | "\u{3}" => Some("return"),
        "\t" => Some("tab"),
        "\u{1b}" => Some("escape"),
        " " => Some("space"),
        _ => key(sign, false),
    };
    // 8 is without cmd. More than that is a key that no line has here.
    let down = [
        ("cmd", held & 8 == 0),
        ("control", held & 4 != 0),
        ("option", held & 2 != 0),
        ("shift", held & 1 != 0),
    ];
    let last = by_sign.or_else(|| keys::name(code?)).filter(|_| held < 16)?;
    let down = down.into_iter().filter_map(|(name, is_down)| is_down.then_some(name));
    Some(joined(&down.chain(iter::once(last)).collect::<Vec<Key>>()))
}

#[cfg(test)]
pub(crate) mod testing {
    use std::sync::Arc;

    use dardo_system::testing::FakeElement;

    use super::*;

    pub fn item(title: &str) -> Arc<FakeElement> {
        FakeElement::new("AXMenuItem").titled(title).doing(&["AXPress"])
    }

    pub fn dim(title: &str) -> Arc<FakeElement> {
        item(title).with("AXEnabled", Attribute::Flag(false))
    }

    pub fn menu(title: &str, items: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        item(title).around(&[FakeElement::new("AXMenu").around(items)])
    }

    /// An app with these menus, after the one that every app has.
    pub fn app_with(menus: &[Arc<FakeElement>]) -> Arc<FakeElement> {
        let every = [menu("Apple", &[item("Restart…")])];
        let bar = FakeElement::new("AXMenuBar").around(&[&every[..], menus].concat());
        FakeElement::new("AXApplication").with("AXMenuBar", Attribute::Element(bar))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use dardo_system::testing::FakeElement;

    use super::testing::{app_with, dim, item, menu};
    use super::*;

    /// The ways to all commands, with their keys, and which are dim.
    fn read(menus: &[Arc<FakeElement>], within: Duration) -> Option<Vec<String>> {
        let app: Handle = app_with(menus);
        let told = |command: MenuCommand| {
            let way = format!("{} > {}", command.menus.join(" > "), command.title);
            let keys = command.keys.map(|keys| format!(" ({keys})"));
            let dim = command.is_disabled.then_some(", dim");
            way + &keys.unwrap_or_default() + dim.unwrap_or_default()
        };
        let commands = commands(&app, Instant::now() + within)?;
        Some(commands.into_iter().map(told).collect())
    }

    #[test]
    fn it_reads_all_commands_with_their_keys_and_says_which_are_dim() {
        let save = item("Save").with("AXMenuItemCmdChar", Attribute::Text("S".into()));
        let line = FakeElement::new("AXMenuItem").titled("");
        let file = [
            save.with("AXMenuItemCmdModifiers", Attribute::Number(1.0)),
            line,
            dim("Revert"),
            menu("Export", &[item("PDF…")]),
            menu("Share", &[item("Mail")]).with("AXEnabled", Attribute::Flag(false)),
        ];
        let services = menu("Services", &[item("Look Up")]);
        let menus = [
            menu("Notes", &[item("About Notes"), services]),
            menu("File", &file),
            menu("Window", &[]),
        ];
        assert_eq!(
            read(&menus, Duration::from_secs(60)).unwrap(),
            [
                "Notes > About Notes",
                "File > Save (cmd+shift+s)",
                "File > Revert, dim",
                "File > Export > PDF…",
                "File > Share > Mail, dim",
            ]
        );
    }

    /// One that is missing may have the same name as one that was read.
    #[test]
    fn it_reads_all_of_them_or_says_that_there_was_no_time() {
        let fonts: Vec<_> = (0..200).map(|n| item(&format!("Font {n}"))).collect();
        let menus = [menu("Notes", &[]), menu("Fonts", &fonts)];
        assert_eq!(read(&menus, Duration::from_secs(60)).unwrap().len(), 200);
        assert_eq!(read(&menus, Duration::ZERO), None);
        assert_eq!(read(&[], Duration::ZERO).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn the_keys_of_a_command_are_written_as_a_line_takes_them() {
        for (sign, code, held, keys) in [
            ("S", None, 0, Some("cmd+s")),
            ("S", None, 3, Some("cmd+option+shift+s")),
            (",", None, 0, Some("cmd+comma")),
            ("\u{8}", None, 0, Some("cmd+backspace")),
            ("", Some(51), 0, Some("cmd+backspace")),
            ("\t", None, 12, Some("control+tab")),
            ("", Some(96), 8, Some("f5")),
            // The key with the globe is in it.
            ("F", None, 24, None),
            ("Ñ", None, 0, None),
            ("", None, 0, None),
        ] {
            assert_eq!(shortcut(sign, code, held).as_deref(), keys, "{sign:?} {code:?} {held}");
        }
    }
}
