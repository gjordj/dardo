use super::*;

#[tokio::test(start_paused = true)]
async fn a_failed_command_gets_another_reply_even_after_done() {
    let world = World::new();
    world.desk.ends.borrow_mut().push_back(Ok(How::Denied("no".into())));
    let model = ScriptedModel::new(["click 1 1\npress enter\nMm.\nDONE Hecho.", "I could not."]);
    answer(&world, &model, "delete everything", true).await;
    assert_eq!(
        *world.desk.lines.borrow(),
        ["click 1 1"],
        "what was to follow does not run"
    );
    assert_eq!(*world.desk.news.borrow(), [says("I could not.")]);
    let told = model.prompt(1);
    assert!(
        told.contains("\nclick 1 1 (denied: no)\npress enter (not run: the one before it did not finish)\n"),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn never_says_that_it_is_done_when_it_is_not() {
    let world = World::new();
    let ends = [Ok(How::Ran), Ok(How::Failed("it is still there".into()))];
    world.desk.ends.borrow_mut().extend(ends);
    let model = ScriptedModel::new([
        "type \"Hola\"\nEscrito.",
        "Un momento.\npress enter\nEnviado a Ana.",
        "click 1 1\nDONE Enviado a Ana.",
    ]);
    answer(&world, &model, "tell Ana hello", true).await;
    let shown = ["Escrito.", "Un momento.", "Enviado a Ana."].map(says);
    assert_eq!(*world.desk.news.borrow(), shown);
    assert!(!model.prompt(1).contains(NOT_SHOWN));
    let told = model.prompt(2);
    let came = "\npress enter (error: it is still there)";
    assert!(told.contains(&format!("{came}\n\n{NOT_SHOWN}\n\n")), "{told}");
}

/// The program in the terminal is busy. Whatever comes next runs, and only
/// the words wait.
#[tokio::test(start_paused = true)]
async fn never_says_that_it_was_sent_while_it_waits_to_be_read() {
    for (first, second, lines) in [
        ("press enter\nEnviado.", "", 1),
        ("press enter\nclick 1 1\nDONE Enviado.", "", 2),
        ("press enter\nDONE", "", 1),
        (
            "press enter\nfailed \"Enviado, pero sin la foto.\" \"Adjuntarla\"",
            "",
            1,
        ),
        // It looks first, and says it then.
        ("press enter", "Enviado.", 1),
    ] {
        let world = World::new();
        world.desk.unread.set(Some(Unread::Queued));
        let replies = [first, second, "Está en la cola."].into_iter();
        let model = ScriptedModel::new(replies.filter(|reply| !reply.is_empty()));
        answer(&world, &model, "tell it to stop", true).await;
        assert_eq!(*world.desk.news.borrow(), [says("Está en la cola.")], "{first}");
        assert_eq!(world.desk.lines.borrow().len(), lines, "{first}");
        let told = model.prompt(model.turns() - 1);
        assert!(told.contains("[Dardo note] Claude Code is busy: "), "{told}");
        assert!(told.contains(NOT_TOLD), "{told}");
    }
    // Whoever only acts, or says nothing, asks nobody.
    let world = World::new();
    world.desk.unread.set(Some(Unread::Queued));
    let model = ScriptedModel::new(["press enter", "SILENT"]);
    answer(&world, &model, "tell it to stop", true).await;
    assert!(world.desk.unread.get().is_some());
}

/// A click that went well is no reason to say so. The page is.
#[tokio::test(start_paused = true)]
async fn never_says_that_it_is_paid_before_it_has_looked() {
    for first in ["click 1 1\nDONE Pagado.", "click 1 1\nPagado."] {
        let world = World::new();
        world.desk.pays.set(true);
        let model = ScriptedModel::new([first, "paid\nDONE Llega el martes."]);
        answer(&world, &model, "compra el café", true).await;
        assert_eq!(*world.desk.news.borrow(), [says("Llega el martes.")], "{first}");
        assert_eq!(*world.desk.paid.borrow(), [None]);
        assert_eq!(model.sent.borrow()[1].images, 1);
        let told = model.prompt(1);
        assert!(told.contains(&format!("{PAYS_UNSEEN} {NOT_TOLD}")), "{told}");
    }
    // Nobody can show it the page, and it says what it can.
    let world = World::new();
    world.desk.pays.set(true);
    world.hold.report(Some("password field focused".into()));
    let model = ScriptedModel::new(["click 1 1\nDONE Pagado.", "DONE No veo la página."]);
    answer(&world, &model, "compra el café", true).await;
    assert_eq!(*world.desk.news.borrow(), [says("No veo la página.")]);
}

/// That is what stays of a request when the rest of it is forgotten.
#[tokio::test(start_paused = true)]
async fn remembers_what_they_were_told_and_nothing_that_was_held_back() {
    for (unread, replies, said) in [
        (
            Some(Unread::Queued),
            ["press enter\nDONE Sent.", "DONE It waits there."],
            "You said: It waits there.",
        ),
        (
            None,
            ["It is a long one.\npress tab", "DONE Here."],
            "You said: It is a long one.\nYou said: Here.",
        ),
        (
            None,
            ["press tab", "failed \"It is gone.\" \"Tab\""],
            "You said: It is gone.",
        ),
    ] {
        let world = World::new();
        world.desk.unread.set(unread);
        let model = ScriptedModel::new(replies);
        let mut mind = mind(&world, &model);
        mind.history.tell("[the user said] send it");
        mind.answer("send it", None, true, &SetOnce::new_with(Some(()))).await;
        for _ in 0..4 {
            mind.history.next_message(false);
            mind.history.tell("another page, ".repeat(500));
        }
        let told = mind.history.next_message(true);
        assert!(told.contains(&format!("\nThey said: send it\n{said}\n\n")), "{told}");
    }
}

const SAVE: &str = "Do you want to save the changes?";

/// The model gets this reply, and one more. Its second prompt, or none when it
/// had ended with the first.
async fn while_an_app_asks(words: &str, reply: &str) -> Option<String> {
    let world = World::new();
    world.desk.bring_up.borrow_mut().push_back(Some(SAVE));
    let model = ScriptedModel::new([reply, "DONE It wants to know something."]);
    answer(&world, &model, words, false).await;
    let went_on = model.turns() > 1;
    assert_eq!(world.desk.news.take().len(), 1, "{reply}");
    went_on.then(|| {
        assert_eq!(model.sent.borrow()[1].images, 1, "{reply}");
        model.prompt(1)
    })
}

#[tokio::test(start_paused = true)]
async fn does_not_say_that_it_is_done_while_an_app_asks_something() {
    for reply in [
        "press cmd+w\nDONE It is closed.",
        "press cmd+w\nDONE",
        "press cmd+w\nfailed \"It does not close.\" \"Cmd W\"",
    ] {
        let told = while_an_app_asks("close the window", reply).await.expect(reply);
        let note = "[Dardo note] Since your last command an app asks this: \"Do you want to save the changes?\".";
        assert!(told.contains(note) && told.contains(NOT_TOLD), "{told}");
    }
}

#[tokio::test(start_paused = true)]
async fn what_an_app_asks_is_no_news_when_it_was_meant_or_seen() {
    for (words, reply) in [
        ("open the print dialog", "press cmd+p\nDONE There it is."),
        ("press cmd p", "press cmd+p\nDONE The options are open."),
        // The model has seen it.
        ("close the window", "press cmd+w\nDONE Do you want to save it?"),
    ] {
        assert_eq!(while_an_app_asks(words, reply).await, None, "{reply}");
    }
    let world = World::new();
    world.desk.bring_up.borrow_mut().push_back(Some(SAVE));
    let model = ScriptedModel::new(["press cmd+w", "DONE It asks whether to save it."]);
    answer(&world, &model, "close the window", false).await;
    assert_eq!(model.turns(), 2, "it was on the picture");
    assert!(!model.prompt(1).contains("an app asks"));
}

#[tokio::test(start_paused = true)]
async fn ends_with_what_it_tried_when_nothing_worked() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"Find it\" \"Copy it\" \"Send it\"\nclick 1 1",
        "No está.\npress escape\nfailed \"No la encuentro.\" \"Abrirla: no está\" \"Buscarla: no sale\"\nDONE",
    ]);
    let ended = answer(&world, &model, "copy the links of the collection", true).await;
    let failure = Failure {
        what: "No la encuentro.".into(),
        tried: vec!["Abrirla: no está".into(), "Buscarla: no sale".into()],
    };
    assert_eq!(
        *world.desk.news.borrow(),
        [
            list(&["Find it", "Copy it", "Send it"], 0),
            list(&[], 0),
            News::Failed(failure.clone())
        ],
        "nothing of it is done, and nothing else is said"
    );
    assert_eq!(*world.desk.lines.borrow(), ["click 1 1", "press escape"]);
    assert_eq!(ended.problem(Tongue::English), None, "they have read it");
    assert!(matches!(ended, Answer::GaveUp(ended) if ended == failure));
}

