use super::*;

#[tokio::test(start_paused = true)]
async fn an_order_is_done_as_soon_as_the_user_has_finished() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["go to the next one"]), [PRESS]).await;
            call.hear(speech(600)).await;
            call.hear(quiet(300)).await;
            // The model has answered already.
            assert_eq!((call.model.turns(), call.lines().len()), (1, 0));
            assert_eq!(call.news(), [News::Talking(true), heard("go to the next one", false)]);
            call.hear(quiet(220)).await;
            assert_eq!(call.lines(), ["press tab"]);
            assert_eq!(
                call.news(),
                [
                    News::Talking(false),
                    heard("go to the next one", true),
                    says("All set.")
                ]
            );
            assert_eq!(call.model.turns(), 1);
            assert!(
                call.model
                    .prompt(0)
                    .starts_with("[the user said] go to the next one\n[they speak English]\n\n[A screenshot")
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn an_order_that_says_it_all_needs_no_model() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&[
                "next song",
                "louder",
                "louder",
                "open the calendar",
                "and what plays now",
            ]);
            let call = Call::start(said, ["A song."]).await;
            let done = |line: &str| Ordered::Done(format!("{line} (ok)"));
            let no = Ordered::Failed("Another app has the keys.".into());
            let behind = Ordered::Waits {
                why: "It is open behind their windows.",
                told: "It is open behind your windows.",
            };
            let orders = [done("press nexttrack"), done("press volumeup"), no.clone(), behind];
            call.world.desk.orders.borrow_mut().extend(orders);
            call.hear(speech(600)).await;
            call.hear(quiet(400)).await;
            assert_eq!(call.world.desk.ordered.take(), [""; 0], "they may go on");
            call.hear(quiet(300)).await;
            assert_eq!(call.world.desk.ordered.take(), ["next song"]);
            call.say().await;
            call.say().await;
            assert_eq!(call.news().last(), Some(&says("Another app has the keys.")));
            call.say().await;
            assert_eq!(call.news().last(), Some(&says("It is open behind your windows.")));
            assert_eq!(call.model.turns(), 0);
            call.say().await;
            let told = call.model.prompt(0);
            for note in [
                "[the user said] next song\n\n[user]\n[Dardo note] That is done: press nexttrack (ok).",
                "[Dardo note] That did not work: Another app has the keys.",
                "[Dardo note] It is open behind their windows. They have read that.",
            ] {
                assert!(told.contains(note), "{told}");
            }
        })
        .await;
}

/// The user has one shortcut, and says `words`.
async fn with_a_shortcut<R: Into<Reply>>(
    (says, means): (&str, &str),
    words: &[&str],
    replies: impl IntoIterator<Item = R>,
) -> Call {
    let call = Call::start(ok(words), replies).await;
    let own = SpokenShortcut {
        says: says.into(),
        means: means.into(),
    };
    call.world.desk.shortcuts.set(vec![own], true);
    call
}

#[tokio::test(start_paused = true)]
async fn a_shortcut_is_what_it_stands_for_from_the_first_moment() {
    LocalSet::new()
        .run_until(async {
            let mail = ("mail", "open Gmail and find Ana");
            let call = with_a_shortcut(mail, &["mail", "mail", "mail"], ["Which Ana?", "DONE", "DONE"]).await;
            let desk = &call.world.desk;
            desk.orders
                .borrow_mut()
                .push_back(Ordered::Done("open \"Gmail\" (ok)".into()));
            desk.is_harmless.set(true);
            call.hear(speech(600)).await;
            call.hear(quiet(220)).await;
            assert_eq!(
                desk.ordered.take(),
                ["open Gmail and find Ana"],
                "it waits for nothing else"
            );
            let means = Some("open Gmail and find Ana".into());
            let shown = |complete, goes_on| News::Heard {
                words: "mail".into(),
                means: means.clone(),
                complete,
                goes_on,
                stops: false,
            };
            let news = call.news();
            assert!(news.contains(&shown(false, false)), "they see what they said: {news:?}");
            assert!(news.contains(&shown(true, false)), "{news:?}");
            call.hear(quiet(700)).await;
            // It asked them something, and that may be the answer.
            for goes_on in [false, true] {
                call.say().await;
                assert!(call.news().contains(&shown(true, goes_on)));
                let told = call.model.prompt(call.model.turns() - 1);
                let said = "[the user said] open Gmail and find Ana";
                let word = "Their word was \"mail\", which is their shortcut for \"open Gmail and find Ana\".";
                assert!(told.contains(said) && told.contains(word), "{told}");
            }
        })
        .await;
}

