//! A command of a menu, without a menu that opens.

use super::*;
use crate::menus::testing::{app_with, dim, item, menu};

impl World {
    fn choose(&mut self, way: &str, scope: &Scope) -> Result<(), String> {
        let done = self.run(Order::Choose(way.into()), scope);
        done.map(drop).map_err(|refused| refused.error.into_owned())
    }

    /// Whether it was done, or else why not. No key and no click goes out for it.
    fn chooses(&mut self, way: &str) -> Result<(), String> {
        let done = self.choose(way, &everywhere(Mode::Drive));
        assert!(self.sent.sent().is_empty(), "{way}");
        done
    }
}

#[test]
fn a_command_is_chosen_and_no_menu_opens() {
    for (way, mode, is_done) in [
        ("File > Export > PDF…", Mode::Drive, true),
        // As somebody writes it who saw it once.
        ("file > export > pdf", Mode::Background, true),
        ("File > Export > PDF…", Mode::DryRun, false),
    ] {
        let (mut world, pdf) = (world(), item("PDF…"));
        let file = menu("File", &[item("Save"), menu("Export", &[item("Word…"), pdf.clone()])]);
        world.desk.describe(NOTES, app_with(&[menu("Notes", &[]), file]));
        world.choose(way, &everywhere(mode)).unwrap();
        let done = if is_done { vec!["AXPress"] } else { vec![] };
        assert_eq!(pdf.done(), done, "{way} {mode:?}");
        assert!(world.sent.sent().is_empty(), "no mouse and no keys");
    }
}

#[test]
fn it_says_what_there_is_when_the_command_is_not() {
    let mut world = world();
    let (save, print) = (item("Save"), dim("Print…"));
    let file = menu("File", &[save.clone(), menu("Export", &[]), print.clone()]);
    world.desk.describe(NOTES, app_with(&[menu("Notes", &[]), file]));
    let in_file = "no_command: File: \"Save\", \"Export\"";
    for (way, why) in [
        ("File > Send", in_file),
        ("File > Save > Twice", in_file),
        ("Datei > Sichern", "no_command: its menus: \"Notes\", \"File\""),
        // That one is of the Mac.
        ("Apple > Restart…", "no_command: its menus: \"Notes\", \"File\""),
        ("File > Export", "no_command"),
        ("File > Print…", "element_disabled"),
    ] {
        assert_eq!(world.chooses(way), Err(why.into()), "{way}");
    }
    assert!(save.done().is_empty() && print.done().is_empty());
    world.desk.describe(NOTES, FakeElement::new("AXApplication"));
    assert_eq!(world.chooses("File > Save"), Err("no_command".into()));
}

#[test]
fn the_menus_are_those_of_the_app_that_the_keys_would_go_to() {
    let mut world = world();
    let [ours, theirs] = [(); 2].map(|()| item("Save"));
    for (app, save) in [(NOTES, &ours), (CHAT, &theirs)] {
        let file = menu("File", std::slice::from_ref(save));
        world.desk.describe(app, app_with(&[menu("App", &[]), file]));
    }
    world.desk.bring_forward(CHAT);
    for mode in [Mode::Drive, Mode::Background] {
        world.choose("File > Save", &only_notes(mode)).unwrap();
    }
    assert_eq!((ours.done().len(), theirs.done().len()), (2, 0));
    world.choose("File > Save", &everywhere(Mode::Drive)).unwrap();
    assert_eq!((ours.done().len(), theirs.done().len()), (2, 1));
}

#[test]
fn nothing_is_chosen_in_the_menus_of_dardo_nor_after_a_stop() {
    let mut world = world();
    let quit = item("Quit");
    let menus = || app_with(&[menu("Dardo", std::slice::from_ref(&quit))]);
    world.desk.describe(NOTES, menus());
    let ticket = world.brake.ticket();
    world.brake.pull();
    let order = Order::Choose("Dardo > Quit".into());
    let done = world.runner.run(&order, &everywhere(Mode::Drive), &ticket);
    assert_eq!(code(done), Err("interrupted"));
    world.desk.open_app(own(), "Dardo", "org.example.dardo");
    world.desk.open_window(8, own(), WINDOW);
    world.desk.bring_forward(own());
    world.desk.describe(own(), menus());
    assert_eq!(world.chooses("Dardo > Quit"), Err("no_target_app".into()));
    assert!(quit.done().is_empty());
}
