use super::*;

#[tokio::test(start_paused = true)]
async fn a_dictation_of_fifty_seconds_is_one_request() {
    LocalSet::new()
        .run_until(async {
            let parts = ok(&["type one two three", "one two three four five", "three four five six"]);
            let call = Call::start(parts, [PRESS]).await;
            call.hear(speech(50_000)).await;
            assert_eq!((call.model.turns(), call.news()), (0, vec![News::Talking(true)]));
            call.hear(quiet(700)).await;
            let told = call.model.prompt(0);
            assert!(
                told.starts_with("[the user said] type one two three four five six\n\n"),
                "{told}"
            );
            assert_eq!((call.model.turns(), call.lines()), (1, vec!["press tab".to_owned()]));
        })
        .await;
}

/// It is one of its own, and complete. But the voice goes on, so the model
/// is asked only when it stops: "delete it" may be "delete it tomorrow".
#[tokio::test(start_paused = true)]
async fn any_other_talk_is_a_request_after_twenty_seconds() {
    LocalSet::new()
        .run_until(async {
            let speech_to_text = ScriptedRecognizer::new(ok(&["open the mail", "and close it"]));
            speech_to_text.delay.set(Duration::from_millis(500));
            let call = Call::with(speech_to_text, [PRESS]).await;
            call.hear(speech(20_400)).await;
            assert_eq!(call.news(), [News::Talking(true)]);
            call.hear(speech(200)).await;
            assert_eq!(
                call.news(),
                [
                    heard("open the mail", false),
                    News::Talking(false),
                    heard("open the mail", true),
                    News::Talking(true)
                ]
            );
            call.hear(speech(5000)).await;
            assert_eq!(call.model.turns(), 0);
            call.hear(quiet(1200)).await;
            let told = call.model.prompt(0);
            assert!(told.contains("[the user said] open the mail and close it\n"), "{told}");
            assert_eq!(call.lines(), ["press tab"]);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn who_looks_for_a_word_in_the_middle_is_not_cut_off() {
    LocalSet::new()
        .run_until(async {
            let (start, all) = ("go to the", "go to the next one");
            let call = Call::start(ok(&[start, all, start]), [PRESS, PRESS, PRESS]).await;
            call.hear(speech(600)).await;
            call.hear(quiet(1500)).await;
            assert_eq!(call.news(), [News::Talking(true), heard(start, false)]);
            call.say().await;
            assert_eq!(call.lines(), ["press tab"]);
            assert!(
                call.model
                    .prompt(1)
                    .contains(&format!("[the user said] {all}\n[they speak English]\n\n[A screenshot"))
            );
            // They do not find it.
            call.hear(speech(600)).await;
            call.hear(quiet(1900)).await;
            assert_eq!(call.lines().len(), 1);
            call.hear(quiet(200)).await;
            assert_eq!(call.lines().len(), 2);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn talking_stops_the_work_and_the_model_hears_of_it() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(
                ok(&["fill in the form", "wait, not that one", "fine"]),
                ["press tab\npress enter\nDONE", "All right.", "SILENT"],
            )
            .await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert!(call.world.desk.is_acting());
            call.hear(speech(200)).await;
            assert!(!call.world.desk.is_acting(), "it stops while they talk, not after");
            call.hear(speech(400)).await;
            call.hear(quiet(700)).await;
            let told = call.model.prompt(1);
            assert!(told.contains("press tab (broken off: it may be done"), "{told}");
            assert!(told.contains("press enter (not run: the user started talking over you)"));
            assert!(told.contains("[the user said] wait, not that one\n\n[Dardo note] Those words interrupted"));
            assert!(told.contains("[The screen still looks"), "{told}");
            // Nothing was under way the next time.
            call.say().await;
            assert!(
                call.model
                    .prompt(2)
                    .starts_with("[the user said] fine\n\n[No screenshot")
            );
        })
        .await;
}

/// What it was at is no list, until something waits for it.
#[tokio::test(start_paused = true)]
async fn what_they_ask_for_while_it_works_waits_on_a_list() {
    LocalSet::new()
        .run_until(async {
            let replies = [
                "press tab\npress enter\nDONE",
                "plan \"Write to Ana\" \"+Book the court\"\npress enter\ntick",
            ];
            let call = Call::start(ok(&["write to Ana", "and book the court"]), replies).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert!(call.world.desk.is_acting());
            call.say().await;
            let list = News::Plan(plan(&["Write to Ana", "+Book the court"], 0));
            assert_eq!(call.news().last(), Some(&list));
        })
        .await;
}

/// A model that takes three seconds to write its first letter.
fn slow(reply: &str) -> Reply {
    Reply {
        before_first: Duration::from_secs(3),
        ..Reply::from(reply)
    }
}

#[tokio::test(start_paused = true)]
async fn who_goes_on_before_anything_came_of_it_asks_for_one_thing() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["go to the tab", "with the trains.", "And scroll down", "fine"]);
            let call = Call::start(said, [slow(PRESS), slow(PRESS), PRESS.into(), PRESS.into()]).await;
            for _ in 0..3 {
                call.say().await;
            }
            for (turn, words) in [
                (0, "go to the tab"),
                (1, "go to the tab with the trains."),
                (2, "go to the tab with the trains. And scroll down"),
            ] {
                let told = call.model.prompt(turn);
                assert!(
                    told.contains(&format!("[the user said] {words}\n[they speak English]\n\n[")),
                    "{told}"
                );
                assert_eq!(told.matches("[the user said]").count(), 1, "{told}");
                assert!(!told.contains("interrupted"), "{told}");
            }
            assert_eq!(call.lines(), ["press tab"], "once");
            // The app hears each part, and that it goes on.
            let news = call.news();
            let more = News::Heard {
                words: "with the trains.".into(),
                means: None,
                complete: true,
                goes_on: true,
                stops: false,
            };
            assert!(news.contains(&more), "{news:?}");
            assert_eq!(call.world.desk.begins.get(), 1);
            // What they say when it is done is another request.
            call.say().await;
            let told = call.model.prompt(call.model.turns() - 1);
            assert!(told.contains("[the user said] fine\n\n["), "{told}");
            assert!(!told.contains("trains"), "{told}");
        })
        .await;
}

