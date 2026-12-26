//! A written procedure: they see each of its steps, and what became of it.

use super::*;

/// `1. Lock door 1` and so on.
fn doors(steps: usize) -> Vec<String> {
    (1..=steps).map(|n| format!("{n}. Lock door {n}")).collect()
}

fn writes(steps: &[String]) -> String {
    let steps: Vec<String> = steps.iter().map(|step| quote(step)).collect();
    format!("plan {}", steps.join(" "))
}

#[tokio::test(start_paused = true)]
async fn a_step_is_over_once_the_model_has_seen_that_it_worked() {
    let world = World::new();
    let steps = doors(3);
    let model = ScriptedModel::new([
        &*format!(
            "open \"Notes\"\n{}\nclick 1 1\ntick 1\nclick 2 2\ntick 2",
            writes(&steps)
        ),
        "tick 1\nclick 2 2",
        "tick 2\nclick 3 3\ntick 3\nDONE Good night.",
        "tick 3\nDONE Good night.",
    ]);
    let work = errand(&world, &model, &Past::default());
    work.run(vec![], "close the shop as it says there").await;
    let ran = ["open \"Notes\"", "click 1 1", "click 2 2", "click 3 3"];
    assert_eq!(*world.desk.lines.borrow(), ran, "each once");
    assert_eq!(lists(&world).iter().map(Plan::over).collect::<Vec<_>>(), [0, 1, 2, 3]);
    let said = says("3 of 3 steps done. Good night.");
    assert_eq!(world.desk.news.borrow().last(), Some(&said));
    let told = model.prompt(1);
    for part in [
        "\nplan (0 of 3 are over. Next: \"1. Lock door 1\". Do them one after another",
        "\ntick 1 (not yet: nobody has seen whether it worked.",
        "\nclick 2 2 (not run: ",
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
    assert!(
        model
            .prompt(2)
            .contains("\ntick 1 (1 of 3 are over. Next: \"2. Lock door 2\")\n")
    );
}

/// A model in a hurry crosses each of them off too early. That is in nobody's way.
#[tokio::test(start_paused = true)]
async fn a_tick_that_comes_too_early_ends_nothing() {
    let world = World::new();
    let works = |n: usize| format!("tick {}\nclick {n} 1\ntick {n}", n - 1);
    let first = format!("{}\nclick 1 1\ntick 1", writes(&doors(9)));
    let last = "tick 9\nDONE All of it.".to_owned();
    let replies: Vec<String> = [first].into_iter().chain((2..=9).map(works)).chain([last]).collect();
    let model = ScriptedModel::new(replies.iter().map(|reply| &**reply));
    let work = errand(&world, &model, &Past::default());
    let ended = work.run(vec![], "close the shop as it says there").await;
    assert!(
        matches!(&ended, Answer::Given(words) if words == "9 of 9 steps done. All of it."),
        "{ended:?}"
    );
    assert!((0..model.turns()).all(|n| !model.prompt(n).contains(ANOTHER_WAY)));
}

/// They leave one step out and add another while it is at work. It does all the others,
/// and nothing of the list is lost.
#[tokio::test(start_paused = true)]
async fn seventeen_steps_are_done_whatever_they_say_meanwhile() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(1));
    let next = |n: usize| if n == 11 { 13 } else { n + 1 };
    let works = |n: usize| format!("tick {n}\nclick {} 1", next(n));
    let replies = [
        format!("{}\nclick 1 1", writes(&doors(17))),
        works(1),
        format!("skip 12 \"you said no\"\n{}", works(2)),
        works(3),
        format!("plan \"+Water the plants\"\n{}", works(4)),
    ];
    let rest = (5..=17).filter(|&n| n != 12).map(works);
    let last = "tick\nDONE All of it.".to_owned();
    let replies: Vec<String> = replies.into_iter().chain(rest).chain([last]).collect();
    let model = ScriptedModel::new(replies.iter().map(|reply| &**reply));
    let (adds, more) = unbounded_channel();
    let errand = Errand {
        more,
        ..errand(&world, &model, &Past::default())
    };
    let they_say = async {
        is_at(&world, 1).await;
        adds.send("door twelve, leave it".to_owned()).unwrap();
        is_at(&world, 3).await;
        adds.send("and water the plants, too".to_owned()).unwrap();
    };
    let (ended, ()) = join(errand.run(vec![], "close the shop as it says there"), they_say).await;
    let count = "17 of 18 steps done, 1 skipped: 12 (you said no). All of it.";
    assert!(matches!(&ended, Answer::Given(words) if words == count), "{ended:?}");
    let lists = lists(&world);
    assert!(
        lists.iter().all(|list| list.steps.len() >= 17),
        "it is one list to the end"
    );
    assert_eq!(lists.last().unwrap().over(), 18);
    let done = world.desk.lines.borrow().clone();
    let all: Vec<String> = (1..=18).filter(|&n| n != 12).map(|n| format!("click {n} 1")).collect();
    assert_eq!(done, all, "each once, and never the one that they do not want");
    let told = model.prompt(2);
    for part in [
        "door twelve, leave it",
        "Still on the list: \"2. Lock door 2\", \"3. ",
        MORE,
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
}