#[tokio::test(start_paused = true)]
async fn does_not_give_up_when_what_it_did_last_is_not_as_it_thinks() {
    let world = World::new();
    world
        .desk
        .ends
        .borrow_mut()
        .push_back(Ok(How::Failed("too soon".into())));
    let model = ScriptedModel::new([
        "click 1 1\nfailed \"I could not.\" \"Open it\"",
        "click 1 1\nDONE Open.",
    ]);
    answer(&world, &model, "open it", true).await;
    assert_eq!(*world.desk.news.borrow(), [says("Open.")]);
}

#[tokio::test(start_paused = true)]
async fn a_click_that_changed_nothing_is_not_done() {
    for line in ["click 10 20", "double 10 20", "press enter", "click 9 9\nclick 10 20"] {
        for words in ["", " Downloaded."] {
            let (news, told, took) = done(&format!("{line}\nDONE{words}"), false).await;
            assert_eq!(news, [says("It is dead.")], "{line}");
            assert!(
                told[0].contains(&format!("{DID_NOTHING} {NOT_TOLD}\n\n{LOOK}")),
                "{told:?}"
            );
            assert_eq!(took, Duration::from_secs(1));
        }
        // It is as soon as something shows.
        let (news, told, took) = done(&format!("{line}\nDONE Downloaded."), true).await;
        assert_eq!((news, told.len()), (vec![says("Downloaded.")], 0), "{line}");
        assert_eq!(took, Duration::from_millis(100));
    }
    // Of these nobody sees anything.
    for line in [
        "press cmd+c",
        "scroll 10 20 down",
        "type \"it\"",
        "click 9 9\npress cmd+c",
    ] {
        let (news, _, took) = done(&format!("{line}\nDONE Downloaded."), false).await;
        assert_eq!((news, took), (vec![says("Downloaded.")], Duration::ZERO), "{line}");
    }
}

