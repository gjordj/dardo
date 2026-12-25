//! What came of a payment, for an app that shows it: once for each, and never that it is
//! paid because a click went well.

use super::pays::shows;
use super::*;

const PRESSES: &str = "click 10 10";
const GONE: &str = "El pago ya no está en la pantalla.";
const UNCLEAR: &str = "unknown: No sé si se ha pagado.";
const TELLS: &str = "[Dardo note] That pays.";

/// Claude does what they ask for.
fn with_claude<R: Into<Reply>>(terms: Value, replies: impl IntoIterator<Item = R>) -> (World, Rc<ScriptedModel>) {
    let mut all = json!({"mode": "drive", "capabilities": ["payments", "countdown", "cancel", "ax.at", "ax.kept"]});
    all.as_object_mut().unwrap().extend(terms.as_object().unwrap().clone());
    let world = World::with(all, ScriptedModel::new([""; 0]), judged_by_words());
    let model = ScriptedModel::new(replies);
    world.services.kept.replace(Some(model.clone()));
    (world, model)
}

/// They have asked it to pay, in front of the button for it.
async fn at_the_shop<R: Into<Reply>>(terms: Value, replies: impl IntoIterator<Item = R>) -> (World, Rc<ScriptedModel>) {
    let (world, model) = with_claude(terms, replies);
    shows(&world, "Pagar 41,20 €");
    world.types("paga la factura", false).await;
    (world, model)
}

/// In front of the same button behind the windows, where another model does it.
fn behind<R: Into<Reply>>(replies: impl IntoIterator<Item = R>) -> World {
    let shows = json!({"capabilities": ["payments", "countdown", "cancel", "ax.at", "ax.kept"]});
    pays::till(shows, "Pagar 41,20 €", replies)
}

/// What the app heard of the money that it had just asked for, in order.
fn payments(world: &World) -> Vec<String> {
    let (mut asked, mut heard) = (Value::Null, vec![]);
    for (kind, data) in world.app.events() {
        let ended = data["ended"].as_str().unwrap_or_default();
        heard.push(match (&*kind, data["why"].as_str()) {
            ("confirm.request", _) => {
                asked = data["confirm_id"].clone();
                continue;
            }
            ("payment.began", _) => "let go".to_owned(),
            ("payment.ended", None) => ended.to_owned(),
            ("payment.ended", Some(why)) => format!("{ended}: {why}"),
            _ => continue,
        });
        assert_eq!(data["confirm_id"], asked);
    }
    heard
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_page_says_whether_it_is_paid() {
    let declined = "not paid \"la tarjeta no tiene saldo\"";
    for (replies, came, said) in [
        (
            &[PRESSES, "paid\nDONE Llega el martes."][..],
            "paid",
            &["Llega el martes."][..],
        ),
        // They read that on the card.
        (
            &[PRESSES, declined, "SILENT"],
            "not paid: La tarjeta no tiene saldo",
            &[],
        ),
        // The page says neither of them, and the model tells them what it says.
        (
            &[PRESSES, "DONE El banco te pide un código."],
            "unknown",
            &["El banco te pide un código."],
        ),
        (&[PRESSES, "SILENT"], UNCLEAR, &[]),
        // Nobody has looked yet, and then somebody has.
        (
            &["click 10 10\npaid\nDONE Pagado.", "paid\nDONE Llega el martes."],
            "paid",
            &["Llega el martes."],
        ),
        (
            &["click 10 10\nDONE Pagado.", "DONE Lo he pulsado."],
            "unknown",
            &["Lo he pulsado."],
        ),
    ] {
        let (world, model) = at_the_shop(json!({}), replies.iter().copied()).await;
        assert_eq!(
            world.app.heard("confirm.request")[0]["payment"],
            json!({"amount": "41,20 €"})
        );
        world.types("sí, paga", false).await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(payments(&world), ["let go", came], "{replies:?}");
        let events = world.app.events();
        let after = |kind: &str| {
            events
                .iter()
                .filter(|it| it.0.starts_with("payment."))
                .position(|it| it.0 == kind)
        };
        assert_eq!((after("payment.seen"), after("payment.ended")), (Some(1), Some(2)));
        assert_eq!(world.app.values("say", "text"), said, "{replies:?}");
        assert_eq!(world.app.lines(), [PRESSES]);
        assert!(model.prompt(1).contains(TELLS), "{}", model.prompt(1));
    }
}

/// They read on the card what they would read of any failure, and only there.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_ends_before_it_is_let_go_pays_nothing() {
    let gone = format!("not paid: {GONE}");
    for (says, came) in [
        (Some("cancela"), "not paid"),
        (Some("apaga el wifi"), "not paid"),
        (None, &gone),
    ] {
        let (world, _) = at_the_shop(json!({}), [PRESSES, "DONE"]).await;
        assert!(world.waits().is_some());
        match says {
            Some(says) => world.types(says, false).await,
            None => {
                world.app.gone.set(true);
                world.app.there.take();
                sleep(Duration::from_secs(10)).await;
            }
        }
        assert_eq!((world.waits(), world.app.lines()), (None, vec![]), "{came}");
        assert_eq!(payments(&world), [came]);
        assert!(world.app.heard("error").is_empty(), "{came}");
    }
}

