//! "Press Save": a control by its name, from the words to the click.

use dardo_data::By;
use dardo_live::Ordered;
use dardo_protocol::Origin;

use super::*;
use crate::session::live::testing::{config, desk};
use crate::session::planning::{Started, Wanted};
use crate::session::trace::Came;

fn an_app_that_tells(mode: &str) -> Value {
    json!({"mode": mode, "capabilities": ["ax.query", "ax.at"]})
}

fn button(title: &str, x: i64) -> Value {
    json!({"role": "AXButton", "title": title, "x": x, "y": 10, "w": 20, "h": 10})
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
async fn what_the_name_does_not_tell_is_for_the_model() {
    let over_it = json!({"role": "AXGroup", "label": "Tip of the day", "x": 0, "y": 0, "w": 128, "h": 96});
    for (words, shows) in [
        ("click Save", vec![button("Save As…", 0), button("Cancel", 40)]),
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
async fn nobody_waits_long_for_an_app_that_does_not_tell() {
    let (world, model) = World::planning(an_app_that_tells("drive"), ["done \"looked\"\n"]);
    world.app.shows.replace(vec![button("Save", 40)]);
    world.app.tells_in.set(Duration::from_millis(900));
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

/// As when the model writes that line.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_cannot_be_taken_back_waits_for_a_yes() {
    for (words, title, is_asked) in [
        ("Pulsa Guardar", "Save", false),
        ("Drück auf Löschen", "Delete", true),
        ("Drück auf Kaufen", "Comprar", true),
        ("Pulsa Comprar", "Jetzt kaufen", true),
        ("Pulsa Pagar", "Pagar", true),
    ] {
        let world = World::with(
            an_app_that_tells("drive"),
            ScriptedModel::new([""; 0]),
            judged_by_words(),
        );
        world.app.shows.replace(vec![button(title, 40)]);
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
    let world = World::with(an_app_that_tells("drive"), ScriptedModel::new([""; 0]), config);
    world.app.shows.replace(vec![button("Cancel", 40)]);
    types(&world, "Pulsa Guardar").await;
    let told = &world.app.values("error", "message")[0];
    assert!(told.contains("no veo ningún botón que se llame así"), "{told}");
}
