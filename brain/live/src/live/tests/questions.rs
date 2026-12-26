use dardo_gate::Matter;
use dardo_planner::How;

use super::*;

#[tokio::test(start_paused = true)]
async fn a_spoken_yes_lets_the_line_run_and_the_work_goes_on() {
    LocalSet::new()
        .run_until(async {
            let answer = [speech(400), quiet(400)];
            for yes in ["Sí, envíalo.", "Sigue."] {
                let call = asked_and_said(&[yes], &answer).await;
                assert_eq!(call.world.desk.answers.take(), [], "they may go on");
                call.hear(quiet(200)).await;
                assert_eq!(call.world.desk.answers.take(), [Says::Yes], "{yes}");
                assert!(!call.world.desk.is_acting());
                assert_eq!(call.model.turns(), 1, "the model has nothing to answer");
                assert_eq!(call.news().last(), Some(&says("All set.")));
            }
        })
        .await;
}

/// It begins like a stop in most languages, and ends nothing but the questions.
#[tokio::test(start_paused = true)]
async fn who_wants_no_more_questions_stops_nothing() {
    LocalSet::new()
        .run_until(async {
            for words in [
                "Stop asking me.",
                "Hör auf zu fragen.",
                "Arrête de me demander.",
                "그만 물어봐.",
            ] {
                let call = asked_and_said(&[words], &[speech(400), quiet(700)]).await;
                let desk = &call.world.desk;
                assert_eq!(desk.answers.take(), [Says::YesToAll(words.into())], "{words}");
                assert_eq!((desk.stops.get(), call.model.turns()), (0, 1), "{words}");
                assert_eq!(call.news().last(), Some(&says("All set.")), "{words}");
            }
        })
        .await;
}

