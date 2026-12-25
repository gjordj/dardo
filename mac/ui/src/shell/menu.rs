//! The menu of the program. Nobody sees it, but AppKit finds there what ⌘V
//! means in a field.

use dardo_language::menu::Texts;
use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use crate::draw::{Act, Target};
use crate::page::button;
use crate::shown::Window;

pub fn main(act: &Act, texts: &Texts, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let edit = [
        (texts.undo, sel!(undo:), "z"),
        (texts.redo, sel!(redo:), "Z"),
        (texts.cut, sel!(cut:), "x"),
        (texts.copy, sel!(copy:), "c"),
        (texts.paste, sel!(paste:), "v"),
        (texts.select_all, sel!(selectAll:), "a"),
        (texts.close, sel!(performClose:), "w"),
    ];
    let of_fields = NSMenu::new(mtm);
    for (title, action, key) in edit {
        of_fields.addItem(&item(title, action, key, mtm));
    }
    let of_the_program = NSMenu::new(mtm);
    of_the_program.addItem(&settings(act, texts.settings, mtm));
    of_the_program.addItem(&item(texts.quit, sel!(terminate:), "q", mtm));
    let all = NSMenu::new(mtm);
    for menu in [of_the_program, of_fields] {
        let holder = NSMenuItem::new(mtm);
        holder.setSubmenu(Some(&menu));
        all.addItem(&holder);
    }
    all
}

fn settings(act: &Act, title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let open = button(title, |own| own.open(Window::Settings));
    let target = Target::new(open.kind, act.clone(), mtm);
    let item = item(title, sel!(act:), ",", mtm);
    // SAFETY: the target has that method, and the item holds it.
    unsafe {
        item.setTarget(Some(&target));
        item.setRepresentedObject(Some(&target));
    }
    item
}

/// With ⌘, for whoever has the keyboard and knows this.
fn item(title: &str, action: Sel, key: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let (title, key) = (NSString::from_str(title), NSString::from_str(key));
    // SAFETY: AppKit asks everybody whether they have that method.
    unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &title, Some(action), &key) }
}
