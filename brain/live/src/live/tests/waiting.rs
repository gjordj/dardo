use super::*;

#[tokio::test(start_paused = true)]
async fn what_they_say_without_internet_is_one_request_once_it_is_back() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "and answer Ana"]), [PRESS]).await;
            call.loses_internet().await;
            call.hear(speech(600)).await;
            call.hear(quiet(400)).await;
            assert_eq!(call.news().pop(), Some(heard("open the mail", false)), "they may go on");
            call.hear(quiet(200)).await;
            assert_eq!(call.news().pop(), Some(says(ENGLISH.meanwhile.offline)));
            call.hear(quiet(60_000)).await;
            call.say().await;
            let news = call.news();
            assert!(!news.contains(&says(ENGLISH.meanwhile.offline)), "once is enough");
            let more = News::Heard {
                words: "and answer Ana".into(),
                means: None,
                complete: true,
                goes_on: true,
                stops: false,
            };
            assert!(news.contains(&more), "{news:?}");
            call.hear(quiet(60_000)).await;
            assert_eq!((call.model.turns(), call.world.desk.through.get()), (0, 0));
            call.world.online.set(true);
            call.hear(quiet(40)).await;
            let both = format!("[the user said] open the mail\n[they speak English]\n\n[user]\n[the user said] and answer Ana\n\n{WAITED}");
            let told = call.model.prompt(0);
            assert!(told.contains(&both), "{told}");
            assert_eq!((call.model.turns(), call.lines()), (1, vec!["press tab".to_owned()]));
            assert_eq!(call.world.desk.through.get(), 1, "with both");
        })
        .await;
}

/// It comes back while they still talk.
#[tokio::test(start_paused = true)]
async fn nothing_begins_over_their_words_when_the_internet_is_back() {
    for (more, both) in [("and answer Ana", true), ("(cough)", false)] {
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&["open the mail", more]), [PRESS]).await;
                call.loses_internet().await;
                call.say().await;
                call.hear(speech(300)).await;
                call.world.online.set(true);
                call.hear(speech(600)).await;
                assert_eq!(call.model.turns(), 0, "{more}");
                call.hear(quiet(700)).await;
                assert_eq!((call.model.turns(), call.lines().len()), (1, 1), "{more}");
                let told = call.model.prompt(0);
                assert!(told.contains("[the user said] open the mail"), "{told}");
                assert_eq!(told.contains("[the user said] and answer Ana"), both, "{told}");
                assert!(told.contains(WAITED) && !told.contains("interrupted"), "{told}");
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn only_a_stop_ends_what_waits_for_the_internet() {
    for (then, turns) in [
        (Some(Ok("(cough)")), 1),
        // Nobody knows what they said then.
        (Some(Err(SpeechError::Status(500))), 1),
        (Some(Ok("stop")), 0),
        // With a key.
        (None, 0),
    ] {
        LocalSet::new()
            .run_until(async {
                let words = then.clone().map(|words| words.map(String::from));
                let said = ok(&["delete the last mail"]).into_iter().chain(words);
                let call = Call::start(said, [PRESS, "SILENT"]).await;
                call.loses_internet().await;
                call.say().await;
                match then {
                    Some(_) => call.say().await,
                    None => call.live.stop(),
                }
                call.hear(quiet(60_000)).await;
                call.world.online.set(true);
                call.hear(quiet(1000)).await;
                assert_eq!((call.model.turns(), call.lines().len()), (turns, turns), "{then:?}");
                // That was all of it.
                call.say().await;
                assert_eq!(call.model.turns(), turns, "{then:?}: only a noise");
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn what_needs_no_model_is_done_while_a_request_waits() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "louder", "next song"]), [PRESS]).await;
            call.loses_internet().await;
            call.say().await;
            call.news();
            let desk = &call.world.desk;
            let done = Ordered::Done("press volumeup (ok)".into());
            let failed = Ordered::Failed("Another app has the keys.".into());
            desk.orders.borrow_mut().extend([done, failed]);
            call.say().await;
            assert_eq!(desk.ordered.take(), ["louder"]);
            assert!(!call.news().contains(&says(ENGLISH.meanwhile.offline)), "it is done");
            call.say().await;
            assert_eq!(desk.ordered.take(), ["next song"]);
            assert_eq!(call.news().pop(), Some(says("Another app has the keys.")));
            assert_eq!((call.model.turns(), desk.through.get()), (0, 0));
            call.world.online.set(true);
            call.hear(quiet(40)).await;
            let told = call.model.prompt(0);
            for part in [
                "[the user said] open the mail",
                "[Dardo note] That is done: press volumeup (ok).",
                "[Dardo note] That did not work: Another app has the keys.",
            ] {
                assert!(told.contains(part), "{told}");
            }
            assert_eq!((call.model.turns(), call.lines()), (1, vec!["press tab".to_owned()]));
        })
        .await;
}