/// In Spanish it is "stop, Dardo", too, and that would lose all of it.
#[tokio::test(start_paused = true)]
async fn para_dardo_after_a_request_says_who_it_is_for() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["Busca los trenes a Cuenca", "y apúntalos en una nota.", "Para Dardo."]);
            let call = Call::start(said, [slow(PRESS), slow(PRESS), PRESS.into()]).await;
            for _ in 0..3 {
                call.say().await;
            }
            let told = call.model.prompt(2);
            let all = "[the user said] Busca los trenes a Cuenca y apúntalos en una nota. Para Dardo.";
            assert!(told.contains(all) && told.contains(FOR_WHOM), "{told}");
            assert_eq!(
                (call.world.desk.stops.get(), call.lines()),
                (0, vec!["press tab".into()])
            );
            let is_a_stop = |news: &News| matches!(news, News::Heard { stops: true, .. });
            assert!(!call.news().iter().any(is_a_stop));
        })
        .await;
    // In one breath nobody else would tell the model.
    LocalSet::new()
        .run_until(async {
            let said = "Ponme el modo oscuro. Para dardo.";
            let call = Call::start(ok(&[said]), [PRESS]).await;
            call.say().await;
            let told = call.model.prompt(0);
            assert!(told.contains(said) && told.contains(FOR_WHOM), "{told}");
            assert_eq!((call.world.desk.stops.get(), call.lines().len()), (0, 1));
        })
        .await;
    // It can be the answer to a question, too.
    LocalSet::new()
        .run_until(async {
            let said = ok(&["write it down", "Para Dardo."]);
            let call = Call::start(said, ["DONE Who is it for?", PRESS]).await;
            call.say().await;
            call.say().await;
            let told = call.model.prompt(1);
            let answer = format!("[the user said] Para Dardo.\n\n[Dardo note] {FOR_WHOM_OR_STOP}");
            assert!(told.starts_with(&answer), "{told}");
            assert_eq!((call.world.desk.stops.get(), call.lines().len()), (0, 1));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn the_rest_of_a_request_can_make_an_order_of_it() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["go to tab", "two"]), [slow(PRESS)]).await;
            call.say().await;
            let went = Ordered::Done("tab 2 (ok)".into());
            call.world.desk.orders.borrow_mut().push_back(went);
            call.say().await;
            assert_eq!(call.world.desk.ordered.take(), ["go to tab two"]);
            assert_eq!((call.lines(), call.model.turns()), (vec![], 1));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_noise_before_anything_came_of_it_changes_nothing() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "(cough)"]), [slow(PRESS), PRESS.into()]).await;
            call.say().await;
            call.say().await;
            let told = call.model.prompt(1);
            assert!(
                told.contains("[the user said] open the mail\n[they speak English]\n\n["),
                "{told}"
            );
            assert!(!told.contains("noise"), "{told}");
            assert_eq!(call.lines(), ["press tab"]);
        })
        .await;
}

