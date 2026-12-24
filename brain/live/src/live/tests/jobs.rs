use super::*;

#[tokio::test(start_paused = true)]
async fn how_a_job_ended_is_no_reason_to_go_on_after_a_stop() {
    LocalSet::new()
        .run_until(async {
            // The job ends while the user still talks, or because of the stop.
            for (takes, before) in [(1, true), (60, false)] {
                for by_voice in [true, false] {
                    let said: &[&str] = if by_voice { &["stop"] } else { &[] };
                    let words = ok(&[&["tidy the desktop"], said, &["thanks"]].concat());
                    let call = Call::start(words, ["delegate \"tidy up\"\nDONE On it.", "SILENT"]).await;
                    call.world.desk.jobs_take.set(Duration::from_secs(takes));
                    call.say().await;
                    call.hear(speech(1500)).await;
                    if !by_voice {
                        call.live.stop();
                        call.world.desk.stop().await;
                    }
                    call.hear(quiet(3000)).await;
                    assert_eq!(call.model.turns(), 1, "{takes} {by_voice}");
                    call.say().await;
                    let told = call.model.prompt(1);
                    assert!(told.contains("[Dardo note] Everything was stopped."), "{told}");
                    assert_eq!(told.contains("Delegated task #1 ended: done"), before, "{told}");
                }
            }
        })
        .await;
}

/// The job is from before. Its note comes when that is done, and the model
/// hands over what is left of it.
#[tokio::test(start_paused = true)]
async fn what_they_ask_for_now_does_not_wait_for_a_job() {
    for (order, replies) in [
        (None, &["press tab\nDONE It is off."][..]),
        (Some(Ordered::Done("press tab (ok)".into())), &[]),
    ] {
        LocalSet::new()
            .run_until(async {
                let (first, rest) = (["delegate \"look in the mail\"\nDONE"], ["delegate \"the rest\"\nDONE"]);
                let said = ok(&["look in the mail", "turn off the wifi"]);
                let call = Call::start(said, [&first, replies, &rest].concat()).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                assert!(desk.is_acting() && desk.rooms.get() == 0);
                desk.orders.borrow_mut().extend(order.clone());
                call.say().await;
                assert_eq!(desk.rooms.get(), 1, "{replies:?}");
                let (lines, ordered) = (call.lines().len(), desk.ordered.borrow().len());
                assert_eq!((lines, ordered), if order.is_some() { (0, 1) } else { (1, 0) });
                let note = call.model.prompt(replies.len() + 1);
                assert!(note.contains("Delegated task #1 ended: stopped"), "{note}");
                assert_eq!(*desk.jobs.borrow(), ["look in the mail", "the rest"]);
                assert!(desk.is_acting(), "the rest of it is at work");
            })
            .await;
    }
}

/// Pressed at once, it would stop the job that it may be a part of.
#[tokio::test(start_paused = true)]
async fn the_name_of_a_button_is_for_the_model_while_a_job_is_at_work() {
    LocalSet::new()
        .run_until(async {
            let replies = ["delegate \"write to Ana\"\nDONE", "delegate \"press Save\"\nDONE"];
            let call = Call::start(ok(&["write to Ana", "press Save"]), replies).await;
            let desk = &call.world.desk;
            desk.jobs_take.set(Duration::from_secs(60));
            desk.jobs_take_more.set(true);
            call.say().await;
            desk.names
                .borrow_mut()
                .push_back(Ordered::Done("click 10 20 (ok)".into()));
            call.say().await;
            assert_eq!((desk.rooms.get(), desk.ordered.take()), (0, vec![]));
            assert_eq!(*desk.added.borrow(), ["press Save"]);
        })
        .await;
}