/// The first letter of this reply comes after so many seconds.
fn late(seconds: u64, reply: &str) -> Reply {
    Reply {
        before_first: Duration::from_secs(seconds),
        ..Reply::from(reply)
    }
}

#[tokio::test(start_paused = true)]
async fn who_waits_long_for_the_model_hears_that_they_were_heard() {
    for (words, tongue) in [("open the mail", Tongue::ENGLISH), ("abre el correo", Tongue::SPANISH)] {
        let told = tongue.texts().meanwhile.slow;
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&[words]), [late(9, "press tab"), late(9, "DONE All set.")]).await;
                call.say().await;
                call.hear(quiet(5700)).await;
                let news = call.news();
                assert!(!news.iter().any(|news| matches!(news, News::Says(_))), "{news:?}");
                call.hear(quiet(200)).await;
                assert_eq!(call.news(), [says(told)]);
                call.hear(quiet(3000)).await;
                assert_eq!((call.news(), call.lines()), (vec![], vec!["press tab".to_owned()]));
                // In the middle of it, too.
                call.hear(quiet(12_000)).await;
                assert_eq!(call.news(), [says(told), says("All set.")]);
            })
            .await;
    }
}

/// Their words were written down wrong. The model reads them as they are, and hears what
/// they speak where the words do not say something else.
#[tokio::test(start_paused = true)]
async fn who_has_no_spanish_on_their_computer_is_told_nothing_in_it() {
    for (words, model_reads) in [
        ("Abre Las Vegas.", "[the user said] Abre Las Vegas.\n\n"),
        ("Sí.", "[the user said] Sí.\n[they speak English]\n\n"),
        ("Safari.", "[the user said] Safari.\n[they speak English]\n\n"),
    ] {
        LocalSet::new()
            .run_until(async {
                let heard = ScriptedRecognizer::new(ok(&[words]));
                let call = Call::told_in(Tongue::ONLY_ENGLISH, heard, [late(9, "DONE")]).await;
                call.say().await;
                call.hear(quiet(5900)).await;
                assert_eq!(call.news().pop(), Some(says(ENGLISH.meanwhile.slow)), "{words}");
                call.hear(quiet(4000)).await;
                let prompt = call.model.prompt(0);
                assert!(prompt.starts_with(model_reads), "{prompt}");
            })
            .await;
    }
}

/// In the settings, while the conversation goes on.
#[tokio::test(start_paused = true)]
async fn what_they_are_told_next_is_in_the_language_that_they_choose_meanwhile() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["open the mail", "and the calendar", "Step."]);
            let call = Call::start(said, [late(9, "DONE Here it is."), late(9, PRESS)]).await;
            call.say().await;
            call.hear(quiet(6000)).await;
            assert_eq!(call.news().pop(), Some(says(ENGLISH.meanwhile.slow)));
            call.hear(quiet(4000)).await;
            assert_eq!(call.news().pop(), Some(says("Here it is.")));

            let (desk, german) = (&call.world.desk, Tongue::chosen("de", &[]));
            let texts = german.texts();
            desk.tongue.set(german);
            call.say().await;
            call.hear(quiet(6000)).await;
            assert_eq!(call.news().pop(), Some(says(texts.meanwhile.slow)));
            desk.ask("may I?");
            call.hear(quiet(4000)).await;
            assert!(desk.is_acting(), "it waits for a yes");
            call.say().await;
            let which = texts.asks.yes_or_no("nein", "Ja");
            let told = texts.asks.heard(&texts.writing.quoted("Step"), &which);
            assert_eq!(call.news().last(), Some(&News::NotThat(told)));
        })
        .await;
}