/// While something is under way it was no order, and nothing came of it.
#[tokio::test(start_paused = true)]
async fn a_number_in_the_middle_of_something_comes_with_what_it_means_alone() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["write to Ana", "4", "4 of them"]), ["Which Ana?", "DONE", "DONE"]).await;
            let note = "A number alone goes to that tab of their terminal: tab 4.";
            for is_told in [false, true, false] {
                call.say().await;
                let told = call.model.prompt(call.model.turns() - 1);
                let last = told.rsplit("[the user said]").next().unwrap();
                assert_eq!(last.contains(note), is_told, "{told}");
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_shortcut_can_be_the_answer_to_a_line() {
    LocalSet::new()
        .run_until(async {
            let call = with_a_shortcut(("off it goes", "yes"), &["write to Ana", "off it goes"], [PRESS]).await;
            call.world.desk.ask("may I?");
            call.say().await;
            call.say().await;
            assert_eq!(call.world.desk.answers.take(), [Says::Yes]);
            assert_eq!(call.model.turns(), 1);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn whoever_acts_goes_on_beside_an_order_that_does_nothing_there() {
    LocalSet::new()
        .run_until(async {
            for (is_lesson, rooms) in [(true, 0), (false, 1)] {
                let call = Call::start(ok(&["when I say mail, open Gmail"]), [""; 0]).await;
                let desk = &call.world.desk;
                desk.is_lesson.set(is_lesson);
                desk.orders.borrow_mut().push_back(Ordered::Done("ok".into()));
                call.say().await;
                assert_eq!((desk.ordered.take().len(), desk.rooms.get()), (1, rooms));
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn tells_when_they_fell_silent_and_what_came_of_an_order() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["next song"]), [""; 0]).await;
            let done = Ordered::Done("press nexttrack (ok)".into());
            call.world.desk.orders.borrow_mut().push_back(done);
            call.say().await;
            assert_eq!(
                call.world.desk.notes.take(),
                ["silent for 120 ms", "Ordered(Done(\"press nexttrack (ok)\"))"]
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn whoever_records_it_gets_what_was_understood() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["next song", "what plays"]), ["A song."]).await;
            let mut phrases = call.phrases.follow();
            call.world.desk.is_harmless.set(true);
            let done = Ordered::Done("press nexttrack (ok)".into());
            call.world.desk.orders.borrow_mut().push_back(done);
            call.say().await;
            call.say().await;
            for words in ["next song", "what plays"] {
                assert_eq!(phrases.try_recv().unwrap().words.unwrap(), words);
            }
            assert!(phrases.try_recv().is_err());
        })
        .await;
}

/// After how many milliseconds of silence an order is carried out.
async fn waits_for(ultra_fast: bool, is_harmless: bool) -> u32 {
    let call = Call::start(ok(&["louder"]), ["SILENT"; 0]).await;
    // They change it while they talk with it.
    call.world.desk.is_ultra_fast.set(ultra_fast);
    call.world.desk.is_harmless.set(is_harmless);
    let done = Ordered::Done("press volumeup (ok)".into());
    call.world.desk.orders.borrow_mut().push_back(done);
    call.hear(speech(600)).await;
    let mut waited = 0;
    while call.world.desk.ordered.borrow().is_empty() {
        call.hear(quiet(20)).await;
        waited += 20;
    }
    waited
}

#[tokio::test(start_paused = true)]
async fn ultra_fast_a_harmless_order_waits_for_none_of_it() {
    let waited = async {
        [
            waits_for(false, true).await,
            waits_for(true, true).await,
            waits_for(true, false).await,
        ]
    };
    assert_eq!(LocalSet::new().run_until(waited).await, [200, 120, 500]);
}

#[tokio::test(start_paused = true)]
async fn a_harmless_order_waits_for_less_silence() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["louder", "but only a bit"]), ["SILENT"]).await;
            call.world.desk.is_harmless.set(true);
            let done = Ordered::Done("press volumeup (ok)".into());
            call.world.desk.orders.borrow_mut().push_back(done);
            call.hear(speech(600)).await;
            call.hear(quiet(180)).await;
            assert_eq!(call.world.desk.ordered.take(), [""; 0]);
            call.hear(quiet(60)).await;
            assert_eq!(call.world.desk.ordered.take(), ["louder"]);
            let news = [
                News::Talking(true),
                heard("louder", false),
                News::Talking(false),
                heard("louder", true),
            ];
            assert_eq!(call.news(), news);
            call.say().await;
            let told = call.model.prompt(0);
            assert!(
                told.contains("[the user said] but only a bit\n\n[No screenshot"),
                "{told}"
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn the_name_of_a_button_needs_no_model_where_there_is_one() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["press Save", "press Archive"]), ["DONE"]).await;
            let desk = &call.world.desk;
            desk.finds_in.set(Duration::from_millis(100));
            desk.names
                .borrow_mut()
                .push_back(Ordered::Done("click 10 20 (ok)".into()));
            call.hear(speech(600)).await;
            call.hear(quiet(400)).await;
            assert_eq!(desk.ordered.take(), [""; 0], "they may go on");
            call.hear(quiet(300)).await;
            assert_eq!(desk.ordered.take(), ["press Save"]);
            assert_eq!(call.model.turns(), 0);
            // Nothing on the screen is called so.
            call.say().await;
            assert_eq!(call.model.turns(), 1);
            let told = call.model.prompt(0);
            assert!(
                told.contains("That is done: click 10 20 (ok).") && told.contains("press Archive"),
                "{told}"
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_a_request_begins_with_runs_once_they_have_finished() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["open Safari and find a flight", "open Safari and find a hotel"]);
            let slow = Reply {
                before_first: Duration::from_secs(3),
                ..Reply::from("press cmd+l\nDONE")
            };
            let call = Call::start(said, [slow, Reply::from("DONE")]).await;
            call.world.desk.first.replace(Some("open \"Safari\"".into()));
            call.hear(speech(600)).await;
            call.hear(quiet(400)).await;
            assert_eq!((call.model.turns(), call.lines().len()), (1, 0), "they may go on");
            call.hear(quiet(200)).await;
            assert_eq!(call.lines(), ["open \"Safari\""]);
            // Now it goes on from that, and what is to be done is for the model.
            call.say().await;
            assert_eq!(call.lines(), ["open \"Safari\""]);
            let told = call.model.prompt(1);
            assert!(
                told.starts_with("[what came of your commands]\nopen \"Safari\" (ok)\n\n[the user said] open"),
                "{told}"
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn it_tells_when_it_is_through_with_what_they_said() {
    LocalSet::new()
        .run_until(async {
            for (words, replies) in [
                ("they talk to somebody else", ["SILENT"]),
                ("go to the next one", [PRESS]),
                ("next song", ["DONE"]),
                ("stop", ["DONE"]),
                // Only a noise.
                ("", ["DONE"]),
            ] {
                let call = Call::start(ok(&[words]), replies).await;
                let through = &call.world.desk.through;
                call.hear(speech(600)).await;
                call.hear(quiet(400)).await;
                assert_eq!(through.get(), 0, "{words}: they may go on");
                call.hear(quiet(600)).await;
                assert_eq!(through.get(), 1, "{words}");
                call.hear(quiet(5000)).await;
                assert_eq!(through.get(), 1, "{words}: once");
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn it_is_not_through_while_it_works_or_they_talk_on() {
    LocalSet::new()
        .run_until(async {
            let words = ok(&["fill in the form", "wait, not that one"]);
            let call = Call::start(words, [PRESS, "All right."]).await;
            let desk = &call.world.desk;
            desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert!(desk.is_acting() && desk.through.get() == 0);
            call.hear(speech(600)).await;
            assert!(!desk.is_acting() && desk.through.get() == 0);
            call.hear(quiet(700)).await;
            assert_eq!(desk.through.get(), 1, "with both");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_only_sounds_like_an_order_is_for_the_model() {
    LocalSet::new()
        .run_until(async {
            let unknown = |tried: Option<&str>| Ordered::Unknown {
                why: "nothing by that name".into(),
                tried: tried.map(String::from),
            };
            let said = ok(&["open the internet", "the Ana tab", "next song no, the one before"]);
            let call = Call::start(said, ["DONE", "DONE Which of the two?", "DONE It plays."]).await;
            // It chooses among what there is.
            let tried = "tab \"Ana\" (error: no_tab: Mail: \"Anna\", \"Hannah\")";
            for (n, tried, told) in [
                (
                    0,
                    None,
                    "[the user said] open the internet\n[they speak English]\n\n[A screenshot".into(),
                ),
                (
                    1,
                    Some(tried),
                    format!("[the user said] the Ana tab\n\n[Dardo note] That did not work: {tried}\n\n[A screenshot"),
                ),
            ] {
                call.world.desk.orders.borrow_mut().push_back(unknown(tried));
                call.say().await;
                let prompt = call.model.prompt(n);
                assert!(prompt.starts_with(&told), "{prompt}");
            }
            // It asked, so what they say now is an answer.
            call.world.desk.orders.borrow_mut().push_back(unknown(None));
            call.say().await;
            assert_eq!(call.world.desk.orders.borrow().len(), 1);
            assert_eq!(call.model.turns(), 3);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn words_after_a_pause_change_the_order() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["delete", "delete no, copy the text"]), [PRESS, "Copied."]).await;
            call.hear(speech(600)).await;
            call.hear(quiet(400)).await;
            assert_eq!(call.model.turns(), 1);
            call.say().await;
            assert!(call.lines().is_empty(), "what was said first never ran");
            assert_eq!(call.model.turns(), 2);
            let told = call.model.prompt(1);
            assert!(told.starts_with("[Dardo note] The user was still talking"), "{told}");
            assert!(told.contains("nothing has run for it"), "{told}");
            assert!(
                told.contains("[the user said] delete no, copy the text\n[they speak English]\n\n[A screenshot"),
                "{told}"
            );
            assert_eq!(call.news().last(), Some(&says("Copied.")));
        })
        .await;
}