/// The app looks once more, too, and something else is there.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_app_did_not_press_is_not_paid() {
    let (world, model) = at_the_shop(json!({}), [PRESSES, "DONE No está."]).await;
    world.app.fails.borrow_mut().push_back("stale_target");
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(payments(&world), ["let go", "not paid: No he pulsado el botón."]);
    assert!(!model.prompt(1).contains(TELLS), "{}", model.prompt(1));
}

/// Whether it was pressed is not known then, and the page can still say so.
#[tokio::test(flavor = "local", start_paused = true)]
async fn an_app_that_does_not_answer_says_nothing_of_the_money() {
    let (world, model) = at_the_shop(json!({}), [PRESSES, "paid\nDONE"]).await;
    world.app.fails.borrow_mut().push_back("no answer");
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(payments(&world), ["let go", "paid"], "{}", model.prompt(1));
}

/// It costs more by now, so what they said yes to is over. Also when it goes by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn each_price_has_its_own_end() {
    for pays in [false, true] {
        let (world, _) = at_the_shop(json!({ "pays": pays }), [PRESSES, "paid\nDONE"]).await;
        shows(&world, "Pagar 43,20 €");
        pays::clicks_yes(&world).await;
        assert_eq!(payments(&world), ["let go", "not paid"]);
        assert!(world.app.heard("payment.seen").is_empty());
        let asked = world.app.heard("confirm.request");
        assert_eq!(
            asked[1]["payment"],
            json!({"amount": "43,20 €", "what": "Antes 41,20 €"})
        );
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(payments(&world), ["let go", "not paid", "let go", "paid"]);
    }
}

/// The button says only "Pagar", and they put one more in while it asked.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_sum_and_the_shop_can_stand_elsewhere_in_the_window() {
    let lists = json!({"capabilities": ["payments", "countdown", "cancel", "ax.query", "ax.at", "ax.kept"]});
    let (world, _) = with_claude(lists, [PRESSES, "paid\nDONE"]);
    let page = |sum: &str| {
        let text =
            |words: &str, x: i64| json!({"role": "AXStaticText", "value": words, "x": x, "y": 60, "w": 40, "h": 10});
        let (total, sum, tab) = (text("Total", 0), text(sum, 80), text("Tostado | Pago", 0));
        let address = json!({"role": "AXTextField", "title": "Address and search bar", "value": "tostado.example/pago",
            "x": 0, "y": 80, "w": 40, "h": 10});
        vec![address, tab, named("AXButton", "Pagar"), total, sum]
    };
    world.app.shows.replace(page("18,40 €"));
    world.types("paga la factura", false).await;
    world.app.shows.replace(page("22,40 €"));
    for (sum, payment) in [
        ("18,40 €", json!({"amount": "18,40 €", "to": "Tostado"})),
        (
            "22,40 €",
            json!({"amount": "22,40 €", "to": "Tostado", "what": "Antes 18,40 €"}),
        ),
    ] {
        assert_eq!(world.app.lines(), [""; 0]);
        let asked = world.app.heard("confirm.request").pop().unwrap();
        assert_eq!(asked["payment"], payment);
        assert_eq!(asked["summary"], format!("¿Pago {sum} a «Tostado»? Di «sí, paga»"));
        pays::clicks_yes(&world).await;
    }
    sleep(Duration::from_secs(20)).await;
    assert_eq!(world.app.lines(), [PRESSES]);
    assert_eq!(payments(&world), ["let go", "not paid", "let go", "paid"]);
}

/// The bank wants another yes on its own page. In between nobody says that they can't tell.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_next_question_says_what_is_known_of_the_payment_before() {
    let (world, _) = at_the_shop(json!({}), [PRESSES, "click 20 20", "paid\nDONE Llega el martes."]).await;
    world.types("sí, paga", false).await;
    shows(&world, "Confirmar pago");
    sleep(Duration::from_secs(5)).await;
    let asked = world.app.heard("confirm.request").pop().unwrap();
    let says = "Ya he pulsado «Pagar 41,20 €» y no sé si se ha pagado. ¿Hago el pago? Di «sí, paga»";
    assert_eq!((&asked["summary"], &asked["payment"]), (&json!(says), &json!({})));
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(payments(&world), ["let go", "unknown", "let go", "paid"]);
}

