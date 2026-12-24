//! "Press Save": a control or a command of a menu by its name, from the words to the line.

use dardo_data::By;
use dardo_live::Ordered;
use dardo_protocol::Origin;

use super::*;
use crate::session::instant::Instant;
use crate::session::live::testing::{config, desk};
use crate::session::planning::{Started, Wanted};
use crate::session::trace::Came;

fn an_app_that_tells(mode: &str) -> Value {
    json!({"mode": mode, "capabilities": ["ax.query", "ax.at"]})
}

fn an_app_with_menus() -> Value {
    json!({"mode": "drive", "capabilities": ["ax.query", "ax.at", "ax.menus"]})
}

fn button(title: &str, x: i64) -> Value {
    json!({"role": "AXButton", "title": title, "x": x, "y": 10, "w": 20, "h": 10})
}

/// A browser makes one name of the texts in it.
fn row(first: &str, below: &str, x: i64) -> Value {
    json!({
        "role": "AXButton", "label": format!("{first}, {below}"), "first_text": first,
        "x": x, "y": 10, "w": 20, "h": 10,
    })
}

/// `value`: "1" when it is on.
fn switch(title: &str, x: i64, value: &str) -> Value {
    json!({"role": "AXCheckBox", "title": title, "value": value, "x": x, "y": 10, "w": 20, "h": 10})
}

/// In a closed menu it is nowhere.
fn command(menus: &str, title: &str, keys: &str) -> Value {
    json!({"role": "AXMenuItem", "ancestor": menus, "title": title, "keys": keys, "x": 0, "y": 0, "w": 0, "h": 0})
}

fn begins(world: &World, words: &str) -> Started {
    let trace = world.place.orders(words, By::Typed, Came::now(world.place.clock));
    let wanted = Wanted {
        trace,
        ..Wanted::new(words, Origin::User)
    };
    world.session.planning.start(wanted).unwrap()
}