/// It is for the card that they see, and no key for what is behind it. The model hears the no, as when they press the
/// button, and not the word.
#[tokio::test(start_paused = true)]
async fn escape_is_a_no_to_the_line_and_a_key_where_none_waits() {
    LocalSet::new()
        .run_until(async {
            let call = asked_and_said(&["Escape.", "Escape."], &[]).await;
            let desk = &call.world.desk;
            let refused = How::Denied("they said no".into());
            desk.ends.borrow_mut().push_back(Ok(refused));
            let key = Ordered::Done("press escape (ok)".into());
            desk.orders.borrow_mut().push_back(key);
            call.say().await;
            sleep(Duration::from_secs(1)).await;
            assert_eq!(desk.answers.take(), [Says::No]);
            assert_eq!(desk.orders.borrow().len(), 1, "nobody asks what it does as an order");
            assert_eq!(desk.ordered.take(), [""; 0]);
            let told = call.model.prompt(1);
            assert!(told.contains("press tab (denied: they said no)"), "{told}");
            assert!(!told.contains("Escape"), "{told}");
            assert_eq!(call.news().last(), Some(&says("All right.")));
            call.say().await;
            assert_eq!(desk.ordered.take(), ["Escape."]);
            assert_eq!((desk.answers.take(), call.model.turns()), (vec![], 2));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn thanks_are_neither_a_yes_nor_a_no() {
    LocalSet::new()
        .run_until(async {
            let call = asked_and_said(&["Gracias.", "yes"], &[speech(400), quiet(700)]).await;
            assert_eq!(call.world.desk.answers.take(), []);
            assert!(call.world.desk.is_acting(), "it goes on waiting");
            call.say().await;
            assert_eq!(call.world.desk.answers.take(), [Says::Yes]);
            assert_eq!(call.model.turns(), 1);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_add_comes_with_what_is_left_of_the_list() {
    LocalSet::new()
        .run_until(async {
            let said = [
                "show me the cards, pay it and tell Ana",
                "the blue one, and make it dark",
                "stop",
                "is it dark?",
            ];
            let replies = [
                "plan \"Open the cards\" \"Pay it\" \"Tell Ana\"\npress tab\ntick",
                "With which one?",
                "plan \"Pay it\" \"+Make it dark\" \"Tell Ana\"\npress down\ntick\npress up\ntick",
                "What do I tell her?",
                "DONE It is.",
            ];
            let call = Call::start(ok(&said), replies).await;
            for _ in 0..2 {
                call.say().await;
                // It looks at what came of it.
                sleep(Duration::from_secs(5)).await;
            }
            assert!(!call.model.prompt(0).contains("the list"));
            let note = format!("[Dardo note] Still on the list: \"Pay it\", \"Tell Ana\". {ASKED}");
            let told = call.model.prompt(2);
            let all = format!("[the user said] the blue one, and make it dark\n\n{note}\n\n[");
            assert!(told.starts_with(&all), "{told}");
            let all = plan(&["Open the cards", "Pay it", "+Make it dark", "Tell Ana"], 3);
            let waits = Plan {
                waits: true,
                ..all.clone()
            };
            let seen = [News::Plan(all), says("What do I tell her?"), News::Plan(waits)];
            assert!(call.news().ends_with(&seen), "it waits for another word of theirs");
            call.say().await;
            let gone = News::Plan(Plan::default());
            assert_eq!(call.news().last(), Some(&gone), "it stops with all the rest");
            call.say().await;
            let told = call.model.prompt(4);
            assert!(told.contains("is it dark?") && !told.contains("the list"), "{told}");
        })
        .await;
}

/// They want other things now, and nobody comes back to the rest of the first one.
#[tokio::test(start_paused = true)]
async fn they_are_asked_once_about_what_is_left() {
    LocalSet::new()
        .run_until(async {
            let said = [
                "pay it, and show me the cards",
                "make it dark",
                "next page",
                "is it dark?",
            ];
            let replies = [
                "plan \"Open the cards\" \"Pay it\"\npress tab\ntick",
                "With which one?",
                "press down\nDONE It is dark.",
                "press up\nDONE Here it is.",
                "DONE It is.",
            ];
            let call = Call::start(ok(&said), replies).await;
            for _ in said {
                call.say().await;
                sleep(Duration::from_secs(5)).await;
            }
            assert_eq!(call.model.turns(), 5, "nobody asks it for the rest");
            let told = call.model.prompt(2);
            let note = format!("[Dardo note] Still on the list: \"Pay it\". {ASKED}");
            assert!(
                told.starts_with(&format!("[the user said] make it dark\n\n{note}\n\n[")),
                "{told}"
            );
            let told = [call.model.prompt(3), call.model.prompt(4)].concat();
            assert!(!told.contains("the list"), "{told}");
            let news = call.news();
            let place = |one: News| news.iter().position(|news| *news == one);
            let (gone, dark) = (place(News::Plan(Plan::default())), place(says("It is dark.")));
            assert!(gone.is_some() && gone < dark, "{news:?}");
        })
        .await;
}

/// Nobody can tell what becomes of the rest before it has heard them out.
#[tokio::test(start_paused = true)]
async fn what_they_say_while_it_works_leaves_the_list_open() {
    LocalSet::new()
        .run_until(async {
            let said = ["pay it, and show me the cards", "the blue one", "tell Ana as well"];
            let replies = [
                "plan \"Open the cards\" \"Pay it\"\npress tab\ntick",
                "With which one?",
                "press down\ntick\nDONE Paid.",
                "DONE Both.",
            ];
            let call = Call::start(ok(&said), replies).await;
            call.say().await;
            sleep(Duration::from_secs(5)).await;
            call.world.desk.takes.set(Duration::from_secs(60));
            call.say().await;
            call.say().await;
            let told = call.model.prompt(3);
            let note = format!("[Dardo note] Still on the list: \"Pay it\". {MORE}");
            assert!(told.contains(INTERRUPTED) && told.contains(&note), "{told}");
        })
        .await;
}

/// "Sí" alone can be heard as "Step.", "¿Qué?" or "Siguiente.".
#[tokio::test(start_paused = true)]
async fn a_word_that_is_no_answer_takes_no_question_back() {
    LocalSet::new()
        .run_until(async {
            let once = [speech(400), quiet(700)];
            for (heard, told) in [
                ("Step.", "I heard “Step”. Yes or no?"),
                ("¿Qué?", "I heard “Qué”. Yes or no?"),
                // A yes in German and a laugh in Spanish.
                ("Ja.", "I heard “Ja”. Yes or no?"),
            ] {
                let call = asked_and_said(&[heard, "yes"], &once).await;
                assert_eq!(call.news().last(), Some(&News::NotThat(told.into())));
                let desk = &call.world.desk;
                assert_eq!((desk.answers.take(), desk.is_acting()), (vec![], true), "{heard}");
                assert_eq!(call.model.turns(), 1, "nobody else has to understand it");
                call.say().await;
                assert_eq!(desk.answers.take(), [Says::Yes], "{heard}");
                assert_eq!(call.news().last(), Some(&says("All set.")));
            }
        })
        .await;
}

/// Their ears write down an English "no" as a yes, in Greek.
#[tokio::test(start_paused = true)]
async fn who_speaks_another_language_is_told_the_words_of_theirs() {
    LocalSet::new()
        .run_until(async {
            let greek = Tongue::chosen("el", &[]);
            let texts = greek.texts();
            let to_pay = texts.writing.quoted("ναι, πλήρωσέ το");
            for (matter, which) in [
                (Matter::Line, texts.asks.yes_or_no("όχι", "Ναι")),
                (Matter::Money, texts.asks.to_pay(&to_pay)),
            ] {
                let told = texts.asks.heard(&texts.writing.quoted("Βήμα"), &which);
                let heard = ScriptedRecognizer::new(ok(&["Γράψε στην Άννα.", "Βήμα."]));
                let call = Call::told_in(greek, heard, [PRESS, "DONE All right."]).await;
                call.world.desk.asks("may I?", false, matter);
                call.say().await;
                call.say().await;
                assert_eq!(call.news().last(), Some(&News::NotThat(told)));
                assert!(call.world.desk.is_acting(), "it goes on waiting");
            }
        })
        .await;
}

/// The question itself says what to say then. The model hears nothing of it, and the line
/// goes on waiting.
#[tokio::test(start_paused = true)]
async fn money_goes_by_a_yes_that_says_so_and_by_no_other() {
    LocalSet::new()
        .run_until(async {
            for (heard, told, lets_it_go) in [
                ("Vale.", None, "Sí, paga."),
                ("Sí.", None, "Adelante con el pago."),
                ("Sí, envíalo.", None, "Sipaga."),
                ("Yes.", None, "Go ahead and pay."),
                ("Step.", Some("I heard “Step”. To pay, say “yes, pay”"), "Yes, pay."),
            ] {
                let call = Call::start(ok(&["write to Ana", heard, lets_it_go]), [PRESS, "DONE Paid."]).await;
                let desk = &call.world.desk;
                desk.asks("Pay $5? Say “yes, pay”", false, Matter::Money);
                call.say().await;
                call.news();
                call.say().await;
                assert_eq!((desk.answers.take(), desk.is_acting()), (vec![], true), "{heard}");
                let says = call.news().into_iter().filter_map(|news| match news {
                    News::Says(words) | News::NotThat(words) => Some(words),
                    _ => None,
                });
                assert_eq!(says.collect::<Vec<_>>(), Vec::from_iter(told), "{heard}");
                call.say().await;
                assert_eq!(desk.answers.take(), [Says::Yes], "{lets_it_go}");
                assert_eq!(call.model.turns(), 1, "nobody else has to understand it");
            }
        })
        .await;
}

/// They can wait for half an hour, and he goes on talking. A yes after that may be to
/// something else, and so may one word that nobody understood.
#[tokio::test(start_paused = true)]
async fn the_messages_of_a_job_wait_while_they_talk_of_something_else() {
    for (says, talked_since, answers, is_for_the_model) in [
        ("sí", false, vec![Says::Yes], false),
        ("step", false, vec![], false),
        ("¿cuántos?", false, vec![], true),
        ("bórralos", false, vec![], true),
        // They are asked once more.
        ("sí", true, vec![], false),
        ("step", true, vec![], true),
        ("sí, envíalos", true, vec![Says::Yes], false),
        ("no", true, vec![Says::No], false),
    ] {
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&["write to them", says]), ["delegate \"write\"\nDONE", "DONE"]).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                desk.asks("Shall I send them?", false, Matter::Messages { talked_since });
                call.say().await;
                assert_eq!(desk.answers.take(), answers, "{says} {talked_since}");
                let turns = 1 + usize::from(is_for_the_model);
                assert_eq!(call.model.turns(), turns, "{says} {talked_since}");
                let news = call.news();
                let was_told = news.iter().any(|news| matches!(news, News::NotThat(_)));
                assert_eq!(was_told, says == "step" && !talked_since, "{news:?}");
            })
            .await;
    }
}

/// They leave one of them out first, and see the list without him.
#[tokio::test(start_paused = true)]
async fn one_spoken_yes_is_for_a_whole_list_of_messages() {
    LocalSet::new()
        .run_until(async {
            let said = ["di a cada uno que me mudo", "a Theo no", "sí"];
            let replies = [
                "messages \"Nora: la casa\" \"Theo: la casa\" \"Ada: la casa\"",
                "messages \"Nora: la casa\" \"Ada: la casa\"\npress tab",
                "tick 1\npress down",
                "tick 2\nDONE Hecho.",
            ];
            let call = Call::start(ok(&said), replies).await;
            for _ in said {
                assert!(call.lines().is_empty(), "none goes out before their yes");
                call.say().await;
            }
            sleep(Duration::from_secs(9)).await;
            let desk = &call.world.desk;
            assert_eq!(desk.lists.take(), [vec!["Nora", "Theo", "Ada"], vec!["Nora", "Ada"]]);
            assert_eq!(desk.answers.take(), [Says::Yes]);
            assert_eq!(call.lines(), ["press tab", "press down"]);
            assert!(call.model.prompt(1).contains("[the user said] a Theo no"));
            let news = call.news();
            assert!(news.contains(&says("2 de 2 mensajes enviados. Hecho.")), "{news:?}");
        })
        .await;
}

/// Whatever it is about: they want something else.
#[tokio::test(start_paused = true)]
async fn a_word_that_asks_for_something_takes_the_question_back() {
    LocalSet::new()
        .run_until(async {
            for (heard, is_order) in [
                ("Louder.", true),
                ("200.", false),
                ("先问我。", false),
                ("No.", false),
                ("The other.", false),
            ] {
                let said = ok(&["write to Ana", heard]);
                let call = Call::start(said, [PRESS, "DONE All right."]).await;
                let desk = &call.world.desk;
                desk.ask("may I?");
                call.say().await;
                if is_order {
                    desk.orders
                        .borrow_mut()
                        .push_back(Ordered::Done("press volumeup (ok)".into()));
                }
                call.say().await;
                let told = call.model.prompt(1);
                assert!(
                    told.contains(&format!("[the user said] {heard}\n")) && told.contains(HELD_BACK),
                    "{told}"
                );
                assert_eq!(desk.answers.take(), [], "{heard}");
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn anything_but_a_yes_takes_the_question_back() {
    LocalSet::new()
        .run_until(async {
            let once = [speech(400), quiet(700)];
            let twice = [speech(400), quiet(400), speech(600), quiet(700)];
            for (said, sounds) in [
                (&["no, wait"][..], &once[..]),
                (&["yes", "yes, but change the date"], &twice),
            ] {
                let call = asked_and_said(said, sounds).await;
                assert_eq!(call.world.desk.answers.take(), [], "{said:?}");
                let told = call.model.prompt(1);
                let words = format!("[the user said] {}\n", said.last().unwrap());
                let line = "press tab (not run: the user was asked about it, and said something else)";
                assert!(told.contains(line) && told.contains(&words), "{told}");
                assert!(told.contains(HELD_BACK), "{told}");
                let news = call.news();
                let held_back = news.iter().position(|news| *news == News::HeldBack);
                let goes_on = |news: &News| matches!(news, News::Heard { goes_on: true, .. });
                let heard = news.iter().position(goes_on);
                assert!(held_back.is_some() && held_back < heard, "{news:?}");
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_yes_that_was_stopped_is_none() {
    LocalSet::new()
        .run_until(async {
            let call = asked_and_said(&["yes", "fine"], &[speech(400), quiet(300)]).await;
            call.live.stop();
            call.hear(quiet(700)).await;
            assert_eq!(call.world.desk.answers.take(), []);
            call.say().await;
            assert!(call.model.prompt(1).contains("[the user said] fine"));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_yes_is_for_what_they_were_asked_when_they_began_to_talk() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["write to Ana", "yes", "yes"]);
            let call = Call::start(said, ["press tab\npress enter\nDONE"]).await;
            let desk = &call.world.desk;
            desk.takes.set(Duration::from_millis(100));
            desk.ask("may I press tab?");
            call.say().await;
            assert_eq!(call.lines(), ["press tab"]);
            call.hear(speech(400)).await;
            // They click on it, too, and the next line asks something else.
            desk.asks.take();
            call.hear(quiet(40)).await;
            assert_eq!(call.lines(), ["press tab", "press enter"]);
            desk.ask("may I press enter?");
            call.hear(quiet(700)).await;
            assert_eq!(desk.answers.take(), []);
            assert!(desk.is_acting(), "it goes on waiting");
            call.say().await;
            assert_eq!(desk.answers.take(), [Says::Yes]);
            assert_eq!(call.model.turns(), 1);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_add_to_a_yes_is_not_lost_once_the_line_has_run() {
    LocalSet::new()
        .run_until(async {
            let words = "yes, but change the date";
            let call = asked_and_said(&["yes", words], &[speech(400), quiet(200)]).await;
            // They clicked on it, too.
            call.world.desk.asks.take();
            call.hear(quiet(100)).await;
            assert!(!call.world.desk.is_acting());
            call.news();
            call.say().await;
            assert!(call.model.prompt(1).contains(&format!("[the user said] {words}")));
            assert!(call.news().contains(&News::Heard {
                words: words.into(),
                means: None,
                complete: true,
                goes_on: false,
                stops: false,
            }));
        })
        .await;
}

/// Live has nothing to do itself then. A line that goes by itself stops at
/// anything but a yes, and the job hears what it was.
#[tokio::test(start_paused = true)]
async fn a_job_that_was_handed_over_hears_what_they_say_to_its_line() {
    for (says, waits, goes) in [
        ("yes", Some(Says::Yes), Some(Says::Yes)),
        ("no", Some(Says::No), Some(Says::No)),
        ("no, wait", Some(Says::No), Some(Says::No)),
        ("escape", Some(Says::No), Some(Says::No)),
        ("go on", Some(Says::Yes), Some(Says::Yes)),
        ("", None, None),
        ("thanks", None, None),
        // Nobody knows whether it was a no.
        ("step", None, Some(Says::Else("step".into()))),
        // It stops the job, and everything else.
        ("cancel", None, None),
        ("save it first", None, Some(Says::Else("save it first".into()))),
    ] {
        for (goes_by_itself, answers) in [(false, waits), (true, goes)] {
            LocalSet::new()
                .run_until(async {
                    let call = Call::start(ok(&["write to Ana", says]), ["delegate \"write\"\nDONE", "DONE"]).await;
                    let desk = &call.world.desk;
                    desk.jobs_take.set(Duration::from_secs(60));
                    call.say().await;
                    match goes_by_itself {
                        true => desk.announce("I press enter"),
                        false => desk.ask("may I press enter?"),
                    }
                    call.say().await;
                    let is_none = answers.is_none() && ["thanks", "step"].contains(&says);
                    let is_answer = answers.is_some() || is_none;
                    assert_eq!(desk.answers.take().pop(), answers, "{says}");
                    let news = call.news();
                    let told = news.contains(&News::Answered(says.into()));
                    assert_eq!(told, is_answer, "{says}: the user reads what was heard");
                    // "Yes or no?" is for what waits for a yes. Beside a countdown nobody has to answer.
                    let is_asked_again = news.iter().any(|news| matches!(news, News::NotThat(_)));
                    assert_eq!(is_asked_again, is_none && !goes_by_itself, "{says}: {news:?}");
                    assert_eq!(desk.stops.get(), usize::from(says == "cancel"), "{says}");
                    let is_for_the_model = says == "save it first" && !is_answer;
                    assert_eq!(call.model.turns(), 1 + usize::from(is_for_the_model), "{says}");
                })
                .await;
        }
    }
}

/// The model hears it as well when it asked something itself, when it was
/// at work, and when they had begun before the line was there. It had no
/// line of its own that waited.
#[tokio::test(start_paused = true)]
async fn what_they_say_to_the_model_stops_the_line_of_a_job() {
    for (reply, takes, began) in [
        ("DONE It is on its way. Which song next?", 0, false),
        ("task \"call Ana\"\nDONE", 5, false),
        ("DONE", 0, true),
    ] {
        LocalSet::new()
            .run_until(async {
                let said = ok(&["write to Ana", "and a task for that", "the second one", "no"]);
                let reply = Reply {
                    deltas: reply.split_inclusive('\n').map(Into::into).collect(),
                    between: Duration::from_secs(takes),
                    ..Reply::default()
                };
                let replies = ["delegate \"write\"\nDONE".into(), reply, "DONE".into(), "DONE".into()];
                let call = Call::start(said, replies).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                call.say().await;
                if began {
                    call.hear(speech(300)).await;
                }
                desk.announce("I press enter");
                call.say().await;
                let words = "the second one";
                assert_eq!(desk.answers.take(), [Says::Else(words.into())], "{takes} {began}");
                let told = call.model.prompt(2);
                assert!(told.contains("[the user said] the second one"), "{told}");
                assert!(!told.contains(HELD_BACK) && !told.contains("not run"), "{told}");
                assert!(!call.news().contains(&News::HeldBack));
                // No question of theirs is left, so this is only for it.
                call.say().await;
                assert_eq!((desk.answers.take(), call.model.turns()), (vec![], 4));
            })
            .await;
    }
}

/// Nobody knows what they said, so it may have been a no.
#[tokio::test(start_paused = true)]
async fn what_nobody_understood_is_no_yes_to_the_line_of_a_job() {
    LocalSet::new()
        .run_until(async {
            let said = [Ok("write to Ana".to_owned()), Err(SpeechError::Network)];
            let call = Call::start(said, ["delegate \"write\"\nDONE"]).await;
            let desk = &call.world.desk;
            desk.jobs_take.set(Duration::from_secs(60));
            call.say().await;
            desk.announce("I press enter");
            call.say().await;
            assert_eq!(desk.answers.take(), [Says::Else(NOT_UNDERSTOOD.into())]);
        })
        .await;
}

/// They want nobody to listen, and that is no yes.
#[tokio::test(start_paused = true)]
async fn mute_stops_the_line_of_a_job_too() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["write to Ana", "mute"]), ["delegate \"write\"\nDONE"]).await;
            let desk = &call.world.desk;
            desk.jobs_take.set(Duration::from_secs(60));
            call.say().await;
            desk.announce("I press enter");
            call.say().await;
            assert_eq!(desk.answers.take(), [Says::Else("mute".into())]);
            assert!(call.news().contains(&News::Muted));
        })
        .await;
}

/// Such as one that they typed.
#[tokio::test(start_paused = true)]
async fn a_yes_after_a_stop_stops_nothing() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["stop", "yes"]), [""; 0]).await;
            let desk = &call.world.desk;
            call.say().await;
            desk.ask("may I press enter?");
            call.say().await;
            assert_eq!((desk.answers.take(), desk.stops.get()), (vec![Says::Yes], 1));
        })
        .await;
}

/// Whether it is for the model or for the job, only they know. What waits
/// for a yes goes on waiting.
#[tokio::test(start_paused = true)]
async fn an_answer_to_the_model_is_none_to_the_line_of_a_job() {
    for (says, by_itself, answers) in [
        ("yes", false, &[][..]),
        ("yes", true, &[]),
        ("no", false, &[]),
        ("no", true, &[Says::No]),
    ] {
        LocalSet::new()
            .run_until(async {
                let replies = ["delegate \"write\"\nDONE I am on it. Shall I open the notes?", "DONE"];
                let call = Call::start(ok(&["write to Ana", says]), replies).await;
                let desk = &call.world.desk;
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                match by_itself {
                    true => desk.announce("I press enter"),
                    false => desk.ask("may I press enter?"),
                }
                call.say().await;
                assert_eq!(desk.answers.take(), answers, "{says} {by_itself}");
                let told = call.model.prompt(1);
                assert!(told.contains(&format!("[the user said] {says}")), "{told}");
            })
            .await;
    }
}

/// It is for the card that they see, also when a word of theirs stands for it. What the model has asked them goes on
/// waiting.
#[tokio::test(start_paused = true)]
async fn escape_is_for_the_line_of_a_job_when_the_model_has_asked_them_something_too() {
    for (says, by_itself) in [("escape", false), ("escape", true), ("off with it", false)] {
        LocalSet::new()
            .run_until(async {
                let replies = ["delegate \"write\"\nDONE I am on it. Shall I open the notes?", "DONE"];
                let call = Call::start(ok(&["write to Ana", says, "yes"]), replies).await;
                let desk = &call.world.desk;
                let own = SpokenShortcut {
                    says: "off with it".into(),
                    means: "escape".into(),
                };
                desk.shortcuts.set(vec![own], true);
                desk.jobs_take.set(Duration::from_secs(60));
                call.say().await;
                desk.asks("may I press enter?", by_itself, Matter::Line);
                call.say().await;
                assert_eq!(desk.answers.take(), [Says::No], "{says} {by_itself}");
                assert_eq!(call.model.turns(), 1, "{says} {by_itself}");
                call.say().await;
                let told = call.model.prompt(1);
                assert!(
                    told.contains("[the user said] yes") && !told.contains("escape"),
                    "{told}"
                );
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_cough_is_no_answer() {
    LocalSet::new()
        .run_until(async {
            let sounds = [speech(400), quiet(700)];
            let call = asked_and_said(&["(cough)", "yes"], &sounds).await;
            assert!(call.world.desk.is_acting() && call.world.desk.question().is_some());
            call.say().await;
            assert_eq!(call.world.desk.answers.take(), [Says::Yes]);
        })
        .await;
}