/// The page is slow, and the model goes to press it again. It looks first, and then they are
/// asked, whatever goes by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_goes_away_after_the_first_press_can_be_paid() {
    for pays in [false, true] {
        let replies = [PRESSES, PRESSES, PRESSES, "DONE Llega el martes."];
        let (world, model) = at_the_shop(json!({ "pays": pays }), replies).await;
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(5)).await;
        assert!(model.prompt(2).contains("it may be paid"), "{}", model.prompt(2));
        let asked = world.app.heard("confirm.request");
        let alone: Vec<bool> = asked.iter().map(|asked| asked["by_itself"] == true).collect();
        assert_eq!(alone, [pays, false]);
        world.app.gone.set(true);
        world.app.there.take();
        sleep(Duration::from_secs(20)).await;
        assert_eq!(world.app.lines(), [PRESSES]);
        assert_eq!(payments(&world), ["let go", "unknown", "unknown"]);
        assert_eq!(world.app.values("error", "message"), [""; 0]);
    }
}

/// "Paga las dos facturas": what comes next is a first one again. When the card was declined it is
/// another try, and that waits for them. Nobody says there that it may be paid.
#[tokio::test(flavor = "local", start_paused = true)]
async fn once_the_page_has_answered_only_what_was_paid_is_behind_them() {
    for (came, ended, goes) in [
        ("paid", "paid", true),
        ("not paid \"sin saldo\"", "not paid: Sin saldo", false),
    ] {
        let next = format!("{came}\n{PRESSES}");
        let (world, _) = at_the_shop(json!({"pays": true}), [PRESSES, next.as_str(), "paid\nDONE"]).await;
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(20)).await;
        let asked = world.app.heard("confirm.request");
        assert_eq!(
            (&asked[0]["by_itself"], &asked[1]["by_itself"] == true),
            (&json!(true), goes),
            "{came}"
        );
        assert_eq!(asked[1]["payment"], json!({"amount": "41,20 €"}));
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(payments(&world), ["let go", ended, "let go", "paid"]);
    }
}

/// The card was declined for the first bill, and they said yes to the other try. That one is paid, and the next bill goes
/// as the first one did.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_bill_that_is_paid_in_the_end_makes_no_other_wait() {
    let [again, next] = ["not paid \"sin saldo\"", "paid"].map(|came| format!("{came}\n{PRESSES}"));
    let replies = [PRESSES, again.as_str(), next.as_str(), "paid\nDONE"];
    let (world, _) = at_the_shop(json!({"pays": true}), replies).await;
    for _ in 0..3 {
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(20)).await;
    }
    let asked = world.app.heard("confirm.request");
    let alone: Vec<bool> = asked.iter().map(|asked| asked["by_itself"] == true).collect();
    assert_eq!(alone, [true, false, true]);
    assert_eq!(
        payments(&world),
        ["let go", "not paid: Sin saldo", "let go", "paid", "let go", "paid"]
    );
}

/// They said yes to the other try, and nobody knows what came of it. The page falls back to where it began.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_tried_again_waits_for_them_where_it_began() {
    let again = format!("not paid \"sin saldo\"\n{PRESSES}");
    let replies = [
        PRESSES.into(),
        pays::slowly(&again),
        pays::slowly(PRESSES),
        "DONE".into(),
    ];
    let can = ["payments", "countdown", "cancel", "ax.query", "ax.at", "ax.kept"];
    let (world, _) = with_claude(json!({"pays": true, "capabilities": can}), replies);
    let shows = |button: &str| world.app.shows.replace(vec![pays::at(button, 0)]);
    shows("Pagar 18,40 €");
    world.types("compra el café", false).await;
    for (asks, goes_by_itself, next) in [
        ("Pago 18,40 €", true, "Reintentar"),
        ("¿Pulso «Reintentar»? Di «sí, paga»", false, "Pagar 18,40 €"),
        (
            "Ya he pulsado «Reintentar» y no sé si se ha pagado. ¿Pago 18,40 €? Di «sí, paga»",
            false,
            "",
        ),
    ] {
        assert_eq!(world.waits(), Some((asks.to_owned(), goes_by_itself)));
        pays::clicks_yes(&world).await;
        shows(next);
        sleep(Duration::from_secs(20)).await;
    }
    assert_eq!(world.app.lines(), [PRESSES; 3]);
}

