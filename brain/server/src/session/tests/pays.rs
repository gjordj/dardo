//! Money that waits: until they answer, or until what they would pay with is gone.

use super::*;

const HOUR: Duration = Duration::from_secs(3600);
pub(super) const PAYS: &str = "click 10 10\ndone \"pagado\"\n";
pub(super) const PAID: [&str; 2] = ["click 10 10", "done \"pagado\""];

/// In front of a button, in an app that can tell whether it is still there.
pub(super) fn till<R: Into<Reply>>(terms: Value, button: &str, replies: impl IntoIterator<Item = R>) -> World {
    let mut all = json!({"mode": "background", "capabilities": ["countdown", "cancel", "ax.at", "ax.kept"]});
    all.as_object_mut().unwrap().extend(terms.as_object().unwrap().clone());
    let world = World::with(all, ScriptedModel::new(replies), judged_by_words());
    shows(&world, button);
    world
}

pub(super) fn shows(world: &World, button: &str) {
    world.app.there.replace(Some(named("AXButton", button)));
}

fn asks(amount: &str) -> Option<(String, bool)> {
    Some((format!("¿Pago {amount}? Di «sí, paga»"), false))
}

/// They click on it, or the app has counted down.
pub(super) async fn clicks_yes(world: &World) {
    let asked = world.app.heard("confirm.request").pop().unwrap();
    let yes = json!({"confirm_id": asked["confirm_id"], "approved": true});
    world.say("confirm.reply", yes).await;
    sleep(Duration::from_secs(1)).await;
}

/// They were called to the door, and come back to it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn it_waits_for_as_long_as_they_need() {
    for (says, lines) in [(Some("Sí, paga."), &PAID[..]), (None, &PAID), (Some("cancela"), &[])] {
        let world = till(json!({}), "Pagar 41,20 €", [PAYS]);
        world.types("paga la factura", false).await;
        sleep(HOUR).await;
        assert_eq!((world.waits(), world.app.lines()), (asks("41,20 €"), vec![]));
        assert_eq!(world.app.heard("confirm.request").len(), 1, "once is enough");
        match says {
            Some(says) => world.types(says, false).await,
            None => clicks_yes(&world).await,
        }
        assert_eq!(world.waits(), None);
        assert_eq!(world.app.lines(), lines, "{says:?}");
        assert!(world.app.heard("error").is_empty());
    }
}

/// Its page has closed, or its app has ended. They read that when they come back.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_gone_is_paid_by_nobody() {
    for (words, told) in [
        (
            "paga la factura",
            "No he pagado nada: el pago ya no está en la pantalla.",
        ),
        (
            "pay the bill",
            "I paid nothing: the payment is no longer on the screen.",
        ),
    ] {
        let world = till(json!({}), "Pagar 41,20 €", [PAYS]);
        world.types(words, false).await;
        sleep(HOUR).await;
        assert!(world.waits().is_some());
        world.app.gone.set(true);
        world.app.there.take();
        sleep(Duration::from_secs(10)).await;
        assert_eq!((world.waits(), world.app.lines()), (None, vec![]));
        assert_eq!(world.app.values("error", "message"), [told]);
        assert_eq!(world.app.heard("error")[0]["tried"], json!([]), "it stays there");
        assert_eq!(world.states(), [ACTIVE, STOPPED]);
    }
}

/// The same when no model was needed.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_button_by_its_name_can_go_away_too() {
    let terms = json!({"mode": "drive", "capabilities": ["ax.query", "ax.at", "ax.kept"]});
    let world = till(terms, "Pagar", [""; 0]);
    let button = json!({"role": "AXButton", "title": "Pagar", "x": 40, "y": 10, "w": 20, "h": 10});
    world.app.shows.replace(vec![button]);
    world.types("Pulsa Pagar", false).await;
    sleep(HOUR).await;
    assert!(world.waits().is_some());
    world.app.gone.set(true);
    world.app.shows.take();
    world.app.there.take();
    sleep(Duration::from_secs(10)).await;
    assert_eq!((world.waits(), world.app.lines()), (None, vec![]));
    let told = "No he pagado nada: el pago ya no está en la pantalla.";
    assert_eq!(world.app.values("error", "message"), [told]);
    assert_eq!(world.app.heard("error")[0]["tried"], json!([]));
}

/// What they type is to be done now, and the model hears that the other one is left.
#[tokio::test(flavor = "local", start_paused = true)]
async fn something_else_that_they_ask_for_ends_it() {
    let world = till(json!({}), "Pagar 41,20 €", [PAYS, "done \"apagado\"\n"]);
    world.types("paga la factura", false).await;
    sleep(HOUR).await;
    assert!(world.waits().is_some());
    world.types("apaga el wifi", false).await;
    assert_eq!(
        (world.waits(), world.app.lines()),
        (None, vec!["done \"apagado\"".into()])
    );
    assert!(world.app.heard("error").is_empty());
}