/// Esc twice, or the hand of the user, or a model that is gone: the next one goes on from
/// there, and does nothing twice.
#[tokio::test(start_paused = true)]
async fn it_goes_on_from_the_first_open_step() {
    for is_stopped in [true, false] {
        let (world, past) = (World::new(), Past::default());
        world.desk.takes.set(Duration::from_secs(1));
        let begins = format!("{}\nclick 1 1", writes(&doors(4)));
        let gone: Script = match is_stopped {
            true => "tick 2\nclick 3 1".into(),
            false => ModelError::other("signed out").into(),
        };
        let second = if is_stopped {
            "tick 1\nclick 2 1"
        } else {
            "tick 1\nskip 2 \"it was so already\""
        };
        let model = ScriptedModel::new([begins.as_str().into(), second.into(), gone]);
        let work = errand(&world, &model, &past).run(vec![], "close the shop as it says there");
        tokio::select! {
            ended = work => assert!(!is_stopped && matches!(ended, Answer::Failed(_)), "{ended:?}"),
            () = is_at(&world, 2), if is_stopped => {}
        }
        world.desk.lines.take();
        let model = ScriptedModel::new(["click 3 1", "tick 3\nclick 4 1", "tick 4\nDONE Good night."]);
        let ended = errand(&world, &model, &past).run(vec![], "go on").await;
        let count = if is_stopped {
            "4 of 4 steps done."
        } else {
            "3 of 4 steps done, 1 skipped: 2 (it was so already)."
        };
        assert!(
            matches!(&ended, Answer::Given(words) if *words == format!("{count} Good night.")),
            "{ended:?}"
        );
        assert_eq!(*world.desk.lines.borrow(), ["click 3 1", "click 4 1"]);
        let told = model.prompt(0);
        for part in [
            "[the user asks] go on",
            "A list of theirs goes on. They had asked: \"close the shop as it says there\". 2 of 4 are over. Next: \"3. \
             Lock door 3\".",
            "\n1. Lock door 1 (done)\n2. Lock door 2 (",
        ] {
            assert!(told.contains(part), "{part}: {told}");
        }
        assert!(!told.contains("the one word plan"), "it is at hand: {told}");
        assert!(past.list().is_none(), "nothing is left of it");
    }
}

/// Claude is at its limit, or the user has to sign in again. They hear how far it got and
/// what to say, and hours later that is all it takes.
#[tokio::test(start_paused = true)]
async fn after_a_limit_they_hear_how_it_goes_on_and_it_does() {
    let world = World::new();
    let model = ScriptedModel::new([
        Script::from(&*format!("{}\nclick 1 1", writes(&doors(3)))),
        "tick 1\nclick 2 1".into(),
        ModelError::other("it is at its limit until three").into(),
        "click 2 1".into(),
        "tick 2\nclick 3 1".into(),
        "tick 3\nDONE Good night.".into(),
    ]);
    let sure = SetOnce::new_with(Some(()));
    let said = |words: &str| Request {
        words: words.into(),
        goes_on: true,
        interrupted: None,
    };
    let mut mind = mind(&world, &model);
    mind.most_steps = 40;
    let asks = said("close the shop as it says there");
    mind.history.hears(&asks.words, mind.tongue);
    let failed = mind.carry_out(None, Some(&asks), true, &sure).await;
    let why =
        "The model failed: it is at its limit until three. 1 of 3 steps done. Say “go on” and I go on from there.";
    assert_eq!(failed, Some(News::Failed(Failure::because(why))));
    assert_eq!(lists(&world).last(), Some(&Plan::default()));
    sleep(Duration::from_hours(5)).await;
    mind.tells_what_is_left("go on");
    mind.history.hears("go on", mind.tongue);
    assert_eq!(mind.carry_out(None, Some(&said("go on")), true, &sure).await, None);
    assert!(model.prompt(3).contains("A list of theirs goes on. ") && model.prompt(3).contains("1 of 3 are over."));
    let end = says("3 of 3 steps done. Good night.");
    assert_eq!(world.desk.news.borrow().last(), Some(&end));
}

/// It has nothing to do with the list that waits for them.
#[tokio::test(start_paused = true)]
async fn what_fails_beside_a_list_says_nothing_of_it() {
    let world = World::new();
    let model = ScriptedModel::new([
        Script::from(&*writes(&doors(3))),
        "Which key?".into(),
        ModelError::other("it is at its limit until three").into(),
    ]);
    let mut mind = mind(&world, &model);
    let sure = SetOnce::new_with(Some(()));
    let mut ends = vec![];
    for words in ["close the shop as it says there", "what time is it?"] {
        mind.history.hears(words, mind.tongue);
        let request = Request {
            words: words.into(),
            goes_on: true,
            interrupted: None,
        };
        ends.push(mind.carry_out(None, Some(&request), true, &sure).await);
    }
    let failed = Failure::because("The model failed: it is at its limit until three");
    assert_eq!(ends, [None, Some(News::Failed(failed))]);
    assert_eq!(mind.tools.left().len(), 3, "it still waits");
}