/// It would go on changing what the model looks at.
#[tokio::test(start_paused = true)]
async fn a_job_has_stopped_when_the_model_looks_again() {
    LocalSet::new()
        .run_until(async {
            let slow = |text: &str| Reply {
                before_first: Duration::from_secs(2),
                ..text.into()
            };
            let click = "click 100 50\nDONE It is off.";
            let replies = ["delegate \"look in the mail\"\nDONE".into(), slow(click), slow(click)];
            let call = Call::start(ok(&["look in the mail", "turn off the wifi"]), replies).await;
            let desk = &call.world.desk;
            desk.jobs_take.set(Duration::from_secs(60));
            call.say().await;
            call.say().await;
            call.world.push_screen(3.0, Some((80, 30)));
            sleep(Duration::from_secs(2)).await;
            let told = call.model.prompt(2);
            assert!(told.contains("the screen changed after that screenshot"), "{told}");
            assert_eq!((desk.rooms.get(), call.lines().len()), (1, 0));
            sleep(Duration::from_secs(2)).await;
            assert_eq!(call.lines(), ["click 100 50"]);
        })
        .await;
}

/// They asked for both at once.
#[tokio::test(start_paused = true)]
async fn a_line_does_not_stop_the_job_that_was_handed_over_with_it() {
    for replies in [
        &["delegate \"look in the mail\"\npress tab", "DONE"][..],
        &["delegate \"look in the mail\"\nclick 100 50", "press tab", "DONE"],
    ] {
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&["look in the mail, and press tab"]), replies.to_vec()).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                assert_eq!(call.model.turns(), replies.len());
                assert!(call.model.prompt(replies.len() - 1).contains("press tab (busy"));
                assert!(desk.is_acting() && desk.rooms.get() == 0 && call.lines().is_empty());
            })
            .await;
    }
}

/// The user asked for something else, or for nothing.
#[tokio::test(start_paused = true)]
async fn what_the_model_does_after_a_note_stops_nobody() {
    LocalSet::new()
        .run_until(async {
            let replies = ["delegate \"tidy up\"\nDONE", "press tab", "DONE", "press tab\nDONE"];
            let call = Call::start(ok(&["tidy up", "", "press tab"]), replies).await;
            let desk = &call.world.desk;
            desk.jobs_take.set(Duration::from_secs(1));
            call.say().await;
            // It ends while they make a noise, and then another program acts.
            call.hear(speech(1500)).await;
            let program = desk.take_turn().unwrap();
            call.hear(quiet(700)).await;
            assert!(call.model.prompt(1).contains("Delegated task #1 ended: done"));
            assert_eq!((desk.rooms.get(), call.lines().len()), (0, 0));
            call.hear(speech(600)).await;
            call.hear(quiet(600)).await;
            assert_eq!((desk.rooms.get(), call.lines().len()), (1, 0));
            drop(program);
            call.hear(quiet(100)).await;
            assert_eq!(call.lines(), ["press tab"]);
        })
        .await;
}