/// The model took a page that was at work for one that says no. While they are asked about the other try that page goes on
/// to "Thank you for your order".
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_goes_away_while_another_try_waits_can_be_paid() {
    for pays in [false, true] {
        let refused = format!("not paid \"sin saldo\"\n{PRESSES}");
        let replies = [PRESSES, refused.as_str(), "DONE Llega el martes."];
        let (world, model) = at_the_shop(json!({ "pays": pays }), replies).await;
        pays::clicks_yes(&world).await;
        sleep(Duration::from_secs(5)).await;
        assert!(world.waits().is_some());
        world.app.gone.set(true);
        world.app.there.take();
        sleep(Duration::from_secs(20)).await;
        assert_eq!(world.app.lines(), [PRESSES]);
        assert_eq!(payments(&world), ["let go", "not paid: Sin saldo", "unknown"]);
        assert!(
            model.prompt(2).contains("look at the page whether"),
            "{}",
            model.prompt(2)
        );
        assert_eq!(world.app.values("error", "message"), [""; 0]);
    }
}

/// Two windows are side by side, and the other one is in front when they say yes. What it costs
/// can have changed behind their back, and so the second one waits, whatever goes by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_asked_again_when_nobody_sees_the_sum_any_more() {
    let can = ["payments", "countdown", "cancel", "ax.query", "ax.at", "ax.kept"];
    for pays in [false, true] {
        let (world, _) = with_claude(json!({"pays": pays, "capabilities": can}), [PRESSES, "paid\nDONE"]);
        let text =
            |words: &str, x: i64| json!({"role": "AXStaticText", "value": words, "x": x, "y": 60, "w": 40, "h": 10});
        let button = named("AXButton", "Pagar");
        world.app.there.replace(Some(button.clone()));
        world
            .app
            .shows
            .replace(vec![button, text("Total", 0), text("18,40 €", 80)]);
        world.types("paga la factura", false).await;
        let other = json!({"role": "AXButton", "title": "Guardar", "x": 300, "y": 300, "w": 40, "h": 10});
        world.app.shows.replace(vec![other]);
        for (by_itself, payment) in [
            (pays, json!({"amount": "18,40 €"})),
            (false, json!({"what": "Antes 18,40 €"})),
        ] {
            assert!(world.app.lines().is_empty());
            let asked = world.app.heard("confirm.request").pop().unwrap();
            assert_eq!((asked["by_itself"] == true, &asked["payment"]), (by_itself, &payment));
            pays::clicks_yes(&world).await;
            sleep(Duration::from_secs(5)).await;
        }
        assert_eq!(world.app.lines(), [PRESSES]);
    }
}

/// It may be paid by then, whoever is at work.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_stops_it_later_hears_that_nobody_knows() {
    let looks = |says: &str| Reply {
        before_first: Duration::from_secs(9),
        ..Reply::from(says)
    };
    let (claude, _) = at_the_shop(json!({}), [PRESSES.into(), looks("paid\nDONE")]).await;
    let another = behind([PRESSES.into(), looks(pays::PAYS)]);
    another.types("paga la factura", false).await;
    for world in [claude, another] {
        world.types("sí, paga", false).await;
        assert_eq!(
            (world.app.lines(), payments(&world)),
            (vec![PRESSES.into()], vec!["let go".into()])
        );
        world.types("para", false).await;
        sleep(Duration::from_secs(20)).await;
        assert_eq!(payments(&world), ["let go", UNCLEAR]);
    }
}

/// Another model does it there, or none does. What they are told in the end is all there is.
#[tokio::test(flavor = "local", start_paused = true)]
async fn where_nobody_was_asked_to_look_nothing_is_said() {
    let world = behind([pays::PAYS]);
    world.types("paga la factura", false).await;
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(world.app.lines(), pays::PAID);
    assert_eq!(payments(&world), ["let go", "unknown"]);

    let can = ["payments", "countdown", "cancel", "ax.query", "ax.at", "ax.kept"];
    let world = pays::till(json!({"mode": "drive", "capabilities": can}), "Pagar", [""; 0]);
    let button = json!({"role": "AXButton", "title": "Pagar", "x": 40, "y": 10, "w": 20, "h": 10});
    world.app.shows.replace(vec![button]);
    world.types("Pulsa Pagar", false).await;
    pays::clicks_yes(&world).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(world.app.lines().len(), 1);
    assert_eq!(payments(&world), ["let go", "unknown"]);
}

/// The others go on as they are: a question, and a line that ran.
#[tokio::test(flavor = "local", start_paused = true)]
async fn an_app_that_shows_no_payments_hears_nothing_of_them() {
    let old = json!({"capabilities": ["countdown", "cancel", "ax.at", "ax.kept"]});
    let (world, model) = at_the_shop(old, ["click 10 10\npaid\nDONE", "DONE Pagado."]).await;
    world.types("sí, paga", false).await;
    sleep(Duration::from_secs(20)).await;
    assert_eq!(world.app.lines(), [PRESSES]);
    assert_eq!(payments(&world), [""; 0]);
    let told = model.prompt(1);
    assert!(!told.contains(TELLS), "{told}");
    assert!(told.contains("paid (they let no payment go"), "{told}");
}
