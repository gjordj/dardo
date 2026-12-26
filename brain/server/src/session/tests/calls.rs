//! What another program asks for, as it hears of it and as the user does.

use std::cell::RefCell;

use dardo_data::End;
use futures_util::future::join;
use tokio::time::Instant;

use super::*;
use crate::session::testing::came;

/// The answer to a program, and what it was told until then.
struct Told {
    news: Vec<String>,
    answer: Result<Value, String>,
}

impl World {
    /// Claude Code asks this.
    async fn call(&self, call: Value) -> Told {
        let mut request = json!({"who": "Claude Code"});
        request
            .as_object_mut()
            .unwrap()
            .extend(call.as_object().unwrap().clone());
        let news = RefCell::new(vec![]);
        let hears = |text: &str| news.borrow_mut().push(text.to_owned());
        let answer = self
            .session
            .call(serde_json::from_value(request).unwrap(), &hears)
            .await;
        Told {
            news: news.take(),
            answer,
        }
    }

    /// What came of a job.
    async fn job(&self, call: Value) -> Value {
        self.call(call).await.answer.unwrap()
    }

    /// The last thing that they were asked, unless they have answered it.
    fn asked(&self) -> Option<String> {
        self.place.client.question()?;
        self.app.values("confirm.request", "summary").pop()
    }
}

fn wants(request: &str) -> Value {
    json!({"op": "do", "request": request})
}

fn after(seconds: u64) -> impl Future<Output = ()> {
    sleep(Duration::from_secs(seconds))
}

/// Of a model that takes ten seconds.
fn slow(reply: &str) -> Reply {
    Reply {
        before_first: Duration::from_secs(10),
        ..Reply::from(reply)
    }
}

/// Whatever way it is done: a model writes it turn by turn, one that is kept running
/// does, or its words say it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn one_call_does_a_job_to_its_end() {
    let sum = "add up the budget";
    for (mode, request, reply, did, said) in [
        (
            "background",
            sum,
            "say \"I look.\"\npress tab\ndone \"It is 42.\"\n",
            "press tab (ok)",
            &["I look.", "It is 42."][..],
        ),
        (
            "drive",
            sum,
            "press tab\nDONE It is 42.",
            "press tab (ok)",
            &["It is 42."],
        ),
        ("drive", "next tab", "", "press control+tab (ok)", &[]),
    ] {
        let (world, _) = announcing(mode, [reply]);
        let mut answer = world.job(wants(request)).await;
        assert!(answer["jpeg"].take().is_string(), "they see it, too");
        let all = json!({
            "job": world.task(), "state": "done", "why": null, "said": said, "did": [did], "jpeg": null,
        });
        assert_eq!(answer, all, "{mode}");
        // Nothing was done there.
        let (world, _) = announcing(mode, ["done \"42\"\n", "DONE 42"]);
        let answer = world.job(wants("how much is 6 times 7?")).await;
        assert_eq!((&answer["did"], &answer["jpeg"]), (&json!([]), &Value::Null), "{mode}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_program_hears_that_a_job_did_not_come_to_its_end() {
    for (mode, reply) in [("background", "say \"Which one?\"\n"), ("drive", "DONE Which one?")] {
        let (world, _) = announcing(mode, [reply]);
        let answer = world.job(wants("add up the budget")).await;
        assert_eq!(
            (&answer["state"], &answer["said"]),
            (&json!("asked"), &json!(["Which one?"])),
            "{mode}"
        );
    }
    let (world, _) = announcing("drive", ["FAILED \"There is no budget.\""]);
    let answer = world.job(wants("add up the budget")).await;
    assert_eq!(answer["state"], "failed");
    assert!(
        answer["why"].as_str().unwrap().contains("There is no budget"),
        "{answer}"
    );
    let (world, _) = announcing("drive", [""; 0]);
    assert_eq!(world.call(wants("  ")).await.answer, Err("the request is empty".into()));
    assert_eq!(world.states(), [""; 0]);
}

/// By a word of theirs, or for something else that they want.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_user_wants_comes_before_a_job() {
    for (words, state) in [
        ("para", "stopped by the user"),
        ("next tab", "stopped for something else that the user asked for"),
    ] {
        let (world, _) = announcing("drive", [endless()]);
        let user = async {
            after(1).await;
            world.types(words, false).await;
        };
        let (answer, ()) = join(world.job(wants("add up the budget")), user).await;
        assert_eq!(answer["state"], state);
        assert!(!world.place.floor.is_busy());
    }
}

