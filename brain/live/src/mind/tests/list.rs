use super::*;

#[tokio::test(start_paused = true)]
async fn crosses_off_what_is_done_as_it_is_done() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(1));
    let model = ScriptedModel::new([
        "open \"Mail\"\nplan \"Find it\" \"Copy it\" \"Send it\"\nclick 1 1\ntick",
        "press COMMAND+c\ntick\nclick 2 2\ntick\nDONE Sent.",
    ]);
    let mut mind = mind(&world, &model);
    mind.history.tell("send it to Ana");
    let sure = SetOnce::new_with(Some(()));
    // What came, and how many lines had begun: the next one does as soon as a part is crossed off.
    let seen = RefCell::new(vec![]);
    let look = || {
        let ran = world.desk.lines.borrow().len();
        let news = world.desk.news.take().into_iter();
        seen.borrow_mut().extend(news.map(|news| (ran, news)));
    };
    let watch = async {
        loop {
            look();
            sleep(Duration::from_millis(100)).await;
        }
    };
    tokio::select! {
        _ = mind.answer("", None, true, &sure) => {}
        () = watch => {}
    }
    look();
    let plan = |done| list(&["Find it", "Copy it", "Send it"], done);
    assert_eq!(
        *seen.borrow(),
        [
            (2, plan(0)),
            (2, plan(1)),
            (4, plan(2)),
            (4, plan(3)),
            (4, says("Sent."))
        ],
        "each part when it is done"
    );
    let told = model.prompt(1);
    assert!(
        told.contains("[what came of your commands]\nopen \"Mail\" (ok)\nclick 1 1 (ok)\n\n"),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn is_not_done_before_all_of_the_list_is() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"Pay it\" \"Raise the limit\"\nclick 1 1\nDONE Raised.",
        "tick\nclick 2 2\ntick\nDONE Both.",
    ]);
    answer(&world, &model, "pay it and raise the limit", true).await;
    let parts = ["Pay it", "Raise the limit"];
    let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("Both.")];
    assert_eq!(world.desk.news.take(), seen, "the first words were not true");
    let told = model.prompt(1);
    let still = "[Dardo note] Still on the list: \"Pay it\", \"Raise the limit\". ";
    assert!(told.contains(still) && told.contains(NOT_TOLD), "{told}");
}

/// It cannot be done, or they do not want it any more.
#[tokio::test(start_paused = true)]
async fn is_asked_once_for_what_it_leaves_on_the_list() {
    for says_so in ["DONE Only that.", "Only that."] {
        let world = World::new();
        let begins = "plan \"Pay it\" \"Raise the limit\"\nclick 1 1\ntick";
        let model = ScriptedModel::new([begins, says_so, says_so, "click 2 2\nDONE Open."]);
        let mut mind = mind(&world, &model);
        mind.history.tell("pay it and raise the limit");
        let sure = SetOnce::new_with(Some(()));
        mind.carry_out(None, None, true, &sure).await;
        assert_eq!(model.turns(), 3, "{says_so}");
        let news = world.desk.news.take();
        assert_eq!(news[news.len() - 2..], [list(&[], 0), says("Only that.")], "{says_so}");
        mind.history.tell("open Notes");
        mind.carry_out(None, None, true, &sure).await;
        assert_eq!(model.turns(), 4, "nothing is left of it");
    }
}

/// Its first part takes seven minutes.
#[tokio::test(start_paused = true)]
async fn forgets_nothing_while_it_is_at_work() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(100));
    let model = ScriptedModel::new([
        "plan \"Fill in the form\" \"Send it\"\nclick 1 1\nclick 1 2",
        "click 1 3\nclick 1 4\nDONE It is sent.",
        "tick\nclick 2 1\ntick\nDONE It is sent.",
    ]);
    answer(&world, &model, "fill it in and send it", true).await;
    assert_eq!(model.turns(), 3);
    let told = model.prompt(2);
    assert!(
        told.contains("Still on the list: \"Fill in the form\", \"Send it\"."),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn is_asked_again_when_it_went_on_and_left_more() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"One\" \"Two\" \"Three\"\nclick 1 1\ntick\nDONE",
        "click 2 2\ntick\nDONE",
        "click 3 3\ntick\nDONE All.",
    ]);
    answer(&world, &model, "all three", true).await;
    assert_eq!(world.desk.lines.borrow().len(), 3);
    assert!(model.prompt(1).contains("Still on the list: \"Two\", \"Three\"."));
    assert!(model.prompt(2).contains("Still on the list: \"Three\"."));
    assert_eq!(world.desk.news.borrow().last(), Some(&says("All.")));
}

const CARDS: [&str; 2] = ["Open the cards", "Pay it"];
const PART_ONE: &str = "plan \"Open the cards\" \"Pay it\"\nclick 1 1\ntick";

/// They say that, or nothing when only a job has ended, and it answers.
async fn hears(mind: &mut Mind, words: &str) {
    let request = Request {
        words: words.into(),
        goes_on: true,
        interrupted: None,
    };
    let request = Some(&request).filter(|_| !words.is_empty());
    mind.history.tell(format!("something new: {words}"));
    mind.carry_out(None, request, true, &SetOnce::new_with(Some(()))).await;
}

/// The first part is done, and the other one needs a word of theirs.
fn waits() -> News {
    News::Plan(Plan {
        waits: true,
        ..plan(&CARDS, 1)
    })
}

