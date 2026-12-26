//! What was pressed to pay and may be paid already is known to whoever carries out the next request: a task, an order by
//! the name of a button, another program, and where they talk.

mod talks;

use dardo_gate::AskedFor;
use dardo_protocol::Origin;

use super::pays::{at, clicks_yes, shows, slowly};
use super::*;
use crate::session::live::testing::config;

const PRESSES: &str = "click 10 10\n";
const DONE: &str = "done \"hecho\"\n";
/// As Claude says it.
const SAYS_DONE: &str = "DONE Hecho.";
const FIRST: &str = "Pagar 41,20 €";
/// The app on a Mac always says what its window shows.
const LISTS: [&str; 5] = ["countdown", "cancel", "ax.query", "ax.at", "ax.kept"];
/// Another one may not.
const CANNOT_LIST: [&str; 4] = ["countdown", "cancel", "ax.at", "ax.kept"];

/// In front of the first button. What they type or hand over is done by a model that plays this. In Drive that is Claude.
fn shop<R: Into<Reply>>(terms: Value, replies: impl IntoIterator<Item = R>) -> (World, Rc<ScriptedModel>) {
    let mut all = json!({"mode": "background", "capabilities": LISTS});
    all.as_object_mut().unwrap().extend(terms.as_object().unwrap().clone());
    let by_words = Config {
        decider: "local".into(),
        risk_threshold: Config::default().risk_threshold,
        ..config()
    };
    let model = ScriptedModel::new(replies);
    let world = World::with(all, model.clone(), by_words);
    let is_claude = world.place.terms.mode() == Mode::Drive;
    world.services.kept.replace(is_claude.then(|| model.clone()));
    shows(&world, FIRST);
    (world, model)
}

/// They type it and say yes, and the page does not say what came of it.
async fn pays_the_bill(world: &World) {
    world.types("paga la factura", false).await;
    clicks_yes(world).await;
    sleep(Duration::from_secs(5)).await;
    assert_eq!((clicks(world), world.place.floor.is_busy()), (1, false));
}

/// They say no to the card.
async fn says_no(world: &World) {
    let asked = world.app.heard("confirm.request").pop().unwrap();
    let no = json!({"confirm_id": asked["confirm_id"], "approved": false});
    world.say("confirm.reply", no).await;
}

/// How often something was pressed.
fn clicks(world: &World) -> usize {
    let lines = world.app.lines();
    lines.iter().filter(|line| line.starts_with("click ")).count()
}

/// The card that says that this was pressed before, and waits for "sí, paga".
fn waits_after(pressed: &str, asks: &str) -> Option<(String, bool)> {
    let first = format!("Ya he pulsado «{pressed}» y no sé si se ha pagado.");
    Some((format!("{first} {asks} Di «sí, paga»"), false))
}

fn another_try() -> Option<(String, bool)> {
    waits_after(FIRST, "¿Pulso «Reintentar»?")
}

/// "Reintentar" says no word of money, and it can pay the bill a second time.
#[tokio::test(flavor = "local", start_paused = true)]
async fn another_try_that_they_type_waits() {
    for (mode, done) in [("background", DONE), ("drive", SAYS_DONE)] {
        for pays in [false, true] {
            let (world, _) = shop(json!({"mode": mode, "pays": pays}), [PRESSES, done, PRESSES]);
            pays_the_bill(&world).await;
            shows(&world, "Reintentar");
            world.types("reinténtalo", false).await;
            assert_eq!(world.waits(), another_try(), "{mode}, {pays}");
            assert_eq!(clicks(&world), 1);
        }
    }
}

/// Its button can stand alone on a page of its own, and the first one was no step on the way to that. Where it is called as
/// the first one was, the model hears once that it has to look at the page.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_next_bill_does_not_go_by_itself() {
    for (words, next, asks, looks_first) in [
        ("paga las que faltan", "Pagar 30,00 €", "¿Pago 30,00 €?", true),
        ("paga las que faltan", "Pagar el gas", "¿Pulso «Pagar el gas»?", false),
        ("paga otra vez la factura", "Pagar ahora", "¿Hago el pago?", false),
    ] {
        for can in [&LISTS[..], &CANNOT_LIST] {
            let terms = json!({"pays": true, "capabilities": can});
            let (world, model) = shop(terms, [PRESSES, DONE, PRESSES, PRESSES]);
            pays_the_bill(&world).await;
            shows(&world, next);
            world.types(words, false).await;
            sleep(Duration::from_secs(5)).await;
            assert_eq!(world.waits(), waits_after(FIRST, asks), "{next}, {can:?}");
            let told = model.prompt(model.turns() - 1);
            assert_eq!(told.contains("it may be paid"), looks_first, "{told}");
            assert_eq!(clicks(&world), 1);
        }
    }
}

