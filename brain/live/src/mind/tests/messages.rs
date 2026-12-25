//! Several messages, each to somebody else: they see who gets what, and say yes once.

use super::*;
use crate::desk::Desk;

/// By then they may not know any more what was on a list.
const LATER: Duration = Duration::from_hours(1);

const TO_FOUR: &str = "messages \"Nora: her talk\" \"Theo: his photo\" \"Ada: her post\" \"Zoe: her boat\"";
const ALL: [&str; 4] = ["Nora", "Theo", "Ada", "Zoe"];

/// They are asked, and say this. Then they are asked again, and say the next.
async fn they_say(world: &World, answers: &[&str]) {
    for words in answers {
        while world.desk.question().is_none() {
            sleep(Duration::from_millis(10)).await;
        }
        world.desk.answer(words, world.desk.question().as_ref());
    }
}

/// The people on each list that they were asked about.
fn asked_about(world: &World) -> Vec<Vec<String>> {
    world.desk.lists.borrow().clone()
}

/// One after another: the tick of the last one, and then the next.
fn one_by_one(first: &str, messages: usize) -> Vec<String> {
    let next = |n: usize| format!("tick {}\nclick {n} 1", n - 1);
    let begins = format!("{first}\nclick 1 1");
    let ends = format!("tick {messages}\nDONE That was it.");
    [begins]
        .into_iter()
        .chain((2..=messages).map(next))
        .chain([ends])
        .collect()
}

fn scripted(replies: &[String]) -> Rc<ScriptedModel> {
    ScriptedModel::new(replies.iter().map(|reply| &**reply))
}

#[tokio::test(start_paused = true)]
async fn they_say_yes_once_and_hear_how_many_went_out() {
    let world = World::new();
    let model = scripted(&one_by_one(TO_FOUR, 4));
    let work = errand(&world, &model, &Past::default());
    let says_yes = async {
        while world.desk.question().is_none() {
            sleep(Duration::from_millis(10)).await;
        }
        assert!(world.desk.lines.borrow().is_empty(), "nothing goes out before that");
        let shown = lists(&world).pop().unwrap();
        assert!(shown.waits && !shown.is_agreed);
        assert_eq!(
            shown.steps[1].says, "2. Theo: his photo",
            "they see what each of them gets"
        );
        they_say(&world, &["sí"]).await;
    };
    let (ended, ()) = join(work.run(vec![], "tell each of them how good it was"), says_yes).await;
    assert_eq!(asked_about(&world), [ALL]);
    assert_eq!(
        *world.desk.lines.borrow(),
        ["click 1 1", "click 2 1", "click 3 1", "click 4 1"]
    );
    let words = "4 of 4 messages sent. That was it.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    let shown = lists(&world);
    assert!(shown[1..].iter().all(|list| list.is_agreed && !list.waits));
    let told = model.prompt(1);
    for part in [
        "\nmessages (0 of 4 are over. Next: \"1. Nora: her talk\". Do them one after another",
        "These may go out, and no others: each word for word as it stands there.",
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
}

/// That is the second of three steps, and the model thinks that it is done after it.
#[tokio::test(start_paused = true)]
async fn what_was_to_follow_the_messages_is_done_too() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"1. Count the till\" \"2. Write to the three\" \"3. Lock the door\"\nclick 1 1",
        "tick 1\nmessages \"Nora: her talk\" \"Theo: his photo\" \"Ada: her post\"\nclick 2 1",
        "tick 1\nclick 2 2",
        "tick 2\nclick 2 3",
        "tick 3\nDONE All of them have theirs.",
        "tick 2\nclick 3 1",
        "tick 3\nDONE Good night.",
    ]);
    let work = errand(&world, &model, &Past::default());
    let (ended, ()) = join(
        work.run(vec![], "close the shop as it says there"),
        they_say(&world, &["yes"]),
    )
    .await;
    let words = "3 of 3 steps done. 3 of 3 messages sent. Good night.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    assert_eq!(world.desk.lines.borrow().last().unwrap(), "click 3 1");
    let told = model.prompt(5);
    for part in [
        "\ntick 3 (3 of 3 are over. The list from before goes on, unless they want something else now: 1 of 3 are \
         over. Next: \"2. Write to the three\")",
        "Still on the list: \"2. Write to the three\", \"3. Lock the door\".",
        NOT_TOLD,
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
}