/// What they say may be about it, or about something else: the model can tell.
#[tokio::test(start_paused = true)]
async fn with_other_words_the_model_takes_it_up() {
    let (world, past) = (World::new(), Past::default());
    let model = ScriptedModel::new([
        &*format!("{}\nclick 1 1", writes(&doors(3))),
        "tick 1",
        "Which key?",
        "DONE It is five.",
        "plan",
        "click 2 1",
        "tick 2\nclick 3 1",
        "tick 3\nDONE Good night.",
    ]);
    for (words, ends) in [
        ("close the shop as it says there", "Which key?"),
        ("what time is it?", "It is five."),
        ("now go on with the shop", "3 of 3 steps done. Good night."),
    ] {
        let ended = errand(&world, &model, &past).run(vec![], words).await;
        assert!(
            matches!(&ended, Answer::Given(said) | Answer::Asked(said) if said == ends),
            "{ended:?}"
        );
    }
    let note = "If these words go on with it, your whole reply is the one word plan, without any parts";
    assert!(model.prompt(3).contains(note) && model.prompt(4).contains(note));
    assert!(model.prompt(5).contains("\nplan (1 of 3 are over. "));
}

/// The model wants to end. It hears once what is open, and the user how many are not done.
#[tokio::test(start_paused = true)]
async fn nobody_hears_that_it_is_done_while_steps_are_open() {
    let (world, past) = (World::new(), Past::default());
    let begins = format!("{}\nclick 1 1", writes(&doors(4)));
    let model = ScriptedModel::new([
        &*begins,
        "tick 1\nDONE Todo cerrado.",
        "failed 2 \"la llave no gira\"\nDONE No puedo seguir.",
        "DONE No puedo seguir.",
    ]);
    let ended = errand(&world, &model, &past)
        .run(vec![], "cierra la tienda como pone ahí")
        .await;
    let words = "1 de 4 pasos hechos, 1 no ha salido: 2 (la llave no gira), 2 sin hacer: 3 y 4. No puedo seguir.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    let told = model.prompt(2);
    assert!(
        told.contains("Still on the list: \"2. Lock door 2\", \"3. ") && told.contains(UNDONE_STEPS),
        "{told}"
    );
    assert!(past.list().is_some(), "they can come back to it");
}

/// Its step needs a word of theirs, more than once. The list stays.
#[tokio::test(start_paused = true)]
async fn a_step_may_ask_more_than_once() {
    let world = World::new();
    let begins = writes(&doors(2));
    let model = ScriptedModel::new([
        &*begins,
        "Which key?",
        "The blue one or the red one?",
        "click 1 1",
        "tick 1\nclick 2 2",
        "tick 2\nDONE",
    ]);
    let mut mind = mind(&world, &model);
    for words in [
        "close the shop as it says there",
        "the one in the drawer",
        "the blue one",
    ] {
        mind.history.tell(words);
        mind.tells_what_is_left(words);
        mind.answer(words, None, true, &SetOnce::new_with(Some(()))).await;
    }
    assert!(model.prompt(2).contains(ASKED_STEPS), "{}", model.prompt(2));
    assert!(lists(&world).iter().all(|list| list.steps.len() == 2));
    let waits: Vec<bool> = lists(&world).iter().map(|list| list.waits).collect();
    assert_eq!(
        waits,
        [false, true, false, true, false, false, false],
        "they see whose turn it is"
    );
    assert_eq!(world.desk.news.borrow().last(), Some(&says("2 of 2 steps done.")));
}

/// Its program was started again in the middle of the work.
#[tokio::test(start_paused = true)]
async fn a_model_that_remembers_nothing_is_told_the_whole_list() {
    let world = World::new();
    let begins = format!("{}\nclick 1 1", writes(&doors(2)));
    let model = ScriptedModel::new([&*begins, "tick 1\nclick 2 2", "tick 2\nDONE"]);
    let forgets = async {
        is_at(&world, 1).await;
        model.forgot.set(true);
        pending::<()>().await;
    };
    world.desk.takes.set(Duration::from_secs(1));
    tokio::select! {
        _ = answer(&world, &model, "close the shop as it says there", true) => {}
        () = forgets => {}
    }
    let told =
        "[Dardo note] You are at a list of theirs. 1 of 2 are over. Next: \"2. Lock door 2\". All of it:\n1. Lock";
    assert!(!model.prompt(1).contains("You are at a list") && model.prompt(2).contains(told));
}