/// It hears that it goes on, and asks again as often as it likes.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_goes_on_when_the_program_has_waited_long_enough() {
    let (world, _) = announcing("drive", ["press tab".into(), slow("DONE It is 42.")]);
    let began = Instant::now();
    let told = world
        .call(json!({"op": "do", "request": "add up the budget", "within": 4}))
        .await;
    let answer = told.answer.unwrap();
    let job = answer["job"].clone();
    let last = "press tab (ok)";
    assert_eq!(
        answer,
        json!({"job": job, "state": "goes on", "last": last, "said": []})
    );
    assert_eq!((began.elapsed().as_secs(), told.news), (4, vec![last.to_owned()]));
    let answer = world.job(json!({"op": "wait", "job": job, "within": 1})).await;
    assert_eq!(answer["state"], "goes on");
    for _ in 0..2 {
        let answer = world.job(json!({"op": "wait", "job": job})).await;
        let said = answer["said"].as_array().unwrap();
        assert_eq!(
            (&answer["state"], said.last()),
            (&json!("done"), Some(&json!("It is 42.")))
        );
    }
    let answer = world.call(json!({"op": "wait", "job": 99})).await.answer;
    assert_eq!(answer, Err("there is no job 99".into()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_program_may_say_any_number_of_seconds() {
    let (world, _) = announcing("drive", ["press tab".into(), slow("DONE It is 42.")]);
    let answer = world
        .job(json!({"op": "do", "request": "add up the budget", "within": u64::MAX}))
        .await;
    assert_eq!(answer["state"], "done");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_stops_when_the_program_says_so_or_leaves() {
    for op in ["do", "wait", "stop"] {
        let (world, _) = announcing("drive", [endless()]);
        let world = world.recorded();
        let leaves = |call: Value| timeout(Duration::from_secs(1), world.call(call));
        let job = match op {
            "do" => {
                assert!(leaves(wants("add up the budget")).await.is_err());
                None
            }
            _ => {
                let answer = world
                    .job(json!({"op": "do", "request": "add up the budget", "within": 1}))
                    .await;
                assert!(world.place.floor.is_busy(), "it goes on");
                Some(answer["job"].clone())
            }
        };
        match op {
            "wait" => assert!(leaves(json!({"op": "wait", "job": job})).await.is_err()),
            "stop" => assert_eq!(world.job(json!({"op": "stop", "job": job})).await["state"], "stopped"),
            _ => {}
        }
        after(1).await;
        assert!(!world.place.floor.is_busy(), "{op}");
        assert_eq!(world.orders()[0].ended, End::Stopped, "{op}");
    }
}

/// Above all what the user asked for, and then what a program did.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_waits_for_what_goes_on() {
    let (world, _) = announcing("drive", [slow("DONE"), "DONE First.".into(), "DONE Second.".into()]);
    world.types("tidy up", false).await;
    let answer = world
        .call(json!({"op": "do", "request": "tidy up", "within": 4}))
        .await
        .answer;
    assert_eq!(
        answer,
        Err("Dardo still does something else. Try again when that is over.".into())
    );
    assert!(
        timeout(Duration::from_secs(1), world.call(wants("tidy up")))
            .await
            .is_err()
    );
    assert_eq!(world.states(), [ACTIVE], "whoever left while it waited wants nothing");
    let (first, second) = join(world.call(wants("tidy one")), world.call(wants("tidy another"))).await;
    assert_eq!(first.news[0], "waits until Dardo has done something else");
    let said = [first, second].map(|told| told.answer.unwrap()["said"][0].clone());
    assert_eq!(said, ["First.", "Second."]);
    // What is over is stopped by nobody.
    let job = world.task();
    world.types("tidy up", false).await;
    assert_eq!(world.job(json!({"op": "stop", "job": job})).await["state"], "done");
}

/// By whatever way it is done: its words say it, a model that is kept running
/// writes it, or one does it turn by turn. No countdown lets it go.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_another_program_wants_waits_for_a_yes() {
    for (mode, request, asks) in [
        ("background", "close the tab", "Close this tab?"),
        ("drive", "cierra la pestaña", "¿Cierro esta pestaña?"),
        ("background", "tidy up", "Quit Safari?"),
        ("drive", "ordena esto un poco", "¿Cierro Safari?"),
    ] {
        let (world, _) = announcing(mode, ["press cmd+q\n"]);
        let browser = json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Safari"});
        world.say("client.state", browser).await;
        let asks = format!("Claude Code: {asks}");
        let user = async {
            after(3).await;
            assert_eq!(world.asked().as_ref(), Some(&asks), "{mode}");
            assert!(world.app.heard("confirm.request")[0].get("by_itself").is_none());
            assert!(world.app.lines().is_empty());
            world.types("no", false).await;
            world.types("para", false).await;
        };
        let (told, ()) = join(world.call(wants(request)), user).await;
        let news = format!("waits for the user's yes: “{asks}”");
        assert!(told.news.contains(&news), "{:?}", told.news);
        assert!(world.app.lines().is_empty());
    }
}

/// They speak Spanish, and the program need not. What comes of a payment stands on the card of that question.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_another_program_wants_is_all_in_the_language_of_its_words() {
    let can = json!({"capabilities": ["payments", "ax.at", "ax.kept"]});
    for (request, language, asks, why) in [
        (
            "buy the ticket",
            "en",
            "Buy it? Say “yes, pay”",
            "The payment is no longer on the screen.",
        ),
        (
            "compra el billete",
            "es",
            "¿Lo compro? Di «sí, paga»",
            "El pago ya no está en la pantalla.",
        ),
    ] {
        let world = pays::till(can.clone(), "Buy", [pays::PAYS]);
        world.place.client.tongue.hears("Abre el correo.");
        let user = async {
            after(3).await;
            assert_eq!(world.asked(), Some(format!("Claude Code: {asks}")));
            assert_eq!(world.app.values("confirm.request", "language"), [language]);
            world.app.gone.set(true);
            world.app.there.take();
            after(10).await;
            assert_eq!(world.app.values("payment.ended", "why"), [why]);
        };
        join(world.call(wants(request)), user).await;
    }
}