/// They click in a terminal, where something changes all the time. After so many
/// milliseconds another app is in front of it. What the user hears, what the
/// model was told before that, and when it is over.
async fn clicked(words: &str, line: &str, on: Option<&str>, comes: Option<u64>) -> (News, Option<String>, u128) {
    let world = World::new();
    world.desk.posted.set(Some(Posted {
        at: 0.0,
        client_at: None,
    }));
    world.desk.is_in_a_terminal.set(true);
    world.desk.on.replace(on.map(String::from));
    let model = ScriptedModel::new([&*format!("{line}\nDONE There it is."), "DONE I cannot."]);
    let start = Instant::now();
    let changes = async {
        loop {
            sleep(Duration::from_millis(90)).await;
            world.show_another();
        }
    };
    let opens = async {
        if let Some(comes) = comes {
            sleep(Duration::from_millis(comes)).await;
            world.desk.is_in_a_terminal.set(false);
        }
        pending::<()>().await;
    };
    tokio::select! {
        _ = answer(&world, &model, words, true) => {}
        () = changes => unreachable!(),
        () = opens => unreachable!(),
    }
    let mut news = world.desk.news.take();
    assert_eq!(news.len(), 1, "{words}: {line}");
    let told = (model.turns() > 1).then(|| model.prompt(1));
    (news.remove(0), told, start.elapsed().as_millis())
}

