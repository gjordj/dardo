//! The same where they talk: the conversation, the jobs that it hands over, and what they type beside it.

use dardo_live::{Desk, News};
use tokio::task::spawn_local;

use super::*;
use crate::session::live::testing::desk;

fn heard(words: &str) -> News {
    News::Heard {
        words: words.into(),
        means: None,
        complete: true,
        goes_on: false,
        stops: false,
    }
}

/// The conversation presses what is there. What they are asked then, and whether they `agree`.
async fn presses(world: &World, desk: &Rc<dyn Desk>, agree: bool) -> Option<(String, bool)> {
    let turn = desk.take_turn().unwrap();
    let mut press = turn.act("click 10 10");
    let is_asked = timeout(Duration::from_secs(1), &mut press).await.is_err();
    let asks = world.waits().filter(|_| is_asked);
    match agree {
        true => {
            clicks_yes(world).await;
            assert!(press.await.unwrap().ran());
        }
        false => drop(press),
    }
    drop(turn);
    sleep(Duration::from_secs(1)).await;
    asks
}

/// In the same request, in the next one, and when an order needs no model.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_conversation_knows_what_a_job_has_pressed() {
    let (world, _) = shop(json!({"pays": true}), [PRESSES, DONE]);
    let desk = desk(&world, &world.session.live).await;
    desk.tell(heard("paga la factura"));
    let job = desk.delegate("pay the bill").unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.waits(), Some(("Pago 41,20 €".into(), true)));
    clicks_yes(&world).await;
    assert!(job.ended.await.starts_with("done"));
    world.app.shows.replace(vec![at("Reintentar", 0)]);
    assert_eq!(presses(&world, &desk, false).await, another_try());
    desk.tell(heard("reinténtalo"));
    assert_eq!(presses(&world, &desk, false).await, another_try());
    desk.tell(heard("Pulsa Reintentar."));
    let mut order = desk.named("Pulsa Reintentar.").await.unwrap().run;
    assert!(timeout(Duration::from_secs(1), &mut order).await.is_err());
    assert_eq!((world.waits(), clicks(&world)), (another_try(), 1));
}

/// "Buy now" leads to "Place order", also when a job does the rest of what they have asked for.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_takes_the_next_step_as_the_conversation_would() {
    let (world, _) = shop(json!({"pays": true}), [PRESSES]);
    let desk = desk(&world, &world.session.live).await;
    desk.tell(heard("paga la factura"));
    assert!(presses(&world, &desk, true).await.is_some());
    shows(&world, "Realizar pedido");
    let _job = desk.delegate("place the order").unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(world.waits(), Some(("Hago el pedido".into(), true)));
}

/// The conversation is switched on after they have typed that, or they type after it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_type_and_what_they_say_is_about_the_same_payment() {
    for (words, button, asks) in [
        ("reinténtalo", "Reintentar", "¿Pulso «Reintentar»?"),
        ("paga las que faltan", "Pagar el gas", "¿Pulso «Pagar el gas»?"),
    ] {
        let asks = waits_after(FIRST, asks);
        let (world, _) = shop(json!({"pays": true}), [PRESSES, DONE]);
        pays_the_bill(&world).await;
        let talks = desk(&world, &world.session.live).await;
        shows(&world, button);
        talks.tell(heard(words));
        assert_eq!(presses(&world, &talks, false).await, asks);

        let (world, _) = shop(json!({"pays": true}), [PRESSES]);
        let talks = desk(&world, &world.session.live).await;
        talks.tell(heard("paga la factura"));
        assert!(presses(&world, &talks, true).await.is_some());
        shows(&world, button);
        world.types(words, false).await;
        assert_eq!((world.waits(), clicks(&world)), (asks, 1));
    }
}