/// Their bank is in front of it, where they looked for the number. Nothing of that is
/// pressed, and they are asked once more.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_behind_something_else_is_still_there() {
    let looks = Reply {
        before_first: Duration::from_secs(5),
        ..Reply::from(PAYS)
    };
    let world = till(json!({}), "Pagar 41,20 €", [PAYS.into(), looks]);
    world.types("paga la factura", false).await;
    shows(&world, "Saldo");
    sleep(HOUR).await;
    assert_eq!(world.waits(), asks("41,20 €"));
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(1)).await;
    assert_eq!((world.waits(), world.app.lines()), (None, vec![]));
    shows(&world, "Pagar 41,20 €");
    sleep(Duration::from_secs(9)).await;
    assert_eq!((world.waits(), world.app.lines()), (asks("41,20 €"), vec![]));
    world.types("sí, paga", false).await;
    assert_eq!(world.app.lines(), PAID);
    assert!(world.app.heard("error").is_empty());
}

/// It costs more by now, and nobody said yes to that. Also when it goes by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn another_amount_is_another_question() {
    for (pays, waits) in [(false, HOUR), (true, Duration::from_secs(3))] {
        let world = till(json!({ "pays": pays }), "Pagar 41,20 €", [PAYS]);
        world.types("paga la factura", false).await;
        shows(&world, "Pagar 43,20 €");
        sleep(waits).await;
        clicks_yes(&world).await;
        assert_eq!(world.app.lines(), [""; 0], "{pays}");
        let asked = world.app.values("confirm.request", "summary");
        let (first, second) = match pays {
            false => ("¿Pago 41,20 €? Di «sí, paga»", "¿Pago 43,20 €? Di «sí, paga»"),
            true => ("Pago 41,20 €", "Pago 43,20 €"),
        };
        assert_eq!(asked, [first, second]);
        assert!(world.waits().is_some());
        clicks_yes(&world).await;
        assert_eq!(world.app.lines(), PAID, "{pays}");
    }
}

/// The page takes its time, and the model wants to press it again. It looks first, and then
/// they are asked, also when they let it pay by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_pays_twice_because_a_page_is_slow() {
    let presses = "click 10 10\n";
    for pays in [false, true] {
        let replies = [presses, presses, presses, "done \"pagado\"\n"];
        let world = till(json!({ "pays": pays }), "Pagar 41,20 €", replies);
        world.types("paga la factura", false).await;
        assert_eq!(world.waits().unwrap().1, pays);
        clicks_yes(&world).await;
        sleep(HOUR).await;
        assert_eq!(world.app.lines(), ["click 10 10"], "{pays}");
        let asks = "Ya he pulsado «Pagar 41,20 €» y no sé si se ha pagado. ¿Pago 41,20 €? Di «sí, paga»";
        assert_eq!(world.waits(), Some((asks.into(), false)), "{pays}");
        // It was paid, and the page says so now.
        world.app.gone.set(true);
        world.app.there.take();
        sleep(Duration::from_secs(20)).await;
        assert_eq!(world.app.lines(), PAID, "{pays}");
        assert!(world.app.heard("error").is_empty(), "nobody says that nothing was paid");
    }
}

pub(super) fn at(title: &str, y: i64) -> Value {
    json!({"role": "AXButton", "title": title, "x": 0, "y": y, "w": 100, "h": 20})
}

/// "Buy now" was the way to the next page. Where it is there still, or the page says "Try again", nobody can tell.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_next_step_of_a_purchase_goes_as_the_first_one_did() {
    let pressed = "Ya he pulsado «Comprar ya» y no sé si se ha pagado.";
    let [orders, tries] =
        ["¿Hago el pedido?", "¿Pulso «Reintentar»?"].map(|it| format!("{pressed} {it} Di «sí, paga»"));
    for (page, question) in [
        (vec![at("Realizar pedido", 0)], ("Hago el pedido", true)),
        (vec![at("Comprar ya", 40), at("Realizar pedido", 0)], (&*orders, false)),
        (vec![at("Reintentar", 0)], (&tries, false)),
    ] {
        let looks = Reply {
            before_first: Duration::from_secs(5),
            ..Reply::from(PAYS)
        };
        let terms = json!({"pays": true, "capabilities": ["countdown", "cancel", "ax.query", "ax.at", "ax.kept"]});
        let world = till(terms, "", ["click 10 10\n".into(), looks]);
        world.app.shows.replace(vec![at("Comprar ya", 0)]);
        world.types("compra el café", false).await;
        clicks_yes(&world).await;
        world.app.shows.replace(page);
        sleep(Duration::from_secs(9)).await;
        assert_eq!(world.waits(), Some((question.0.to_owned(), question.1)));
        clicks_yes(&world).await;
        assert_eq!(world.app.lines(), ["click 10 10", PAID[0], PAID[1]]);
    }
}