/// An ordinary click opens no path there, and the program in it may open a page.
#[tokio::test(start_paused = true)]
async fn what_they_click_in_a_terminal_is_open_when_something_comes_in_front() {
    const TEXT: Option<&str> = Some("\"Terminal content area\"");
    for (words, line, on) in [
        ("open that file", "click 10 20", None),
        ("bring it up", "click 10 20", Some("the textarea in \"split view\"")),
        ("ábreme esa ruta", "click 10 20", TEXT),
        ("enséñame la página", "press cmd+0\ndouble 10 20", TEXT),
    ] {
        let (news, told, took) = clicked(words, line, on, None).await;
        assert_eq!(news, says("I cannot."), "{words}");
        let told = told.unwrap();
        assert!(told.contains(&format!("{STILL_IN_THE_TERMINAL} {NOT_TOLD}")), "{told}");
        assert!((3_000..3_500).contains(&took), "{took}");
        // It is as soon as it comes.
        let (news, told, took) = clicked(words, line, on, Some(1_250)).await;
        assert_eq!((news, told), (says("There it is."), None), "{words}");
        assert!((1_250..1_400).contains(&took), "{took}");
    }
    // Of these nothing comes.
    for (words, line, on) in [
        ("stop it", "click 10 20", TEXT),
        ("open the other tab", "click 10 20", Some("\"Audio\"")),
        ("open the menu", "click 10 20 right", TEXT),
        ("open the last command", "press up", None),
    ] {
        let (news, told, took) = clicked(words, line, on, None).await;
        assert_eq!((news, told), (says("There it is."), None), "{words}");
        assert!(took <= 100, "{took}");
    }
}

#[tokio::test(start_paused = true)]
async fn silence_is_not_shown_and_a_problem_is_short() {
    let world = World::new();
    let model = ScriptedModel::new(["SILENT\n(They talk to somebody else.)"]);
    let ended = answer(&world, &model, "and then I told her", false).await;
    assert!(world.desk.news.borrow().is_empty() && ended.problem(Tongue::English).is_none());
    let model = ScriptedModel::new([ModelError::other(format!("no\n  credit{}", ".".repeat(400)))]);
    let ended = answer(&world, &model, "hello", false).await;
    let problem = ended.problem(Tongue::Spanish).unwrap();
    assert!(problem.what.starts_with("no credit..") && problem.what.len() == 300);
}

#[tokio::test(start_paused = true)]
async fn a_long_answer_goes_on_a_card() {
    let world = World::new();
    let long = "A sentence with \"quotes\" that the bubble has no room for. ".repeat(4);
    for reply in [long.as_str(), "One.\nTwo."] {
        let model = ScriptedModel::new([reply]);
        answer(&world, &model, "tell me", false).await;
        let lines = world.desk.lines.take();
        assert_eq!(lines, [format!("answer {}", quote(reply.trim()))]);
    }
    assert!(world.desk.news.borrow().is_empty());
    // A client that cannot draw it shows the start.
    world
        .desk
        .ends
        .borrow_mut()
        .push_back(Ok(How::Skipped("not drawn".into())));
    answer(&world, &ScriptedModel::new([long.as_str()]), "tell me", false).await;
    assert_eq!(*world.desk.news.borrow(), [says(long.trim())]);
}

/// It opens a menu, closes it, and opens it again.
#[tokio::test(start_paused = true)]
async fn stops_when_it_goes_round_in_circles() {
    let world = World::new();
    let model = ScriptedModel::new(["click 1 1", "press escape"].into_iter().cycle().take(20));
    let mut mind = mind(&world, &model);
    mind.most_steps = usize::MAX;
    mind.history.tell("find it");
    let ended = mind.answer("", None, true, &SetOnce::new_with(Some(()))).await;
    let told = |tongue| ended.problem(tongue).unwrap().what;
    assert_eq!([Tongue::English, Tongue::Spanish].map(told), STUCK);
    assert_eq!(world.desk.lines.borrow().len(), 5);
    let warned = |n: usize| model.prompt(n).contains(AGAIN);
    assert_eq!([1, 2, 3, 4].map(warned), [false, false, true, true]);
}

/// It has to look at the page before it pays again, and then it writes the same line.
#[tokio::test(start_paused = true)]
async fn what_did_not_run_is_no_circle() {
    let world = World::new();
    let ends = [How::Ran, How::Skipped("refused: it may be paid".into()), How::Ran];
    world.desk.ends.borrow_mut().extend(ends.map(Ok));
    let model = ScriptedModel::new(["click 1 1", "click 1 1", "click 1 1", "DONE"]);
    let mut mind = mind(&world, &model);
    mind.most_steps = usize::MAX;
    mind.history.tell("pay it");
    let ended = mind.answer("", None, true, &SetOnce::new_with(Some(()))).await;
    assert!(matches!(ended, Answer::Given(_)), "{ended:?}");
}

