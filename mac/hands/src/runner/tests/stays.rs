//! What a field hides stays in it.

use super::*;
use crate::menus::testing::{app_with, item, menu};

fn press(keys: &[Key]) -> Action {
    Action::Press(keys.to_vec())
}

/// For a password, and its page shows it.
fn shown() -> Arc<FakeElement> {
    field().titled("Your password")
}

#[test]
fn nothing_is_copied_cut_or_dragged_out_of_a_field_that_hides_it() {
    let menu_of_it = Action::Click {
        at: INSIDE,
        button: Button::Right,
        count: 1,
    };
    let drag = Action::Drag {
        from: INSIDE,
        to: OUTSIDE,
    };
    for action in [
        press(&["cmd", "c"]),
        press(&["rightcmd", "x"]),
        press(&["cmd", "shift", "l"]),
        press(&["control", "k"]),
        menu_of_it,
        drag,
    ] {
        for mode in [Mode::Drive, Mode::Background] {
            let mut world = world();
            world.show(&[shown()]);
            assert_eq!(
                world.act(action.clone(), &everywhere(mode)),
                Err("bad_command"),
                "{action:?}"
            );
            assert!(world.sent.sent().is_empty(), "{action:?} {mode:?}");
            // As soon as another one has the keys, or is there.
            world.show(&[field()]);
            assert_ne!(
                world.act(action.clone(), &everywhere(mode)),
                Err("bad_command"),
                "{action:?}"
            );
        }
    }
}

#[test]
fn keys_that_are_held_count_and_a_page_says_which_field_has_them() {
    let drive = everywhere(Mode::Drive);
    let page = FakeElement::new("AXWebArea").with("AXFocusedUIElement", Attribute::Element(shown()));
    for with_the_keys in [shown(), page] {
        let mut world = world();
        world.show(&[with_the_keys]);
        world.act(Action::Hold("cmd"), &drive).unwrap();
        assert!(world.act(press(&["a"]), &drive).is_ok(), "what is selected stays there");
        assert_eq!(world.act(press(&["c"]), &drive), Err("bad_command"));
        assert!(world.runner.held().is_empty());
    }
}

#[test]
fn nothing_is_copied_out_of_an_app_for_passwords_nor_from_a_page_for_them() {
    const KEEPER: i32 = 700;
    let drive = everywhere(Mode::Drive);
    let drag = Action::Drag {
        from: INSIDE,
        to: OUTSIDE,
    };
    let copy = item("Copy Password");
    let mut keeper = world();
    keeper.desk.open_app(KEEPER, "Keeper", "com.bitwarden.desktop");
    let place = Rect::new(100.0, 100.0, 400.0, 300.0);
    keeper.desk.open_window(9, KEEPER, place);
    let app = app_with(&[menu("Keeper", &[]), menu("Edit", &[copy.clone(), item("Find")])]);
    let app = app.with("AXFocusedUIElement", Attribute::Element(field()));
    keeper.desk.describe(KEEPER, app);
    let page = FakeElement::new("AXWebArea").placed(place);
    let address = Attribute::Text("https://passwords.google.com/".into());
    let mut on_a_page = world();
    on_a_page.show(&[page.with("AXURL", address)]);
    for action in [press(&["cmd", "c"]), press(&["cmd", "shift", "c"])] {
        for world in [&mut keeper, &mut on_a_page] {
            assert_eq!(world.act(action.clone(), &drive), Err("bad_command"), "{action:?}");
            assert!(world.sent.sent().is_empty());
        }
    }
    assert_eq!(keeper.act(drag, &drive), Err("bad_command"));
    let mut choose = |way: &str| code(keeper.run(Order::Choose(way.into()), &drive)).map(drop);
    assert_eq!(choose("Edit > Copy Password"), Err("bad_command"));
    assert_eq!(choose("Edit > Find"), Ok(()));
    assert!(copy.done().is_empty());
}

#[test]
fn no_command_of_a_menu_copies_what_a_field_hides() {
    let (mut world, copy, paste) = (world(), item("Copiar"), item("Pegar"));
    let search = item("Usar la selección para buscar");
    let search = search.with("AXMenuItemCmdChar", Attribute::Text("E".into()));
    let edit = menu("Edición", &[copy.clone(), search.clone(), paste.clone()]);
    let app = app_with(&[menu("Notes", &[]), edit]);
    let app = app.with("AXFocusedUIElement", Attribute::Element(shown()));
    world.desk.describe(NOTES, app.clone());
    let mut choose = |way: &str| code(world.run(Order::Choose(way.into()), &everywhere(Mode::Drive))).map(drop);
    assert_eq!(choose("Edición > Copiar"), Err("bad_command"));
    assert_eq!(choose("Edición > Usar la selección para buscar"), Err("bad_command"));
    assert_eq!(choose("Edición > Pegar"), Ok(()));
    assert!(copy.done().is_empty() && search.done().is_empty());
    let _ = app.with("AXFocusedUIElement", Attribute::Element(field()));
    assert_eq!(choose("Edición > Copiar"), Ok(()));
    assert_eq!(
        (copy.done(), paste.done()),
        (vec!["AXPress".into()], vec!["AXPress".into()])
    );
}