/// It has to start first.
#[tokio::test(start_paused = true)]
async fn a_model_that_is_not_there_yet_is_a_slow_one() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail"]), [PRESS]).await;
            let there = tokio::time::Instant::now() + Duration::from_secs(10);
            call.model.starts.set(Some(there));
            call.say().await;
            call.hear(quiet(6000)).await;
            assert_eq!(call.news().pop(), Some(says(ENGLISH.meanwhile.slow)));
            call.hear(quiet(3000)).await;
            assert_eq!(call.lines(), ["press tab"]);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_say_to_a_slow_model_is_one_request_with_the_rest() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(
                ok(&["open the mail", "and answer Ana"]),
                [late(60, PRESS), PRESS.into()],
            )
            .await;
            call.say().await;
            call.hear(quiet(7000)).await;
            call.say().await;
            let told = call.model.prompt(1);
            let both = format!("{LATE}\n\n[the user said] open the mail\n[they speak English]\n\n[the user said] and answer Ana\n\n{WAITED}");
            assert!(told.contains(&both), "{told}");
            assert_eq!((call.model.turns(), call.lines()), (2, vec!["press tab".to_owned()]));
            assert_eq!(call.world.desk.through.get(), 1, "with both");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_noise_breaks_no_slow_reply_off() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "(cough)"]), [late(10, PRESS)]).await;
            call.say().await;
            call.hear(quiet(7000)).await;
            call.say().await;
            call.hear(quiet(3000)).await;
            assert_eq!((call.model.turns(), call.lines()), (1, vec!["press tab".to_owned()]));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_needs_no_model_waits_for_no_slow_one() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "louder"]), [late(60, PRESS), PRESS.into()]).await;
            call.say().await;
            call.hear(quiet(7000)).await;
            let desk = &call.world.desk;
            desk.orders
                .borrow_mut()
                .push_back(Ordered::Done("press volumeup (ok)".into()));
            call.say().await;
            assert_eq!(desk.ordered.take(), ["louder"]);
            let told = call.model.prompt(1);
            for part in [
                "[the user said] open the mail",
                "[Dardo note] That is done: press volumeup (ok).",
                WAITED,
            ] {
                assert!(told.contains(part), "{told}");
            }
            assert_eq!((call.model.turns(), call.lines()), (2, vec!["press tab".to_owned()]));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_stop_ends_what_waits_for_a_slow_model() {
    for by_voice in [true, false] {
        LocalSet::new()
            .run_until(async {
                let said = ok(&["delete the last mail", if by_voice { "stop" } else { "fine" }, "fine"]);
                let call = Call::start(said, [late(60, PRESS), "SILENT".into(), "SILENT".into()]).await;
                call.say().await;
                call.hear(quiet(7000)).await;
                match by_voice {
                    true => call.say().await,
                    false => call.live.stop(),
                }
                call.hear(quiet(60_000)).await;
                assert_eq!((call.model.turns(), call.lines()), (1, vec![]), "{by_voice}");
                call.say().await;
                let told = call.model.prompt(1);
                let stopped = told.find("Everything was stopped.").expect(told.as_str());
                assert!(
                    told.find("[the user said] delete the last mail").unwrap() < stopped,
                    "{told}"
                );
                assert!(!told.contains(WAITED), "{told}");
            })
            .await;
    }
}