pub(super) fn slowly(lines: &str) -> Reply {
    Reply {
        before_first: Duration::from_secs(5),
        ..Reply::from(lines)
    }
}

/// Something that pays nothing is clicked on first: a question about cookies, the way back to the shop.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_pressed_to_pay_is_known_after_any_other_click() {
    let press = "click 10 10\n";
    let terms = json!({"pays": true, "capabilities": ["countdown", "cancel", "ax.query", "ax.at", "ax.kept"]});
    for (first, between, then, asks) in [
        (
            "Pagar 18,40 €",
            "Cerrar",
            vec![at("Reintentar", 0)],
            "Ya he pulsado «Pagar 18,40 €» y no sé si se ha pagado. ¿Pulso «Reintentar»? Di «sí, paga»",
        ),
        (
            "Pagar con PayPal",
            "Volver a la tienda",
            vec![at("Pagar con PayPal", 40), at("Pagar con tarjeta", 0)],
            "Ya he pulsado «Pagar con PayPal» y no sé si se ha pagado. ¿Pulso «Pagar con tarjeta»? Di «sí, paga»",
        ),
    ] {
        let replies = [press.into(), slowly(press), slowly(PAYS)];
        let world = till(terms.clone(), "", replies);
        world.app.shows.replace(vec![at(first, 0)]);
        world.types("compra el café", false).await;
        assert!(world.waits().unwrap().1, "{first}");
        clicks_yes(&world).await;
        world.app.shows.replace(vec![at(between, 0)]);
        sleep(Duration::from_secs(7)).await;
        assert_eq!(world.app.lines(), ["click 10 10"; 2], "nobody asks before that one");
        world.app.shows.replace(then);
        sleep(HOUR).await;
        assert_eq!(world.waits(), Some((asks.into(), false)));
        assert_eq!(world.app.lines(), ["click 10 10"; 2]);
    }
}

/// The page falls back to the basket and says nothing, and the model leaves it and comes back. That was no step on the way,
/// so it goes by itself no more.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_lies_between_does_not_make_it_forget_a_payment() {
    let shows = |title: &str| vec![at(title, 0)];
    let press = "click 10 10\n";
    let terms = json!({"pays": true, "capabilities": ["countdown", "cancel", "ax.query", "ax.at", "ax.kept"]});
    let replies = [
        press.into(),
        slowly(press),
        slowly(press),
        slowly(press),
        slowly("done \"pagado\"\n"),
    ];
    let world = till(terms, "", replies);
    world.app.shows.replace(shows("Pagar 18,40 €"));
    world.types("compra el café", false).await;
    assert_eq!(world.waits(), Some(("Pago 18,40 €".into(), true)));
    clicks_yes(&world).await;
    world.app.shows.replace(shows("Volver a la tienda"));
    sleep(Duration::from_secs(7)).await;
    assert_eq!(world.app.lines(), ["click 10 10"; 2], "nobody asks before that one");
    // By now there are two bags in the basket.
    world.app.shows.replace(shows("Pagar 36,80 €"));
    sleep(HOUR).await;
    let asks = "Ya he pulsado «Pagar 18,40 €» y no sé si se ha pagado. ¿Pago 36,80 €? Di «sí, paga»";
    assert_eq!(world.waits(), Some((asks.into(), false)));
    assert_eq!(world.app.lines(), ["click 10 10"; 2]);
}

/// The app says that it was not pressed.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_not_pressed_is_no_first_payment() {
    let world = till(json!({"pays": true}), "Pagar 41,20 €", ["click 10 10\n", PAYS]);
    world.app.fails.borrow_mut().push_back("stale_target");
    world.types("paga la factura", false).await;
    clicks_yes(&world).await;
    sleep(Duration::from_secs(2)).await;
    assert_eq!(world.waits(), Some(("Pago 41,20 €".into(), true)));
    clicks_yes(&world).await;
    assert_eq!(world.app.lines(), ["click 10 10", PAID[0], PAID[1]]);
}

/// It says how long the seats are kept, and that is no other price.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_clock_that_runs_changes_nothing() {
    let world = till(json!({}), "Pagar 41,20 € (4:59)", [PAYS]);
    world.types("paga la factura", false).await;
    shows(&world, "Pagar 41,20 € (0:12)");
    sleep(HOUR).await;
    world.types("sí, paga", false).await;
    assert_eq!(world.app.lines(), PAID);
    assert_eq!(world.app.heard("confirm.request").len(), 1);
}

/// What costs nothing is a no by then, and nobody follows it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn every_other_question_has_its_time() {
    let world = till(json!({}), "Eliminar", [PAYS]);
    world.types("ordena los correos", false).await;
    assert!(world.waits().is_some());
    sleep(Duration::from_secs(120)).await;
    assert_eq!((world.waits(), world.app.lines()), (None, vec![]));
    let asked = world.app.heard("ax.query");
    assert!(asked.iter().all(|query| query.get("keeps").is_none()), "{asked:?}");
}