/// "Buy now" leads to "Place order", also when they only say yes in between. That alone lets no money go, and nobody says
/// that something may be paid.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_goes_on_with_the_same_request() {
    let replies = [PRESSES, "say \"¿Confirmo el pedido?\"\n", PRESSES];
    let (world, _) = shop(json!({"pays": true}), replies);
    pays_the_bill(&world).await;
    shows(&world, "Realizar pedido");
    world.types("sí", false).await;
    let waits = Some(("¿Hago el pedido? Di «sí, paga»".to_owned(), false));
    assert_eq!(world.waits(), waits);
}

/// The page went on to the next step, and they did not let that go. So the first one is all that was pressed, and in the next
/// request nobody knows what came of it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_step_on_the_way_to_nothing_may_be_paid() {
    let replies = [PRESSES.into(), slowly(PRESSES), PRESSES.into()];
    let (world, _) = shop(json!({"pays": true}), replies);
    world.types("paga la factura", false).await;
    clicks_yes(&world).await;
    shows(&world, "Pagar ahora");
    sleep(Duration::from_secs(9)).await;
    assert_eq!(world.waits(), Some(("Hago el pago".into(), true)));
    says_no(&world).await;
    world.place.floor.is_free().await;
    shows(&world, "Pagar el gas");
    world.types("paga las que faltan", false).await;
    let asks = waits_after(FIRST, "¿Pulso «Pagar el gas»?");
    assert_eq!((world.waits(), clicks(&world)), (asks, 1));
}

/// The page is slow, and they type something else. The first request goes on after that, or whoever does the new one takes
/// it along.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_request_that_made_room_goes_on_with_what_it_knows() {
    for mode in ["background", "drive"] {
        for (words, button, asks) in [
            ("siguiente pestaña", "Reintentar", "¿Pulso «Reintentar»?"),
            ("mira si ha llegado el correo", FIRST, "¿Pago 41,20 €?"),
            ("paga el gas", "Pagar el gas", "¿Pulso «Pagar el gas»?"),
        ] {
            let replies = [PRESSES.into(), endless(), PRESSES.into(), PRESSES.into()];
            let (world, _) = shop(json!({"mode": mode, "pays": true}), replies);
            world.types("paga la factura", false).await;
            clicks_yes(&world).await;
            // The model looks at the page by then, and does not get there.
            sleep(Duration::from_secs(5)).await;
            shows(&world, button);
            world.types(words, false).await;
            sleep(Duration::from_secs(5)).await;
            assert_eq!(world.waits(), waits_after(FIRST, asks), "{mode}, {words}");
            assert_eq!(clicks(&world), 1);
        }
    }
}

/// No model writes that line, so nobody looks at the page first, and they are asked each time.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_button_by_its_name_waits_as_well() {
    let replies = [PRESSES, DONE, "done \"ya está pagado\"\n"];
    let (world, model) = shop(json!({"pays": true}), replies);
    pays_the_bill(&world).await;
    world.app.shows.replace(vec![at("Reintentar", 0)]);
    let turns = model.turns();
    for before in [FIRST, "Reintentar"] {
        world.types("pulsa Reintentar", false).await;
        assert_eq!(world.waits(), waits_after(before, "¿Pulso «Reintentar»?"));
        clicks_yes(&world).await;
    }
    assert_eq!((clicks(&world), model.turns()), (3, turns));
    // While it waits once more the page goes on by itself. Now somebody has to look what it says.
    world.types("pulsa Reintentar", false).await;
    world.app.gone.set(true);
    world.app.shows.take();
    world.app.there.take();
    sleep(Duration::from_secs(10)).await;
    assert_eq!((world.waits(), clicks(&world), model.turns()), (None, 3, turns + 1));
    let told = model.prompt(turns);
    assert!(told.contains("look at the page whether that was paid"), "{told}");
    assert_eq!(world.app.values("error", "message"), [""; 0]);
}