/// The list has room for twelve of them, and the model thinks that it is done with those.
#[tokio::test(start_paused = true)]
async fn those_who_did_not_fit_on_the_list_get_theirs_too() {
    let world = World::new();
    let to = [
        "Nora", "Theo", "Ada", "Zoe", "Kim", "Bob", "Eva", "Lou", "Max", "Ivy", "Sam", "Tess", "Omar", "Gus",
    ];
    let messages = |to: &[&str]| {
        let to: Vec<String> = to.iter().map(|who| format!("\"{who}: the new boat\"")).collect();
        format!("messages {}", to.join(" "))
    };
    let replies = [
        one_by_one(&messages(&to[..12]), 12),
        one_by_one(&messages(&to[12..]), 2),
    ]
    .concat();
    let model = scripted(&replies);
    let work = errand(&world, &model, &Past::default());
    let (ended, ()) = join(
        work.run(vec![], "tell all fourteen of the new boat"),
        they_say(&world, &["yes", "yes"]),
    )
    .await;
    let words = "14 of 14 messages sent. That was it.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    assert_eq!(asked_about(&world), [&to[..12], &to[12..]]);
    let told = model.prompt(13);
    let more = "12 of 12 are over. If there are more, write those now. Else end with DONE.";
    assert!(told.contains(more) && told.contains(NOT_TOLD), "{told}");
}

/// The model wrote that as the real one did, once: the list said that hers was out, and their
/// yes to the next one was used up by it.
#[tokio::test(start_paused = true)]
async fn a_message_gets_no_tick_before_something_was_done_for_it() {
    let world = World::new();
    let replies = [
        vec![TO_FOUR.to_owned(), "tick 1\nclick 1 1".into()],
        one_by_one("", 4)[1..].to_vec(),
    ]
    .concat();
    let model = scripted(&replies);
    let work = errand(&world, &model, &Past::default());
    let done_when_the_first_goes_out = async {
        they_say(&world, &["yes"]).await;
        while world.desk.lines.borrow().is_empty() {
            sleep(Duration::from_millis(1)).await;
        }
        lists(&world).last().unwrap().over()
    };
    let asked = "tell each of them how good it was";
    let (ended, done) = join(work.run(vec![], asked), done_when_the_first_goes_out).await;
    assert_eq!(done, 0);
    let words = "4 of 4 messages sent. That was it.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    assert_eq!(world.desk.lines.borrow().len(), 4, "what stood after it went on");
    let told = model.prompt(2);
    assert!(told.contains("\ntick 1 (not yet: nothing went out to them. "), "{told}");
}

/// Written without his number, that is what ends the whole request.
#[tokio::test(start_paused = true)]
async fn one_that_did_not_work_ends_nothing_of_the_others() {
    let world = World::new();
    let mut replies = one_by_one(TO_FOUR, 4);
    replies[2] = "failed \"Theo\" \"He has no chat.\"\nclick 3 1".into();
    let model = scripted(&replies);
    let work = errand(&world, &model, &Past::default());
    let asked = "tell each of them how good it was";
    let (ended, ()) = join(work.run(vec![], asked), they_say(&world, &["yes"])).await;
    let words = "3 of 4 messages sent, 1 did not work: Theo (He has no chat). That was it.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    assert_eq!(world.desk.lines.borrow().len(), 4, "each was tried");
}