async fn types(world: &World, words: &str) {
    begins(world, words).work.await.unwrap();
    // Let the app do the last of it.
    sleep(Duration::from_millis(50)).await;
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_name_of_a_button_is_enough() {
    for (words, title) in [
        ("press Save", "Save…"),
        ("Pulsa Guardar.", "Guardar"),
        ("Pulsa Guardar.", "Save"),
        ("Dale al botón de guardar", "Sichern"),
        ("Drück auf Speichern", "Guardar"),
        ("保存を押して", "Save (⌘S)"),
    ] {
        let (world, model) = World::planning(an_app_that_tells("drive"), [""; 0]);
        world.app.shows.replace(vec![button("Cancel", 0), button(title, 40)]);
        types(&world, words).await;
        assert_eq!(world.app.lines(), ["click 50 15"], "{words} {title}");
        assert_eq!(model.turns(), 0);
        assert!(world.app.heard("error").is_empty());
        assert_eq!(world.states(), [ACTIVE, "done"]);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_row_with_more_in_it_goes_by_its_first_text() {
    let (world, model) = World::planning(an_app_that_tells("drive"), [""; 0]);
    let rows = vec![
        row("Privacy", "Hidden profile", 0),
        row("Deliveries", "12 Elm Street", 40),
    ];
    world.app.shows.replace(rows);
    types(&world, "Click Deliveries.").await;
    assert_eq!((world.app.lines(), model.turns()), (vec!["click 50 15".into()], 0));
    let asked = &world.app.heard("ax.query")[0];
    assert_eq!(asked["front"], true, "nobody waits for what is behind");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_name_does_not_tell_is_for_the_model() {
    let over_it = json!({"role": "AXGroup", "label": "Tip of the day", "x": 0, "y": 0, "w": 128, "h": 96});
    for (words, shows) in [
        ("click Save", vec![button("Save As…", 0), button("Cancel", 40)]),
        ("click Save", vec![button("Save, then close", 0), button("Cancel", 40)]),
        (
            "click Deliveries",
            vec![
                row("Deliveries", "12 Elm Street", 0),
                row("Deliveries", "3 Oak Road", 40),
            ],
        ),
        ("click Save", vec![button("Save", 0), button("Save", 40)]),
        ("pulsa Guardar", vec![button("Save", 0), button("Sichern", 40)]),
        ("click Save", vec![button("Save", 40), over_it]),
        // One that says how to press it is a task.
        ("click Save and close it", vec![button("Save", 40)]),
    ] {
        let (world, model) = World::planning(an_app_that_tells("drive"), ["done \"looked\"\n"]);
        world.app.shows.replace(shows);
        types(&world, words).await;
        assert_eq!(world.app.lines(), ["done \"looked\""], "{words}");
        assert_eq!(model.turns(), 1, "{words}");
        assert!(world.app.heard("error").is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_switch_is_pressed_when_it_is_not_so_already() {
    for (words, value, lines) in [
        ("Turn on Wi-Fi", "0", &["click 50 15"][..]),
        ("Enciende el Wi-Fi.", "1", &[]),
        ("Apaga el wifi, por favor", "1", &["click 50 15"]),
        ("Schalte das WLAN aus", "0", &[]),
    ] {
        let (world, model) = World::planning(an_app_that_tells("drive"), [""; 0]);
        let shows = vec![switch("Bluetooth", 0, "1"), switch("Wi-Fi", 40, value)];
        world.app.shows.replace(shows);
        types(&world, words).await;
        assert_eq!(world.app.lines(), lines, "{words}");
        assert_eq!(model.turns(), 0, "{words}");
        assert!(world.app.heard("error").is_empty());
        assert_eq!(world.states(), [ACTIVE, "done"]);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_switch_that_nobody_is_sure_of_is_for_the_model() {
    for shows in [
        vec![button("Wi-Fi", 40)],
        vec![switch("Wi-Fi", 40, "")],
        vec![switch("Wi-Fi", 0, "1"), switch("Wi-Fi", 40, "0")],
    ] {
        let (world, model) = World::planning(an_app_with_menus(), ["done \"looked\"\n"]);
        world.app.shows.replace(shows);
        world.app.menus.replace(vec![command("View", "Wi-Fi", "")]);
        types(&world, "Turn on Wi-Fi").await;
        assert_eq!(world.app.lines(), ["done \"looked\""]);
        assert_eq!(model.turns(), 1);
        assert!(world.app.heard("error").is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_command_of_a_closed_menu_is_enough_too() {
    for (words, line) in [
        ("click Save", "choose \"File > Save…\""),
        ("Pulsa Guardar.", "choose \"File > Save…\""),
        ("press export pdf", "choose \"File > Export > PDF…\""),
        ("Klick auf Zoom In", "choose \"View > Zoom In\""),
        // What they see goes first.
        ("click Zoom Out", "click 50 15"),
    ] {
        let (world, model) = World::planning(an_app_with_menus(), [""; 0]);
        world
            .app
            .shows
            .replace(vec![button("Cancel", 0), button("Zoom Out", 40)]);
        world.app.menus.replace(vec![
            command("File", "Save…", "cmd+s"),
            command("File > Export", "PDF…", ""),
            command("View", "Zoom In", "cmd++"),
            command("View", "Zoom Out", "cmd+-"),
        ]);
        types(&world, words).await;
        assert_eq!(world.app.lines(), [line], "{words}");
        assert_eq!(model.turns(), 0);
        assert!(world.app.heard("error").is_empty());
        assert_eq!(world.states(), [ACTIVE, "done"]);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn no_command_is_chosen_where_nobody_knows_what_they_mean() {
    let dim = json!({"role": "AXButton", "title": "Save", "enabled": false, "x": 40, "y": 10, "w": 20, "h": 10});
    let save = |menus: &str| command(menus, "Save", "cmd+s");
    let dim_save = |menus: &str| {
        let mut save = save(menus);
        save["enabled"] = json!(false);
        save
    };
    for (words, shows, menus) in [
        (
            "click Save",
            vec![button("Save", 0), button("Save", 40)],
            vec![save("File")],
        ),
        ("click Save", vec![dim], vec![save("File")]),
        ("click the Save button", vec![button("Cancel", 0)], vec![save("File")]),
        (
            "click Save",
            vec![button("Cancel", 0)],
            vec![save("File"), save("Edit")],
        ),
        (
            "click Save",
            vec![button("Cancel", 0)],
            vec![dim_save("File"), save("Edit")],
        ),
        ("click File", vec![button("Cancel", 0)], vec![save("File")]),
    ] {
        let (world, model) = World::planning(an_app_with_menus(), ["done \"looked\"\n"]);
        world.app.shows.replace(shows);
        world.app.menus.replace(menus);
        types(&world, words).await;
        assert_eq!(world.app.lines(), ["done \"looked\""], "{words}");
        assert_eq!(model.turns(), 1, "{words}");
        assert!(world.app.heard("error").is_empty());
    }
}

/// There may be another one of that name.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_goes_by_its_name_in_a_list_that_does_not_hold_all() {
    for (cuts, words, shows) in [
        ("front", "click Save", button("Save", 40)),
        ("front", "turn on Wi-Fi", switch("Wi-Fi", 40, "0")),
        ("front", "click Save", button("Cancel", 40)),
        ("menus", "click Save", button("Cancel", 40)),
    ] {
        let (world, model) = World::planning(an_app_with_menus(), ["done \"looked\"\n"]);
        world.app.shows.replace(vec![shows]);
        world.app.menus.replace(vec![command("File", "Save", "cmd+s")]);
        world.app.cuts.set(cuts);
        types(&world, words).await;
        assert_eq!(world.app.lines(), ["done \"looked\""], "{words}, {cuts}");
        assert_eq!(model.turns(), 1, "{words}, {cuts}");
        assert!(world.app.heard("error").is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn before_the_first_picture_nobody_knows_what_is_on_the_screen() {
    let world = World::unseen(an_app_with_menus());
    world.app.shows.replace(vec![button("Cancel", 0)]);
    world.app.menus.replace(vec![command("File", "Save", "cmd+s")]);
    let finds = async || {
        let save = Instant::named("press Save", false, &world.place).unwrap();
        save.found(&world.place).await.is_some()
    };
    assert!(!finds().await);
    world.app.show_screen();
    assert!(finds().await);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_command_that_is_gone_when_its_turn_comes_is_for_the_model() {
    let (world, model) = World::planning(an_app_with_menus(), ["done \"looked\"\n"]);
    world.app.shows.replace(vec![button("Cancel", 0)]);
    world.app.menus.replace(vec![command("File", "Save", "cmd+s")]);
    world.app.fails.borrow_mut().push_back("no_command: File: \"Close\"");
    types(&world, "press Save").await;
    assert_eq!(world.app.lines(), ["choose \"File > Save\"", "done \"looked\""]);
    assert_eq!(model.turns(), 1);
    assert!(world.app.heard("error").is_empty());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_waits_long_for_an_app_that_does_not_tell() {
    let (world, model) = World::planning(an_app_that_tells("drive"), ["done \"looked\"\n"]);
    world.app.shows.replace(vec![button("Save", 40)]);
    world.app.tells_in.set(Duration::from_millis(900));
    let task = begins(&world, "press Save");
    sleep(Duration::from_millis(350)).await;
    assert_eq!(model.turns(), 1, "it is asked by then");
    task.work.await.unwrap();
    assert_eq!(world.app.lines(), ["done \"looked\""]);
    // The screen and then the menus have no more time than the screen alone.
    let (world, model) = World::planning(an_app_with_menus(), ["done \"looked\"\n"]);
    world.app.shows.replace(vec![button("Cancel", 40)]);
    world.app.menus.replace(vec![command("File", "Save", "cmd+s")]);
    world.app.tells_in.set(Duration::from_millis(200));
    let task = begins(&world, "press Save");
    sleep(Duration::from_millis(350)).await;
    assert_eq!(model.turns(), 1, "it is asked by then");
    task.work.await.unwrap();
    assert_eq!(world.app.lines(), ["done \"looked\""]);
    for asked in [json!({"mode": "drive"}), an_app_that_tells("guide")] {
        let (world, model) = World::planning(asked, ["done \"looked\"\n"]);
        types(&world, "press Save").await;
        assert_eq!(model.turns(), 1);
        assert!(world.app.heard("ax.query").is_empty(), "it is not even asked");
    }
}

/// As when the model writes that line: what they asked for in their own words passes.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_cannot_be_taken_back_waits_for_a_yes() {
    for (words, control, is_asked) in [
        ("Pulsa Guardar", button("Save", 40), false),
        ("Drück auf Löschen", button("Delete", 40), true),
        ("Drück auf Kaufen", button("Comprar", 40), true),
        ("Pulsa Comprar", button("Jetzt kaufen", 40), true),
        ("Pulsa Pagar", button("Pagar", 40), true),
        // All that a row says counts, and so does what they said themselves.
        ("Click Deliveries", row("Deliveries", "12 Elm Street", 40), false),
        ("Click Drafts", row("Drafts", "Delete all of them", 40), true),
        ("Click Delete", row("Delete", "all my files", 40), false),
        ("Click Delete", button("Delete", 40), false),
    ] {
        let world = World::with(
            an_app_that_tells("drive"),
            ScriptedModel::new([""; 0]),
            judged_by_words(),
        );
        world.app.shows.replace(vec![control]);
        world.app.says_yes.set(true);
        types(&world, words).await;
        assert_eq!(world.app.lines(), ["click 50 15"], "{words}");
        assert_eq!(!world.app.heard("confirm.request").is_empty(), is_asked, "{words}");
    }
}

/// Whoever names the button has spoken of the money.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_button_that_pays_counts_down_when_it_may_pay() {
    for (pays, asks) in [(false, "¿Hago el pago? Di «sí, paga»"), (true, "Hago el pago")] {
        let mut terms = an_app_that_tells("drive");
        terms["pays"] = pays.into();
        terms["capabilities"].as_array_mut().unwrap().push("countdown".into());
        let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
        world.app.shows.replace(vec![button("Pagar", 40)]);
        world.types("Pulsa Pagar", false).await;
        assert_eq!(world.waits(), Some((asks.into(), pays)));
        assert_eq!(world.app.lines(), [""; 0]);
        world.types("Sí, paga.", false).await;
        assert_eq!(world.app.lines(), ["click 50 15"], "{asks}");
    }
}

/// The menus may be in another language than their words, and the keys are the same in all.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_command_that_cannot_be_taken_back_waits_for_a_yes_too() {
    for (words, menu, is_asked) in [
        ("Pulsa Guardar", command("Ablage", "Sichern …", "cmd+s"), false),
        ("Drück auf Löschen", command("Edit", "Delete", ""), true),
        (
            "Pulsa Papierkorb",
            command("Ablage", "Papierkorb", "cmd+backspace"),
            true,
        ),
    ] {
        let world = World::with(an_app_with_menus(), ScriptedModel::new([""; 0]), judged_by_words());
        world.app.shows.replace(vec![button("Cancel", 0)]);
        world.app.menus.replace(vec![menu]);
        world.app.says_yes.set(true);
        types(&world, words).await;
        let lines = world.app.lines();
        assert!(lines.len() == 1 && lines[0].starts_with("choose "), "{words} {lines:?}");
        assert_eq!(!world.app.heard("confirm.request").is_empty(), is_asked, "{words}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn said_to_live_it_is_found_first_and_pressed_once_they_have_finished() {
    let world = World::with(an_app_that_tells("drive"), ScriptedModel::new([""; 0]), config());
    let desk = desk(&world, &world.session.live).await;
    world.app.shows.replace(vec![button("Save", 40)]);
    for words in ["next song", "Pulsa Cancelar.", "Can you press save?", "Dale."] {
        assert!(desk.named(words).await.is_none(), "{words}");
    }
    let save = desk.named("Pulsa Guardar.").await.unwrap();
    assert!(!save.is_harmless && save.acts && world.app.lines().is_empty());
    let came = save.run.await;
    assert!(matches!(came, Ordered::Done(_)), "{came:?}");
    assert_eq!(world.app.lines(), ["click 50 15"]);
    // A model that hears of it later does not press it again.
    world.app.shows.replace(vec![switch("Wi-Fi", 40, "1")]);
    let came = desk.named("Enciende el Wi-Fi.").await.unwrap().run.await;
    assert!(
        matches!(&came, Ordered::Done(what) if what.contains("already")),
        "{came:?}"
    );
    assert_eq!(world.app.lines().len(), 1);
    world.app.shows.replace(vec![button("Save", 40)]);
    // Something else came in its place meanwhile.
    let save = desk.named("Pulsa Guardar.").await.unwrap();
    world.app.shows.replace(vec![button("Delete", 40)]);
    let came = save.run.await;
    assert!(matches!(came, Ordered::Unknown { tried: None, .. }), "{came:?}");
    assert_eq!(world.app.lines().len(), 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn without_a_model_they_hear_that_there_is_none() {
    let config = Config {
        provider: "openai:x".into(),
        ..judged_by_words()
    };
    for (words, why) in [
        ("Pulsa Guardar", "no veo ningún botón que se llame así"),
        ("Apaga el wifi", "no veo ningún interruptor que se llame así"),
    ] {
        let world = World::with(an_app_that_tells("drive"), ScriptedModel::new([""; 0]), config.clone());
        world.app.shows.replace(vec![button("Cancel", 40)]);
        types(&world, words).await;
        let told = &world.app.values("error", "message")[0];
        assert!(told.contains(why), "{told}");
    }
}