/// They may come back to it.
#[tokio::test(start_paused = true)]
async fn what_nothing_came_of_is_known_when_they_give_it_up() {
    let (first, last) = (
        "[the user said] open the mail\n[they speak English]\n\n",
        "[the user said] do it after all\n",
    );
    for (gives_up, between) in [
        ("stop", "[the user said] stop\n[Dardo note] Everything was stopped.\n\n"),
        ("mute yourself", ""),
    ] {
        LocalSet::new()
            .run_until(async {
                let said = ok(&["open the mail", gives_up, "do it after all"]);
                let call = Call::start(said, [slow(PRESS), PRESS.into()]).await;
                for _ in 0..3 {
                    call.say().await;
                }
                let told = call.model.prompt(1);
                assert!(told.contains(&format!("{first}{between}{last}")), "{told}");
            })
            .await;
    }
}

/// Then the model knows what it was doing, and that they talked over it.
#[tokio::test(start_paused = true)]
async fn what_was_begun_is_not_asked_for_again() {
    LocalSet::new()
        .run_until(async {
            let two = "press tab\npress enter\nDONE";
            let call = Call::start(ok(&["fill it in", "and close it"]), [two, "SILENT"]).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            call.say().await;
            let told = call.model.prompt(1);
            assert!(
                told.contains("[the user said] and close it\n\n[Dardo note] Those words"),
                "{told}"
            );
            assert!(!told.contains("[the user said] fill it in"), "{told}");
        })
        .await;
}

/// It is still an answer, and no order.
#[tokio::test(start_paused = true)]
async fn an_answer_goes_on_as_one_too() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["write to Marta", "the one", "from work"]);
            let call = Call::start(said, [Reply::from("DONE Which one?"), slow("SILENT"), "SILENT".into()]).await;
            for _ in 0..3 {
                call.say().await;
            }
            let told = call.model.prompt(2);
            assert!(
                told.contains("[the user said] the one from work\n\n[A screenshot"),
                "{told}"
            );
            assert_eq!(call.world.desk.begins.get(), 1);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn says_what_is_about_the_words_before() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["send it to Marta", "the one from work", "open the mail", "wait", "fine"]);
            let replies = ["Which Marta?", "DONE Sent.", PRESS, "DONE", "SILENT"];
            let call = Call::start(said, replies).await;
            for (words, goes_on) in [
                ("send it to Marta", false),
                ("the one from work", true),
                ("open the mail", false),
                // That was under way.
                ("wait", true),
                ("fine", false),
            ] {
                let takes = if words == "open the mail" { 9 } else { 0 };
                call.world.desk.takes.set(Duration::from_secs(takes));
                call.say().await;
                let told = News::Heard {
                    words: words.into(),
                    means: None,
                    complete: true,
                    goes_on,
                    stops: false,
                };
                assert!(call.news().contains(&told), "{words}");
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn an_answer_to_its_question_comes_with_the_screen() {
    LocalSet::new()
        .run_until(async {
            let (no, yes) = ("[No screenshot", "[A screenshot");
            for (then, stops, sees) in [
                ("DONE Sent.", false, [no, yes, no]),
                // It was for somebody else.
                ("SILENT", false, [no, yes, no]),
                ("SILENT", true, [no, no, no]),
            ] {
                let said = ok(&["yesterday was fine", "the one from work", "fine"]);
                let call = Call::start(said, ["Which Marta?", then, "SILENT"]).await;
                for sees in sees {
                    call.say().await;
                    let told = call.model.prompt(call.model.turns() - 1);
                    assert!(told.contains(sees), "{then} {stops}: {told}");
                    if stops {
                        call.live.stop();
                    }
                }
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_say_is_new_when_nothing_is_under_way_and_nothing_was_asked() {
    LocalSet::new()
        .run_until(async {
            const WHICH: &str = "open \"Notes\"\nDONE Which note?";
            let said = ["open notes", "the first", "no, wait", "open notes", "stop", "undo that"];
            let call = Call::start(ok(&said), [WHICH, PRESS, PRESS, WHICH, PRESS]).await;
            let desk = &call.world.desk;
            call.say().await;
            assert_eq!(desk.begins.take(), 1);
            desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert_eq!(desk.begins.take(), 0, "they answer");
            call.say().await;
            assert_eq!(desk.begins.take(), 0, "it is at work");
            sleep(Duration::from_secs(9)).await;
            desk.takes.set(Duration::ZERO);
            call.say().await;
            assert_eq!(desk.begins.take(), 1);
            call.say().await;
            assert_eq!(desk.begins.take(), 0, "until they have said it, it can be an answer");
            call.say().await;
            assert_eq!(desk.begins.take(), 1, "nothing was asked any more");
        })
        .await;
}