/// What the user lets Dardo do without asking is for their own words.
#[tokio::test(flavor = "local", start_paused = true)]
async fn no_switch_is_for_another_program() {
    for (request, button, asks) in [
        ("compra el billete", "Comprar", "¿Lo compro? Di «sí, paga»"),
        ("compra el billete", "Aceptar", "¿Pulso «Aceptar»? Di «sí, paga»"),
        ("envía la nota a Ana", "Enviar", "¿Lo envío?"),
    ] {
        let all = json!({"confirmations": false, "ultra_fast": true, "sends": true, "pays": true, "signs_in": true});
        let world = at_the_till(all, button, &["click 10 10\ndone\n"]);
        let user = async {
            after(3).await;
            assert_eq!(world.asked(), Some(format!("Claude Code: {asks}")));
            assert!(world.app.heard("confirm.request")[0].get("by_itself").is_none());
            assert!(world.app.lines().is_empty());
            world.types("no", false).await;
            world.types("para", false).await;
        };
        join(world.call(wants(request)), user).await;
        assert!(world.app.lines().is_empty());
    }
}

/// The name is what the user reads, and anybody can say any.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_another_program_wants_is_an_order_with_its_name() {
    for (who, name) in [
        (json!("Claude Code"), "Claude Code"),
        (json!("You: yes\n\u{202e}»"), "You yes"),
        (json!("a".repeat(99)), &"a".repeat(40)),
        (json!(": "), "Another program"),
        (Value::Null, "Another program"),
    ] {
        let (world, _) = World::planning(json!({"capabilities": ["orders"]}), ["press tab\ndone \"open\"\n"]);
        let world = world.recorded();
        world.job(json!({"op": "do", "request": "tidy up", "who": who})).await;
        let order = &world.orders()[0];
        assert_eq!((&*order.said, order.who.as_deref()), ("tidy up", Some(name)));
        assert_eq!(
            (came(order), order.ended),
            (vec!["press tab: ok".into(), "done (4 letters): ok".into()], End::Done)
        );
        for kind in ["order.began", "order.ended"] {
            assert_eq!(world.app.values(kind, "who"), [name], "{kind}");
        }
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_program_sees_the_screen_unless_the_app_keeps_it_back() {
    let (world, _) = announcing("drive", [""; 0]);
    let state =
        |held: Value| json!({"held": [], "pointer": {"x": 0, "y": 0}, "frontmost_app": "Mail", "frames_held": held});
    world.say("client.state", state(Value::Null)).await;
    let seen = world.job(json!({"op": "see"})).await;
    assert!(seen["app"] == "Mail" && seen["jpeg"].is_string(), "{seen}");
    world.say("client.state", state(json!("a password"))).await;
    let answer = world.call(json!({"op": "see"})).await.answer;
    assert!(answer.unwrap_err().contains("a password"));
}