#[tokio::test(start_paused = true)]
async fn without_a_yes_nothing_of_the_list_is_left() {
    let world = World::new();
    let model = scripted(&[format!("{TO_FOUR}\nclick 1 1"), "DONE All right.".into()]);
    let work = errand(&world, &model, &Past::default());
    let (ended, ()) = join(
        work.run(vec![], "tell each of them how good it was"),
        they_say(&world, &["no"]),
    )
    .await;
    assert!(
        matches!(&ended, Answer::Given(said) if said == "All right."),
        "{ended:?}"
    );
    assert!(world.desk.lines.borrow().is_empty(), "what was to follow it did not");
    assert_eq!(lists(&world).last(), Some(&Plan::default()));
    let told = model.prompt(1);
    assert!(
        told.contains("\"Zoe: her boat\" (they did not say yes)\nclick 1 1 (not run"),
        "{told}"
    );
}

/// They see the new list, and are asked with its number. Two are few, and they were asked
/// about more.
#[tokio::test(start_paused = true)]
async fn whom_they_leave_out_is_not_on_the_list_that_they_say_yes_to() {
    let world = World::new();
    let of_three = "messages \"Nora: her talk\" \"Theo: his photo\" \"Ada: her post\"";
    let of_two = "messages \"Nora: her talk\" \"Ada: her post\"";
    let replies = [vec![of_three.to_owned()], one_by_one(of_two, 2)].concat();
    let model = scripted(&replies);
    let (adds, more) = unbounded_channel();
    let work = Errand {
        more,
        ..errand(&world, &model, &Past::default())
    };
    let they_talk = async {
        while world.desk.question().is_none() {
            sleep(Duration::from_millis(10)).await;
        }
        adds.send("not to Theo".to_owned()).unwrap();
        while asked_about(&world).len() < 2 {
            sleep(Duration::from_millis(10)).await;
        }
        they_say(&world, &["yes"]).await;
    };
    let (ended, ()) = join(work.run(vec![], "tell each of them how good it was"), they_talk).await;
    assert_eq!(asked_about(&world), [vec!["Nora", "Theo", "Ada"], vec!["Nora", "Ada"]]);
    let words = "2 of 2 messages sent. That was it.";
    assert!(matches!(&ended, Answer::Given(said) if said == words), "{ended:?}");
    assert_eq!(world.desk.lines.borrow().len(), 2);
    let told = model.prompt(1);
    let held = "\"Ada: her post\" (not run: they added something first)";
    assert!(told.contains(held) && told.contains("not to Theo"), "{told}");
}

/// They stop it once two of the four have theirs.
async fn stopped_after_two(world: &World) -> Past {
    let past = Past::default();
    world.desk.takes.set(Duration::from_secs(1));
    let model = scripted(&one_by_one(TO_FOUR, 4));
    let work = errand(world, &model, &past).run(vec![], "tell each of them how good it was");
    let until_two_have_theirs = join(they_say(world, &["yes"]), is_at(world, 2));
    tokio::select! {
        ended = work => panic!("{ended:?}"),
        _ = until_two_have_theirs => {}
    }
    world.desk.lines.take();
    world.desk.news.take();
    past
}