/// The same with no model there that could look.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_read_that_nobody_knows_when_nobody_can_look() {
    let nobody = Config {
        provider: "openai:x".into(),
        ..judged_by_words()
    };
    let terms = json!({"mode": "background", "capabilities": LISTS});
    let world = World::with(terms, ScriptedModel::new([""; 0]), nobody);
    for title in ["Pagar", "Reintentar"] {
        world.app.shows.replace(vec![at(title, 0)]);
        world.types(&format!("pulsa {title}"), false).await;
        assert!(world.waits().is_some(), "{title}");
        if title == "Pagar" {
            clicks_yes(&world).await;
        }
    }
    world.app.gone.set(true);
    world.app.shows.take();
    world.app.there.take();
    sleep(Duration::from_secs(10)).await;
    assert_eq!(world.app.values("error", "message"), ["No sé si se ha pagado."]);
    assert_eq!(clicks(&world), 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_page_said_is_known_to_the_next_request() {
    let can = ["payments", "countdown", "cancel", "ax.query", "ax.at", "ax.kept"];
    for (came, words, button, asks) in [
        ("paid", "reinténtalo", "Reintentar", None),
        (
            "paid",
            "paga las que faltan",
            "Pagar 30,00 €",
            Some(("Pago 30,00 €", true)),
        ),
        (
            "not paid \"sin saldo\"",
            "reinténtalo",
            "Reintentar",
            Some(("¿Pulso «Reintentar»? Di «sí, paga»", false)),
        ),
    ] {
        let looks = format!("{came}\n{SAYS_DONE}");
        let terms = json!({"mode": "drive", "pays": true, "capabilities": can});
        let (world, _) = shop(terms, [PRESSES, looks.as_str(), PRESSES, SAYS_DONE]);
        pays_the_bill(&world).await;
        shows(&world, button);
        world.types(words, false).await;
        let asks = asks.map(|(says, by_itself)| (says.to_owned(), by_itself));
        assert_eq!(clicks(&world), if asks.is_none() { 2 } else { 1 }, "{came}, {button}");
        assert_eq!(world.waits(), asks, "{came}, {button}");
    }
}

/// They read their mail, and the picture there did not load. That is no payment, unless they only had something read to them
/// since.
#[tokio::test(flavor = "local", start_paused = true)]
async fn something_else_ends_it_once_it_is_done() {
    for (between, asks) in [
        ("click 20 20\ndone \"abierto\"\n", None),
        ("say \"Hay dos.\"\ndone \"leído\"\n", another_try()),
        ("scroll 10 10 0 300\ndone \"leído\"\n", another_try()),
    ] {
        let (world, _) = shop(json!({"pays": true}), [PRESSES, DONE, between, PRESSES, DONE]);
        pays_the_bill(&world).await;
        shows(&world, "Recibidos");
        world.types("lee mi correo", false).await;
        sleep(Duration::from_secs(5)).await;
        shows(&world, "Reintentar");
        world.types("descarga la foto", false).await;
        assert_eq!(world.waits(), asks, "{between}");
        assert_eq!(
            world.app.heard("confirm.request").len(),
            1 + usize::from(asks.is_some())
        );
    }
}

/// Only their own words say that they want something else. What it wants to pay itself is another bill, too.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_another_program_asks_for_ends_nothing() {
    for (button, is_asked) in [("Documentos", false), ("Pagar el gas", true)] {
        let replies = [PRESSES, DONE, "click 20 20\ndone \"abierto\"\n", PRESSES];
        let (world, _) = shop(json!({"pays": true}), replies);
        pays_the_bill(&world).await;
        shows(&world, button);
        let by_a_program = Wanted {
            asked: Some(AskedFor::by_a_program("Claude Code")),
            ..Wanted::new("see what is left to do there", Origin::Model)
        };
        let started = world.session.planning.start(by_a_program).unwrap();
        sleep(Duration::from_secs(5)).await;
        assert_eq!(world.waits().is_some(), is_asked, "{button}");
        if is_asked {
            says_no(&world).await;
        }
        started.work.await.unwrap();
        shows(&world, "Pagar el agua");
        world.types("paga las que faltan", false).await;
        let asks = waits_after(FIRST, "¿Pulso «Pagar el agua»?");
        assert_eq!(world.waits(), asks, "{button}");
    }
}

/// They click on it in the list of what they have asked for. It was done, or it was stopped in the middle for something else.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_task_that_runs_once_more_knows_what_was_pressed_for_it() {
    let (world, _) = shop(json!({"pays": true}), [PRESSES, DONE, PRESSES]);
    pays_the_bill(&world).await;
    shows(&world, "Reintentar");
    world.say("task.activate", json!({"task_id": world.task()})).await;
    sleep(Duration::from_secs(5)).await;
    assert_eq!((world.waits(), clicks(&world)), (another_try(), 1));

    let replies = [PRESSES.into(), endless(), DONE.into(), PRESSES.into(), PRESSES.into()];
    let (world, _) = shop(json!({"pays": true}), replies);
    world.types("paga la factura", false).await;
    clicks_yes(&world).await;
    sleep(Duration::from_secs(5)).await;
    let task = world.task();
    world.types("apaga el wifi", false).await;
    sleep(Duration::from_secs(5)).await;
    world.say("task.activate", json!({"task_id": task})).await;
    sleep(Duration::from_secs(5)).await;
    assert_eq!(world.waits(), waits_after(FIRST, "¿Pago 41,20 €?"));
    assert_eq!(clicks(&world), 1);
}

/// It was done, and a moment later the page asks something. Another mind goes on with that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_goes_on_with_what_an_app_asks_knows_it() {
    let (world, model) = shop(json!({"mode": "drive"}), [PRESSES, SAYS_DONE, PRESSES]);
    world.types("paga la factura", false).await;
    clicks_yes(&world).await;
    world.place.floor.is_free().await;
    assert_eq!(model.turns(), 2, "it has said that it is done");
    shows(&world, "Reintentar");
    let mut asks = state(Some(true));
    asks["app_asks"] = json!("¿Lo intento otra vez?");
    world.say("client.state", asks).await;
    sleep(Duration::from_secs(5)).await;
    assert_eq!((world.waits(), clicks(&world)), (another_try(), 1));
}