/// Words have a place beside the job, and the last one never comes to its line.
#[tokio::test(start_paused = true)]
async fn what_does_nothing_on_the_screen_stops_no_job() {
    let long = "It is ten past nine, and the letter from Ana that you were waiting for has come this morning.";
    for (reply, shown) in [
        (format!("DONE {long}"), Some(long)),
        (format!("answer \"{long}\"\ncircle 100 50 30\nclear"), None),
        ("unlearn \"Figma\"\npress tab".into(), None),
    ] {
        LocalSet::new()
            .run_until(async {
                let replies = ["delegate \"look in the mail\"\nDONE", &reply, "DONE"];
                let call = Call::start(ok(&["look in the mail", "what is new"]), replies).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                call.news();
                call.say().await;
                assert!(desk.is_acting() && desk.rooms.get() == 0, "{reply}");
                assert_eq!(call.news().contains(&says(long)), shown.is_some(), "{reply}");
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn tells_how_a_delegated_job_ended_when_nobody_talks() {
    LocalSet::new()
        .run_until(async {
            let delegate = "delegate \"tidy up\"\nDONE On it.";
            let call = Call::start(ok(&["tidy the desktop"]), [delegate, "It is tidy now."]).await;
            call.say().await;
            assert_eq!(call.model.turns(), 2);
            assert!(
                call.model
                    .prompt(1)
                    .contains("[Dardo note] Delegated task #1 ended: done: tidy up")
            );
            assert_eq!(call.news()[4..], [says("On it."), says("It is tidy now.")]);
        })
        .await;
}

/// The model's last words are out when an app asks something. `then`: what
/// happens before that. `next`: what they may say there.
async fn asked_after(words: &str, next: &str, then: impl AsyncFn(&Call)) -> Call {
    let replies = ["press cmd+w\nDONE Closed.", "It asks whether to save it.", "DONE"];
    let call = Call::start(ok(&[words, next]), replies).await;
    call.say().await;
    assert_eq!(call.news().last(), Some(&says("Closed.")));
    then(&call).await;
    call.hear(quiet(300)).await;
    call.world.show_another();
    call.world.desk.app_asks("Save the changes?");
    call.hear(quiet(200)).await;
    call
}

#[tokio::test(start_paused = true)]
async fn goes_on_when_an_app_asks_something_after_the_last_words() {
    LocalSet::new()
        .run_until(async {
            let call = asked_after("close the window", "", async |_| {}).await;
            let told = call.model.prompt(1);
            assert!(told.contains("[Dardo note] What they asked for is done, and they were told so"));
            assert!(told.contains("an app asks this: \"Save the changes?\"."), "{told}");
            assert_eq!(call.model.sent.borrow()[1].images, 1);
            assert_eq!(call.news(), [says("It asks whether to save it.")]);
            call.world.desk.app_asks("Are you sure?");
            call.hear(quiet(200)).await;
            assert_eq!(call.model.turns(), 2, "once is enough");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn nobody_goes_on_when_that_was_meant_or_something_else_came_since() {
    LocalSet::new()
        .run_until(async {
            let meant = asked_after("open the print dialog", "", async |_| {}).await;
            let stopped = asked_after("close the window", "", async |call| call.live.stop()).await;
            let says_stop = asked_after("close the window", "stop", async |call| call.say().await).await;
            // That needs no model, and has no last words.
            let orders = asked_after("close the window", "next tab", async |call| {
                let done = Ordered::Done("press control+tab (ok)".into());
                call.world.desk.orders.borrow_mut().push_back(done);
                call.say().await;
            })
            .await;
            for call in [meant, stopped, says_stop, orders] {
                assert_eq!(call.model.turns(), 1, "{}", call.model.prompt(call.model.turns() - 1));
            }
        })
        .await;
}

/// "Open the print dialog" may stand in their answer to a question, or be an
/// order that came to nothing: it was meant all the same.
#[tokio::test(start_paused = true)]
async fn a_dialog_they_asked_for_is_no_news_however_they_asked() {
    LocalSet::new()
        .run_until(async {
            let unknown = Ordered::Unknown {
                why: "nothing by that name".into(),
                tried: None,
            };
            let does = "press cmd+p\nDONE There it is.";
            for (said, replies, order) in [
                (&["bring up the print dialog"][..], &[does, "DONE"][..], None),
                (
                    &["print one of them", "the second one, and open the print dialog"],
                    &["Which one?", does, "DONE"],
                    None,
                ),
                (&["open print dialog"], &[does, "DONE"], Some(unknown)),
            ] {
                // With that line, or after the last words.
                for is_late in [false, true] {
                    let call = Call::start(ok(said), replies.to_vec()).await;
                    let desk = &call.world.desk;
                    desk.orders.borrow_mut().extend(order.clone());
                    for _ in 1..said.len() {
                        call.say().await;
                    }
                    if !is_late {
                        desk.bring_up.borrow_mut().push_back(Some("Print"));
                    }
                    call.say().await;
                    assert_eq!(call.lines(), ["press cmd+p"], "{said:?}");
                    // The model is asked again only when the screen shows it.
                    call.world.show_another();
                    if is_late {
                        desk.app_asks("Print");
                    }
                    call.hear(quiet(2000)).await;
                    assert_eq!(call.model.turns(), said.len(), "{said:?} {is_late}");
                }
            }
        })
        .await;
}