/// Esc twice, or their hand on the mouse. "Go on" is a yes to the rest of them, and the model
/// need not even know how a list goes on. Whatever else they say can be about something else,
/// and so can that word when the list is an old one.
#[tokio::test(start_paused = true)]
async fn after_a_stop_it_goes_on_with_the_first_who_has_none() {
    let rest = ["click 3 1", "tick 3\nclick 4 1", "tick 4\nDONE That was it."];
    let writes_plan = [&["plan"][..], &rest].concat();
    for (words, after, replies, asks) in [
        ("go on", Duration::ZERO, rest.to_vec(), false),
        ("go on", LATER, rest.to_vec(), true),
        ("go on with the messages", Duration::ZERO, writes_plan, true),
    ] {
        let world = World::new();
        let past = stopped_after_two(&world).await;
        sleep(after).await;
        let model = ScriptedModel::new(replies);
        let work = errand(&world, &model, &past).run(vec![], words);
        let (ended, ()) = join(work, they_say(&world, &["yes"][..usize::from(asks)])).await;
        let count = "4 of 4 messages sent. That was it.";
        assert!(matches!(&ended, Answer::Given(said) if said == count), "{ended:?}");
        assert_eq!(*world.desk.lines.borrow(), ["click 3 1", "click 4 1"]);
        let left = ["Ada", "Zoe"].map(str::to_owned).to_vec();
        let (asked, again) = (asked_about(&world), world.desk.again.take());
        match asks {
            true => assert_eq!((&asked[1..], again), (&[left][..], vec![])),
            false => assert_eq!((asked.len(), again), (1, vec![left])),
        }
        let mut shown = lists(&world);
        if asks {
            let left = plan(&["3. Ada: her post", "4. Zoe: her boat"], 0);
            assert_eq!(shown.remove(0), Plan { waits: true, ..left }, "they see those");
        }
        assert!(shown.iter().all(|list| list.steps.len() == 4 && list.is_agreed));
        let told = model.prompt(model.turns() - 3);
        for part in [
            "2 of 4 are over. Next: \"3. Ada: her post\". All of it, and these may go out:",
            "look before you do it. Do them one after another",
        ] {
            assert!(told.contains(part), "{part}: {told}");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn what_they_say_no_to_later_stays_where_it_was() {
    for words in ["go on", "go on with the messages"] {
        let world = World::new();
        let past = stopped_after_two(&world).await;
        sleep(LATER).await;
        let by_itself = words == "go on";
        let replies = [&["plan\nclick 3 1"][..], &["DONE All right."]].concat();
        let model = ScriptedModel::new(replies[usize::from(by_itself)..].to_vec());
        let work = errand(&world, &model, &past).run(vec![], words);
        let (ended, ()) = join(work, they_say(&world, &["no"])).await;
        assert!(
            matches!(&ended, Answer::Given(said) if said == "All right."),
            "{ended:?}"
        );
        assert_eq!(asked_about(&world)[1..], [["Ada", "Zoe"]]);
        assert!(world.desk.lines.borrow().is_empty(), "nothing goes out");
        assert_eq!(lists(&world).last(), Some(&Plan::default()));
        assert_eq!(past.list().unwrap().plan.agreed(), ["Ada", "Zoe"]);
        let told = model.prompt(model.turns() - 1);
        assert!(told.contains("they did not say yes"), "{told}");
    }
}

/// Whoever the model puts on the list later is on none that they said yes to.
#[tokio::test(start_paused = true)]
async fn their_yes_is_for_nobody_who_comes_later() {
    let world = World::new();
    let of_three = "messages \"Nora: her talk\" \"Theo: his photo\" \"Ada: her post\"";
    let model = ScriptedModel::new([
        &*format!("{of_three}\nplan \"4. Zoe: her boat\"\nclick 1 1"),
        "tick 1\nDONE",
        "DONE",
    ]);
    let work = errand(&world, &model, &Past::default());
    join(
        work.run(vec![], "tell each of them how good it was"),
        they_say(&world, &["yes"]),
    )
    .await;
    let shown = lists(&world);
    let with_her = shown.iter().find(|list| list.steps.len() == 4).unwrap();
    assert!(with_her.is_agreed && with_her.steps[3].is_added, "{with_her:?}");
    assert_eq!(with_her.agreed(), ["Nora", "Theo", "Ada"]);
}

/// One or two go out as they asked for them.
#[tokio::test(start_paused = true)]
async fn two_messages_are_no_list() {
    let world = World::new();
    let model = ScriptedModel::new([
        "messages \"Nora: her talk\" \"Theo: his photo\"",
        "click 1 1\nclick 2 1\nDONE Both.",
    ]);
    let ended = errand(&world, &model, &Past::default())
        .run(vec![], "tell Nora and Theo how good it was")
        .await;
    assert!(matches!(&ended, Answer::Given(said) if said == "Both."), "{ended:?}");
    assert!(asked_about(&world).is_empty(), "nobody asks");
    let told = model.prompt(1);
    assert!(
        told.contains("\"Theo: his photo\" (that is for three people or more"),
        "{told}"
    );
}