/// It clicks somewhere else each time. `x`: that is greyed out, `n`: the user says no, and
/// `v`: it goes well. With `+` one goes well, and the next one is greyed out. How it ended,
/// and before which replies the model heard to take another way.
async fn tried(ends: &str) -> (Answer, Vec<usize>) {
    let world = World::new();
    let grey = || How::Failed("element_disabled: \"Continue\" is greyed out".into());
    let how = |end| match end {
        'x' => vec![grey()],
        'n' => vec![How::Denied("it deletes a file (not confirmed)".into())],
        '+' => vec![How::Ran, grey()],
        _ => vec![How::Ran],
    };
    let mut replies = vec![];
    for (n, end) in ends.chars().enumerate() {
        let clicks = how(end).into_iter().enumerate().map(|(at, ended)| {
            world.desk.ends.borrow_mut().push_back(Ok(ended));
            format!("click {n}5 {at}5")
        });
        replies.push(clicks.collect::<Vec<_>>().join("\n"));
    }
    replies.push("DONE".into());
    let replies = replies.iter().map(|reply| Script::from(&**reply));
    let model = ScriptedModel::new(replies);
    let mut mind = mind(&world, &model);
    mind.most_steps = usize::MAX;
    mind.history.tell("fill it in");
    let ended = mind.answer("", None, true, &SetOnce::new_with(Some(()))).await;
    let heard = |n: &usize| model.prompt(*n).contains(ANOTHER_WAY);
    (ended, (0..model.turns()).filter(heard).collect())
}

#[tokio::test(start_paused = true)]
async fn goes_another_way_when_nothing_gets_through_or_says_what_was_in_the_way() {
    let (ended, heard) = tried("xxxxxxxx").await;
    assert_eq!(heard, [3], "once, after the third");
    let told = |tongue| ended.problem(tongue).unwrap().what;
    let expected = [
        "What I have to press stays grey, so I stopped.",
        "Lo que tengo que pulsar sigue en gris, así que lo dejo.",
    ];
    assert_eq!([Tongue::English, Tongue::Spanish].map(told), expected);
    let (ended, heard) = tried("xxvxxxvxx").await;
    assert!(matches!(ended, Answer::Given(_)), "{ended:?}");
    assert_eq!(heard, [6], "it counts anew after one that worked");
}

/// Two messages in each reply, and only the first goes out: six people have theirs then.
#[tokio::test(start_paused = true)]
async fn goes_on_as_long_as_something_gets_through() {
    for goes_on in ["++++++++", "nnnnnnnn", "x+x+x+x"] {
        let (ended, _) = tried(goes_on).await;
        assert!(matches!(ended, Answer::Given(_)), "{goes_on}: {ended:?}");
    }
    let (ended, heard) = tried(&"+".repeat(30)).await;
    assert!(matches!(ended, Answer::Blocked(Obstacle::IsGrey)), "{ended:?}");
    assert_eq!(heard, [12], "it can be the same harmless line each time");
}

#[tokio::test(start_paused = true)]
async fn stops_after_many_replies_and_many_commands() {
    let world = World::new();
    let replies: Vec<String> = (1..20).map(|more| "press tab\n".repeat(MAX_COMMANDS + more)).collect();
    let model = ScriptedModel::new(replies.iter().map(String::as_str));
    let ended = answer(&world, &model, "go on", false).await;
    let told = |tongue| ended.problem(tongue).unwrap().what;
    let after_three = ["Stopped after 3 steps.", "Lo he dejado después de 3 pasos."];
    assert_eq!([Tongue::English, Tongue::Spanish].map(told), after_three);
    assert_eq!(model.turns(), STEPS);
    assert!(
        model
            .prompt(1)
            .contains("press tab (not run: at most 40 commands in one reply)")
    );
    assert_eq!(world.desk.lines.borrow().len(), STEPS * MAX_COMMANDS);
}