/// "What does it say?", and then they go on with the payment. The page can also have fallen back to where they were.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_question_about_the_page_is_no_new_subject() {
    let (world, _) = shop(json!({"pays": true}), [""; 0]);
    let desk = desk(&world, &world.session.live).await;
    desk.tell(heard("Paga la factura"));
    assert_eq!(presses(&world, &desk, true).await, Some(("Pago 41,20 €".into(), true)));
    desk.tell(heard("¿Qué pone?"));
    desk.tell(News::Says("No se ha podido confirmar el pago.".into()));
    desk.tell(heard("Pues inténtalo"));
    shows(&world, "Reintentar");
    assert_eq!(presses(&world, &desk, false).await, another_try());
    shows(&world, FIRST);
    assert_eq!(presses(&world, &desk, false).await, None, "the model looks first");
    let again = waits_after(FIRST, "¿Pago 41,20 €?");
    assert_eq!((presses(&world, &desk, false).await, clicks(&world)), (again, 1));
}

/// It works beside the conversation, and what they say there is about something else.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_while_a_job_pays_takes_nothing_from_it() {
    let (world, _) = shop(json!({}), [PRESSES.into(), slowly(PRESSES)]);
    let desk = desk(&world, &world.session.live).await;
    desk.tell(heard("paga la factura"));
    let job = desk.delegate("pay the bill").unwrap();
    sleep(Duration::from_secs(1)).await;
    desk.tell(heard("¿qué hora es?"));
    clicks_yes(&world).await;
    desk.tell(heard("¿y en Lima?"));
    shows(&world, "Reintentar");
    sleep(Duration::from_secs(9)).await;
    assert_eq!(world.waits(), another_try(), "the job knows it");
    says_no(&world).await;
    assert!(job.ended.await.starts_with("stopped"));
    assert_eq!(presses(&world, &desk, false).await, another_try(), "and so do they");
    // What the job pressed is another payment than what they want by now.
    shows(&world, "Pagar el gas");
    let asks = waits_after(FIRST, "¿Pulso «Pagar el gas»?");
    assert_eq!((presses(&world, &desk, false).await, clicks(&world)), (asks, 1));
}

/// A job pays, and an order that they type stops it. The conversation has heard how it ended once that order is done. They
/// say this to it `meanwhile`.
async fn a_job_makes_room(world: &World, desk: &Rc<dyn Desk>, meanwhile: Option<&str>) {
    desk.tell(heard("paga la factura"));
    let job = desk.delegate("pay the bill").unwrap();
    sleep(Duration::from_secs(1)).await;
    clicks_yes(world).await;
    sleep(Duration::from_secs(5)).await;
    // The conversation waits for it from the start.
    let ended = spawn_local(job.ended);
    world.app.takes.set(Duration::from_secs(9));
    world.types("siguiente pestaña", false).await;
    meanwhile.into_iter().for_each(|words| desk.tell(heard(words)));
    assert!(ended.await.unwrap().starts_with("stopped"));
    world.app.takes.set(Duration::from_millis(5));
}

/// They talk while the order is at work, and then the conversation goes on with the payment by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_conversation_knows_what_a_job_pressed_that_made_room() {
    let (world, _) = shop(json!({"pays": true}), [PRESSES.into(), endless()]);
    let desk = desk(&world, &world.session.live).await;
    a_job_makes_room(&world, &desk, Some("y luego paga el agua")).await;
    assert_eq!(presses(&world, &desk, false).await, None, "the model looks first");
    let again = waits_after(FIRST, "¿Pago 41,20 €?");
    assert_eq!((presses(&world, &desk, false).await, clicks(&world)), (again, 1));
}

/// Another job gets what is left of it, whether they talk before the conversation has heard of that or after it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_left_of_a_job_is_handed_over_with_what_it_pressed() {
    let says = "y luego paga el agua";
    for (meanwhile, later) in [(None, Some(says)), (Some(says), None)] {
        let replies = [PRESSES.into(), endless(), PRESSES.into(), PRESSES.into()];
        let (world, _) = shop(json!({"pays": true}), replies);
        let desk = desk(&world, &world.session.live).await;
        a_job_makes_room(&world, &desk, meanwhile).await;
        later.into_iter().for_each(|words| desk.tell(heard(words)));
        let _rest = desk.delegate("pay the bill").unwrap();
        sleep(Duration::from_secs(5)).await;
        let again = waits_after(FIRST, "¿Pago 41,20 €?");
        assert_eq!((world.waits(), clicks(&world)), (again, 1), "{later:?}");
    }
}