/// It has crossed off the first part, and has a question about the other one. Then
/// they say this, and it replies so. What they see of the last of that, and how often
/// the model was asked for all of it.
async fn asked_and_then(replies: &[(&str, &str)]) -> (Vec<News>, usize) {
    let world = World::new();
    let after = replies.iter().map(|(_, reply)| *reply);
    let model = ScriptedModel::new([PART_ONE, "With which one?"].into_iter().chain(after));
    let mut mind = mind(&world, &model);
    hears(&mut mind, "pay it, and show me the cards first").await;
    let seen = [list(&CARDS, 0), list(&CARDS, 1), says("With which one?"), waits()];
    assert_eq!(*world.desk.news.borrow(), seen);
    for (said, _) in replies {
        world.desk.news.take();
        hears(&mut mind, said).await;
    }
    (world.desk.news.take(), model.turns() - 2)
}

#[tokio::test(start_paused = true)]
async fn the_list_waits_for_one_answer() {
    let gone = || list(&[], 0);
    let paid = "click 2 2\ntick\nDONE Paid.";
    for (replies, seen) in [
        (&[("the blue one", paid)][..], vec![list(&CARDS, 2), says("Paid.")]),
        // They want something else, or no part of it any more.
        (
            &[("what time is it?", "DONE It is five.")],
            vec![gone(), says("It is five.")],
        ),
        (&[("open Notes", "click 3 3\nDONE Open.")], vec![gone(), says("Open.")]),
        (
            &[("open Notes", "click 3 3\nDONE Open. And now?")],
            vec![gone(), says("Open. And now?")],
        ),
        // That was for somebody else. Or a job has ended, and they said nothing.
        (
            &[("mum, I am on the phone", "SILENT"), ("the blue one", paid)],
            vec![list(&CARDS, 2), says("Paid.")],
        ),
        (
            &[("", "click 3 3\nDONE It is tidy."), ("the blue one", paid)],
            vec![list(&CARDS, 2), says("Paid.")],
        ),
    ] {
        let (news, turns) = asked_and_then(replies).await;
        // It waits no longer once they have said something.
        let seen = [vec![list(&CARDS, 1)], seen].concat();
        assert_eq!(
            (news, turns),
            (seen, replies.len()),
            "nobody asks it for the rest: {replies:?}"
        );
    }
}

/// It goes on with the list, and has the same question once more.
#[tokio::test(start_paused = true)]
async fn nobody_is_asked_a_third_time() {
    let world = World::new();
    let asks = "With which one do I pay?";
    let model = ScriptedModel::new([
        PART_ONE,
        "With which one?",
        "plan \"+Raise the limit\" \"Pay it\"\nclick 3 3\ntick\nDONE Raised. With which one do I pay?",
        asks,
        "click 4 4\nDONE Open.",
    ]);
    let mut mind = mind(&world, &model);
    for (said, turns) in [
        ("pay it, and show me the cards first", 2),
        ("raise the limit", 4),
        ("open Notes", 5),
    ] {
        hears(&mut mind, said).await;
        assert_eq!(model.turns(), turns, "{said}");
    }
    let still = "Still on the list: \"Pay it\". ";
    assert!(model.prompt(3).contains(still) && !model.prompt(4).contains(still));
    let news = world.desk.news.take();
    let places = [list(&[], 0), says(asks), says("Open.")];
    let places = places.map(|one| news.iter().position(|news| *news == one));
    assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{news:?}");
}

/// Each part may need a word of theirs.
#[tokio::test(start_paused = true)]
async fn a_list_that_goes_on_asks_as_often_as_it_has_to() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"Pay Ana\" \"Pay Ben\" \"Pay Cleo\"\nclick 1 1",
        "How much for Ana?",
        "click 2 2\ntick",
        "How much for Ben?",
        "click 3 3\ntick",
        "How much for Cleo?",
        "click 4 4\ntick\nDONE All three.",
    ]);
    let mut mind = mind(&world, &model);
    for (said, left) in [("pay the three of them", 3), ("ten", 2), ("five", 1), ("two", 0)] {
        hears(&mut mind, said).await;
        assert_eq!(mind.tools.left().len(), left, "{said}");
    }
    let news = world.desk.news.take();
    assert_eq!(news.last(), Some(&says("All three.")));
    assert!(!news.contains(&list(&[], 0)));
}

/// Nobody can tell from the reply alone: it is written before that.
#[tokio::test(start_paused = true)]
async fn a_part_whose_last_command_did_nothing_is_not_crossed_off() {
    let parts = ["Pay it", "Close it"];
    for line in ["click 10 20", "press enter", "press cmd+c"] {
        let reply = format!("plan \"Pay it\" \"Close it\"\n{line}\ntick\npress cmd+x\ntick\nDONE Both.");
        let (news, told, took) = done(&reply, true).await;
        let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("Both.")];
        assert_eq!((news, told.len()), (seen.into(), 0), "{line}");
        let shows = if line == "press cmd+c" { 0 } else { 100 };
        assert_eq!(took, Duration::from_millis(shows), "{line}");
    }
    let world = World::new();
    world.desk.posted.set(Some(Posted {
        at: 0.0,
        client_at: None,
    }));
    let model = ScriptedModel::new([
        "plan \"Pay it\" \"Close it\"\nclick 10 20\ntick\npress cmd+x\ntick\nDONE Both.",
        "tick\npress cmd+x\ntick\nDONE It was paid.",
    ]);
    answer(&world, &model, "pay it and close it", true).await;
    let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("It was paid.")];
    assert_eq!(*world.desk.news.borrow(), seen, "it has looked, and says that it was");
    assert_eq!(*world.desk.lines.borrow(), ["click 10 20", "press cmd+x"]);
    let told = model.prompt(1);
    assert!(
        told.contains(&format!("\ntick ({DID_NOTHING})\npress cmd+x (not run: ")),
        "{told}"
    );
}
