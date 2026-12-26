//! What waits for the user, on the clock of the test.

use super::super::asking::{ANNOUNCED, ANNOUNCED_UNSEEN, COMES_BACK, GO_BACK, SHOWN};
use super::*;
use crate::fakes::FAKE_TERMINAL;

/// One that waits for a yes, or one that is only announced.
fn asks(world: &mut World, by_itself: bool) {
    let what = if by_itself { "Send it" } else { "Send it?" };
    let question = json!({"confirm_id": "c", "summary": what, "countdown_s": 4, "by_itself": by_itself});
    world.brain.say("confirm.request", question);
    world.client.pump(Duration::ZERO).unwrap();
}

fn asked(mode: Mode, by_itself: bool) -> World {
    let mut world = world(mode, (mode == Mode::Background).then_some("Notes")).at_work();
    asks(&mut world, by_itself);
    world
}

/// The answers that the brain has got.
fn answers(world: &mut World) -> Vec<bool> {
    let replies = world.brain.told("confirm.reply");
    replies.iter().map(|reply| reply["approved"] == true).collect()
}

fn line(world: &World) -> Option<String> {
    world.client.standing().map(|stands| stands.line)
}

#[test]
fn a_yes_and_a_no_are_typed_in_two_languages() {
    for (typed, approved) in [
        ("yes", true),
        ("y", true),
        ("OK, go on", true),
        ("Sí", true),
        ("s", true),
        ("si", true),
        ("vale", true),
        ("no", false),
        ("N", false),
        ("don't send it", false),
        ("espera", false),
    ] {
        for mode in [Mode::Background, Mode::Drive] {
            let mut world = asked(mode, false);
            assert_eq!(line(&world).unwrap(), "Send it? yes or no:");
            world.client.answer(typed).unwrap();
            assert_eq!(answers(&mut world), [approved], "{typed}");
            assert_eq!(line(&world), None);
            // It was the answer, and nothing answers twice.
            world.client.answer("yes").unwrap();
            assert!(answers(&mut world).is_empty());
        }
    }
}

#[test]
fn what_is_neither_is_asked_for_again() {
    let mut world = asked(Mode::Drive, false);
    for typed in ["", "what does it say?", "thanks"] {
        world.client.answer(typed).unwrap();
        assert!(answers(&mut world).is_empty(), "{typed}");
        assert_eq!(world.client.words(), ["Type yes or no."], "{typed}");
    }
    assert!(line(&world).is_some());
}

#[test]
fn nobody_who_says_nothing_has_said_yes() {
    let mut world = asked(Mode::Drive, false);
    world.wait(Duration::from_secs(3));
    assert!(answers(&mut world).is_empty());
    world.wait(Duration::from_secs(2));
    assert_eq!(answers(&mut world), [false]);
}

/// The question says only how many messages they are.
#[test]
fn who_gets_a_message_is_there_before_they_are_asked() {
    const TO: [&str; 3] = ["1. Nora: her talk", "2. Theo: his photo", "3. Ada: her boat"];
    let mut world = world(Mode::Drive, None).at_work();
    let mut told = |done: usize, waits: bool| {
        let list = json!({"steps": TO, "done": done, "waits": waits});
        world.brain.say("plan.updated", list);
        world.client.pump(Duration::ZERO).unwrap();
        world.client.words()
    };
    assert_eq!(told(0, true), TO);
    for done in 0..=3 {
        assert!(told(done, false).is_empty(), "{done} went out, and they have read it");
    }
}

/// They get up to look for their card. "Yes" is no payment, as on the Mac.
#[test]
fn money_waits_until_they_say_that_it_pays() {
    let summary = "Pay $5? Say “yes, pay”";
    let question = json!({"confirm_id": "c", "summary": summary, "countdown_s": 4, "pays": true});
    for (typed, approved) in [("yes, pay", true), ("sí, paga", true), ("no", false), ("n", false)] {
        let mut world = world(Mode::Drive, None).at_work();
        world.brain.say("confirm.request", question.clone());
        world.client.pump(Duration::ZERO).unwrap();
        world.wait(Duration::from_secs(20 * 60));
        assert!(answers(&mut world).is_empty());
        assert_eq!(line(&world).unwrap(), format!("{summary} or no:"));
        for too_little in ["yes", "y", "OK", "send it"] {
            world.client.answer(too_little).unwrap();
            assert_eq!(world.client.words(), ["To pay, say “yes, pay”"], "{too_little}");
            assert!(answers(&mut world).is_empty(), "{too_little}");
        }
        world.client.answer(typed).unwrap();
        assert_eq!(answers(&mut world), [approved], "{typed}");
    }
}

/// They tick it in the window that it works in. The terminal stays where it is, and the brain
/// has to see that they have.
#[test]
fn what_only_they_can_do_waits_behind_the_window_that_they_do_it_in() {
    let begin = |mode: Mode| {
        let mut world = over_the_terminal(mode);
        world.brain.say("confirm.request", theirs());
        world.client.pump(Duration::ZERO).unwrap();
        world
    };
    for (typed, approved) in [
        ("done", true),
        ("Ya está.", true),
        ("y", true),
        ("leave it", false),
        ("n", false),
    ] {
        for mode in [Mode::Background, Mode::Drive] {
            let mut world = begin(mode);
            assert_eq!(line(&world).unwrap(), "Tick the box. Then type “done”, or “leave it”:");
            assert!(brought(&world).is_empty(), "nothing covers what they have to do");
            world.wait(Duration::from_secs(5));
            assert!(answers(&mut world).is_empty(), "the brain counts, and not the terminal");
            for not_yet in ["ok", "hold on", "what?"] {
                world.client.answer(not_yet).unwrap();
                assert_eq!(world.client.words(), ["Type done or leave it."], "{not_yet}");
            }
            world.client.answer(typed).unwrap();
            world.client.pump(Duration::ZERO).unwrap();
            world.wait(SHOWN);
            assert_eq!(answers(&mut world), [approved], "{typed}");
        }
    }
    let mut world = begin(Mode::Drive);
    let sees = |world: &mut World| {
        world.brain.heard();
        world.wait(Duration::from_secs(3));
        kinds(&world.brain.heard()).contains(&"picture")
    };
    assert!(sees(&mut world), "else nobody knows that they have ticked it");
    let front = |world: &World, window| {
        let mut desk = world.fakes.desk.borrow_mut();
        desk.windows.as_mut().unwrap().front = Some(window);
    };
    front(&world, FAKE_TERMINAL);
    assert!(!sees(&mut world), "they are here to type");
    front(&world, 7);
    assert!(sees(&mut world));
    world.brain.label(Label::Working);
    world.client.pump(Duration::ZERO).unwrap();
    assert_eq!(line(&world), None);
    assert!(brought(&world).is_empty(), "they are there already");
}

fn theirs() -> serde_json::Value {
    json!({"confirm_id": "c", "summary": "Tick the box", "countdown_s": 3, "theirs": true})
}

#[test]
fn what_is_only_announced_counts_down_and_goes_on() {
    let mut world = asked(Mode::Drive, true);
    let stands = |left: u64| format!("Send it in {left} s. Type no to stop it.");
    for left in (1..=ANNOUNCED.as_secs()).rev() {
        assert_eq!(line(&world), Some(stands(left)));
        assert!(answers(&mut world).is_empty());
        world.wait(Duration::from_secs(1));
    }
    assert_eq!(answers(&mut world), [true]);
    assert_eq!(line(&world), None);
}

/// The brain stops it at whatever is no yes, and the agent reads what they want
/// instead.
#[test]
fn what_is_announced_stops_at_any_other_word() {
    let mut world = asked(Mode::Drive, true);
    world.client.answer("to Ana, not to Bob").unwrap();
    let heard = world.brain.heard();
    assert_eq!(kinds(&heard), ["input.text.append"]);
    assert_eq!(heard[0].1, json!({"text": "to Ana, not to Bob"}));
    assert_eq!(line(&world), None);
    world.wait(ANNOUNCED);
    assert!(answers(&mut world).is_empty());
}

/// The brain says what that does, by the names that the protocol has.
fn asked_about(summary: &str, does: &[&str], by_itself: bool) -> World {
    let mut world = world(Mode::Drive, None).at_work();
    let question =
        json!({"confirm_id": "c", "summary": summary, "countdown_s": 4, "by_itself": by_itself, "does": does});
    world.brain.say("confirm.request", question);
    world.client.pump(Duration::ZERO).unwrap();
    world
}

/// They saw a wrong one among three messages and wanted them gone, and all three went out.
#[test]
fn a_word_for_something_else_is_no_yes() {
    for (summary, does, others, yeses) in [
        (
            "3 messages. Shall I send them?",
            "sends",
            ["Bórralos", "Delete them"],
            &["Envíalos", "Send them", "sí", "y", "vale"][..],
        ),
        (
            "Send the message to Ana?",
            "sends",
            ["Bórralo", "Ciérralo"],
            &["Envíalo", "Send it", "sí", "y", "vale"],
        ),
        (
            "Delete 14 photos?",
            "deletes",
            ["Envíalas", "Send them"],
            &["Bórralas", "Delete them", "sí"],
        ),
    ] {
        for words in others {
            let mut world = asked_about(summary, &[does], false);
            world.client.answer(words).unwrap();
            // In the language of the question, whatever they answer in.
            assert_eq!(world.client.words(), ["Type yes or no."], "{summary} {words}");
            assert!(world.brain.heard().is_empty(), "{summary} {words}");
            let stands = line(&world).unwrap();
            assert!(stands.starts_with(summary), "it still waits: {stands}");
            world.client.answer("no").unwrap();
            assert_eq!(answers(&mut world), [false], "{summary} {words}");
        }
        for words in yeses {
            let mut world = asked_about(summary, &[does], false);
            world.client.answer(words).unwrap();
            assert_eq!(answers(&mut world), [true], "{summary} {words}");
        }
    }
    // What is only announced stops, and the agent reads what they want instead.
    let mut world = asked_about("Send the message to Ana", &["sends"], true);
    world.client.answer("Bórralo").unwrap();
    let heard = world.brain.heard();
    assert_eq!(kinds(&heard), ["input.text.append"]);
    assert_eq!(heard[0].1, json!({"text": "Bórralo"}));
    assert_eq!(line(&world), None);
}

/// An older brain does not say it, and a newer one may have a name for it that nobody knows here.
#[test]
fn where_nobody_knows_what_it_does_every_word_that_lets_go_is_a_yes() {
    for (mut world, is_yes) in [
        (asked(Mode::Drive, false), true),
        (asked_about("Do it?", &[], false), true),
        (asked_about("Do it?", &["prints"], false), true),
        (asked_about("Do it?", &["prints", "sends"], false), false),
    ] {
        world.client.answer("Bórralo").unwrap();
        assert_eq!(answers(&mut world), vec![true; usize::from(is_yes)]);
        assert_eq!(line(&world).is_some(), !is_yes);
    }
}

/// So does the line that they read, which would otherwise be written over what
/// they type.
#[test]
fn the_clock_stands_still_for_whoever_types() {
    for escape in [false, true] {
        for (mode, by_itself) in [(Mode::Drive, true), (Mode::Drive, false), (Mode::Background, true)] {
            let mut world = asked(mode, by_itself);
            world.wait(Duration::from_millis(3500));
            world.user_does(UserEventKind::KeyDown { escape }, 5.0);
            world.client.pump(Duration::ZERO).unwrap();
            let stands = line(&world).unwrap();
            assert!(!by_itself || stands.contains(" in 2 s."), "{stands}");
            world.wait(Duration::from_secs(60));
            assert_eq!(line(&world), Some(stands));
            assert!(answers(&mut world).is_empty());
            world.client.answer("no").unwrap();
            world.client.pump(Duration::ZERO).unwrap();
            assert_eq!(answers(&mut world), [false], "{mode:?}");
        }
    }
}

/// Else a key by mistake would keep the agent waiting for two minutes.
#[test]
fn a_line_that_says_nothing_gives_them_all_the_time_again() {
    for typed in ["", "thanks"] {
        let mut world = asked(Mode::Drive, true);
        world.wait(Duration::from_secs(4));
        world.user_does(UserEventKind::KeyDown { escape: false }, 5.0);
        world.wait(Duration::from_secs(9));
        world.client.answer(typed).unwrap();
        assert_eq!(line(&world).unwrap(), "Send it in 5 s. Type no to stop it.");
        assert!(world.client.words().is_empty() && answers(&mut world).is_empty());
        world.wait(ANNOUNCED);
        assert_eq!(answers(&mut world), [true]);
    }
}

#[test]
fn what_they_type_in_another_window_is_no_answer() {
    for mode in [Mode::Drive, Mode::Background] {
        let mut world = over_the_terminal(mode);
        asks(&mut world, true);
        // They have gone back to it.
        world.fakes.desk.borrow_mut().windows.as_mut().unwrap().front = Some(7);
        world.user_does(UserEventKind::KeyDown { escape: false }, 5.0);
        world.wait(ANNOUNCED);
        world.wait(SHOWN);
        assert_eq!(answers(&mut world), [true], "{mode:?}");
    }
}

/// The terminal would read it as their answer.
#[test]
fn a_line_that_types_waits_until_the_question_is_over() {
    for (by_itself, typed) in [(false, "no"), (false, "yes"), (true, "yes")] {
        let mut world = asked(Mode::Drive, by_itself);
        assert_eq!(world.does(&["type \"yes\"", "press return"]), [""; 0]);
        world.wait(Duration::from_secs(1));
        assert!(world.posted().is_empty() && world.results().is_empty());
        world.client.answer(typed).unwrap();
        world.client.pump(Duration::ZERO).unwrap();
        assert_eq!(world.results(), ["ok"; 2]);
        assert!(!world.posted().is_empty());
    }
}

#[test]
fn whoever_types_an_answer_does_not_take_over() {
    let mut world = world(Mode::Drive, None).at_work();
    assert_eq!(world.does(&["move 10 72", "hold mouse"]), ["ok"; 2]);
    asks(&mut world, false);
    let types = |world: &World| {
        world.user_does(UserEventKind::KeyDown { escape: false }, 5.0);
        world.user_does(UserEventKind::MouseDown, 5.1);
    };
    types(&world);
    world.client.pump(Duration::ZERO).unwrap();
    // The Return of their answer is seen only with the answer.
    types(&world);
    world.client.answer("yes").unwrap();
    world.client.pump(Duration::ZERO).unwrap();
    let heard = world.brain.heard();
    assert_eq!(kinds(&heard), ["picture", ev::FRAME_META, "confirm.reply"]);
    // From here on they do again.
    types(&world);
    world.client.pump(Duration::ZERO).unwrap();
    assert!(kinds(&world.brain.heard()).contains(&"computer.input.nack"));
}

#[test]
fn escape_twice_stops_what_waits_for_them() {
    for by_itself in [false, true] {
        let mut world = asked(Mode::Drive, by_itself);
        world.escape_twice();
        world.client.pump(Duration::ZERO).unwrap();
        let heard = world.brain.heard();
        assert_eq!(
            (kinds(&heard), &heard[0].1["scope"]),
            (vec!["computer.input.nack"], &json!("escape"))
        );
        assert_eq!(line(&world), None);
        // One that was on its way asks nobody any more.
        asks(&mut world, by_itself);
        assert_eq!(line(&world), None);
        world.wait(ANNOUNCED);
        assert!(answers(&mut world).is_empty());
    }
}

#[test]
fn it_is_gone_when_the_brain_goes_on_without_an_answer() {
    for label in [Label::Working, Label::Listening] {
        let mut world = asked(Mode::Drive, false);
        world.brain.label(Label::Asking);
        world.client.pump(Duration::ZERO).unwrap();
        assert!(line(&world).is_some());
        world.brain.label(label);
        world.client.pump(Duration::ZERO).unwrap();
        assert_eq!(line(&world), None);
    }
}

#[test]
fn they_are_asked_in_the_language_that_they_write() {
    let mut world = world(Mode::Drive, None).at_work();
    world.client.ask("Envíaselo a Ana").unwrap();
    world.brain.heard();
    for (by_itself, stands) in [
        (false, "Send it? sí o no:"),
        (true, "Send it en 5 s. Escribe no para pararlo."),
    ] {
        asks(&mut world, by_itself);
        assert_eq!(line(&world).unwrap(), stands);
    }
    asks(&mut world, false);
    world.client.answer("¿qué?").unwrap();
    assert_eq!(world.client.words(), ["Escribe sí o no."]);
}

/// They type what they would say.
#[test]
fn whoever_speaks_another_language_reads_what_to_type_in_that_one() {
    let french = Tongue::chosen("fr", &[]);
    let says = &french.texts().terminal;
    for (by_itself, stands) in [
        (false, says.yes_or_no("non", "Send it?", "oui")),
        (true, says.goes_by_itself("non", "5", "Send it")),
    ] {
        for (typed, approved) in [("Oui.", true), ("non", false)] {
            let mut world = world(Mode::Drive, None).at_work();
            world.client.tongue = french;
            asks(&mut world, by_itself);
            assert_eq!(line(&world).unwrap(), stands);
            if !by_itself {
                world.client.answer("quoi ?").unwrap();
                assert_eq!(world.client.words(), [says.type_yes_or_no("non", "oui")]);
            }
            world.client.answer(typed).unwrap();
            assert_eq!(answers(&mut world), [approved], "{typed}");
        }
    }
}

/// Another program has asked for it in its own, or they have gone on in another one since.
#[test]
fn what_stands_beside_a_question_is_in_the_language_of_that() {
    let mut world = world(Mode::Drive, None).at_work();
    let (english, spanish) = ("Send it to Ana", "Envíaselo a Ana");
    for (writes, language, kind, stands, then) in [
        (spanish, "en", None, "Safari yes or no:", "Type yes or no."),
        (english, "es", None, "Safari sí o no:", "Escribe sí o no."),
        (spanish, "en", Some("pays"), "Safari or no:", "To pay, say “yes, pay”"),
        (
            spanish,
            "en",
            Some("theirs"),
            "Safari. Then type “done”, or “leave it”:",
            "Type done or leave it.",
        ),
        // Whatever they type stops that.
        (
            english,
            "es",
            Some("by_itself"),
            "Safari en 5 s. Escribe no para pararlo.",
            "",
        ),
    ] {
        world.client.ask(writes).unwrap();
        let mut question = json!({"confirm_id": "c", "summary": "Safari", "language": language, "countdown_s": 4});
        kind.into_iter().for_each(|kind| question[kind] = json!(true));
        world.brain.say("confirm.request", question);
        world.client.pump(Duration::ZERO).unwrap();
        assert_eq!(line(&world).unwrap(), stands);
        world.client.answer("Safari?").unwrap();
        assert_eq!(world.client.words().concat(), then);
    }
}

#[test]
fn where_nobody_is_the_answer_is_no() {
    let mut world = world(Mode::Background, Some("Notes")).at_work();
    world.client.terms.answers = false;
    asks(&mut world, false);
    assert_eq!(answers(&mut world), [false]);
    assert_eq!(line(&world), None);
    let words = world.client.words().concat();
    assert_eq!(
        words,
        "not done without your yes, and nobody is here to give it: Send it?"
    );
    world.brain.say("confirm.request", theirs());
    world.client.pump(Duration::ZERO).unwrap();
    assert_eq!(answers(&mut world), [false]);
    assert_eq!(world.client.words(), ["nobody is here to do it: Tick the box"]);
}

/// It works in the window of an app, over the terminal that they typed in.
fn over_the_terminal(mode: Mode) -> World {
    let world = world(mode, (mode == Mode::Background).then_some("Notes")).at_work();
    let mut desk = world.fakes.desk.borrow_mut();
    desk.shows(7, "app", "");
    desk.windows.as_mut().unwrap().front = Some(7);
    drop(desk);
    world
}

fn brought(world: &World) -> Vec<u64> {
    std::mem::take(&mut world.fakes.desk.borrow_mut().brought)
}

/// Nobody reads a question that stands behind a window, and the click that they
/// say yes to would hit the terminal.
#[test]
fn the_terminal_comes_forward_for_a_question_and_the_app_for_what_follows() {
    for typed in ["yes", "no"] {
        let mut world = over_the_terminal(Mode::Drive);
        asks(&mut world, false);
        assert_eq!(brought(&world), [FAKE_TERMINAL]);
        world.client.answer(typed).unwrap();
        assert_eq!(brought(&world), [7]);
        world.wait(SHOWN);
        assert_eq!(answers(&mut world), [typed == "yes"]);
    }
    // They say what they want instead, or nothing.
    let mut world = over_the_terminal(Mode::Drive);
    asks(&mut world, true);
    world.client.answer("to Ana").unwrap();
    assert_eq!(brought(&world), [FAKE_TERMINAL, 7]);
    let mut world = over_the_terminal(Mode::Drive);
    asks(&mut world, true);
    world.wait(ANNOUNCED + Duration::from_secs(1));
    assert_eq!(
        (brought(&world), answers(&mut world)),
        (vec![FAKE_TERMINAL, 7], vec![true])
    );
    // In the background nothing depends on what is in front.
    let mut world = over_the_terminal(Mode::Background);
    asks(&mut world, false);
    world.client.answer("yes").unwrap();
    assert!(brought(&world).is_empty());
    assert_eq!(answers(&mut world), [true]);
}

/// While a model was looked for, they went to their browser.
#[test]
fn a_question_comes_forward_in_the_terminal_that_it_was_started_from() {
    let world = world(Mode::Drive, None);
    let mut desk = world.fakes.desk.borrow_mut();
    desk.shows(7, "browser", "");
    desk.windows.as_mut().unwrap().front = Some(7);
    desk.terminal = Some(FAKE_TERMINAL);
    drop(desk);
    let mut world = world.at_work();
    asks(&mut world, true);
    assert_eq!(brought(&world), [FAKE_TERMINAL]);
    world.client.answer("yes").unwrap();
    assert_eq!(brought(&world), [7]);
}

/// With the terminal over it the place of the click would look different, and the
/// brain would not click there after their yes.
#[test]
fn the_brain_sees_the_screen_without_the_question() {
    for typed in ["yes", "no"] {
        let mut world = over_the_terminal(Mode::Drive);
        asks(&mut world, false);
        world.wait(Duration::from_secs(3));
        assert!(world.brain.heard().is_empty());
        world.client.answer(typed).unwrap();
        // It is in front again, and maybe not on the screen yet.
        world.client.pump(Duration::ZERO).unwrap();
        assert!(world.brain.heard().is_empty());
        world.wait(SHOWN);
        assert_eq!(
            kinds(&world.brain.heard()),
            ["picture", ev::FRAME_META, "confirm.reply"]
        );
    }
    // They say what they want instead, and the next picture is of the app again.
    let mut world = over_the_terminal(Mode::Drive);
    asks(&mut world, true);
    world.wait(Duration::from_secs(3));
    world.client.answer("to Ana").unwrap();
    world.client.pump(Duration::ZERO).unwrap();
    assert_eq!(kinds(&world.brain.heard()), ["input.text.append"]);
    world.wait(LOOK_AGAIN * 20);
    assert!(kinds(&world.brain.heard()).contains(&"picture"));
    // In the background nothing covers what it sees.
    let mut world = over_the_terminal(Mode::Background);
    asks(&mut world, false);
    world.wait(Duration::from_secs(3));
    assert!(kinds(&world.brain.heard()).contains(&"picture"));
}

#[test]
fn nothing_is_done_when_the_app_does_not_come_back() {
    let mut world = over_the_terminal(Mode::Drive);
    asks(&mut world, false);
    world.fakes.desk.borrow_mut().stuck.push(7);
    world.client.answer("yes").unwrap();
    world.client.pump(Duration::ZERO).unwrap();
    assert!(answers(&mut world).is_empty());
    // It is answered, and nobody reads the question again.
    assert_eq!(line(&world), None);
    world.wait(COMES_BACK);
    assert_eq!(answers(&mut world), [false]);
    let words = world.client.words().concat();
    assert_eq!(
        words,
        "not done: the window that it works in did not come back to the front"
    );
}

/// As on Wayland.
#[test]
fn where_no_program_brings_a_window_they_have_time_to_go_back() {
    let silent = |by_itself| {
        let mut world = world(Mode::Drive, None).at_work();
        world.fakes.desk.borrow_mut().windows = None;
        asks(&mut world, by_itself);
        world
    };
    for by_itself in [false, true] {
        let mut world = silent(by_itself);
        world.client.answer("yes").unwrap();
        assert_eq!(
            line(&world).unwrap(),
            "Click the window that it works in. It goes on in 3 s."
        );
        // What they type by then goes nowhere.
        world.client.answer("no").unwrap();
        world.wait(Duration::from_secs(2));
        assert!(answers(&mut world).is_empty());
        world.wait(GO_BACK - Duration::from_secs(2));
        assert_eq!(answers(&mut world), [true]);
    }
    // Whoever said nothing is not in the terminal, or has only begun to type: nobody
    // sees that, so it takes longer.
    let mut world = silent(true);
    assert_eq!(line(&world).unwrap(), "Send it in 10 s. Type no to stop it.");
    world.wait(ANNOUNCED_UNSEEN - Duration::from_secs(1));
    assert!(answers(&mut world).is_empty());
    world.wait(Duration::from_secs(1));
    assert_eq!(answers(&mut world), [true]);
    let mut world = silent(false);
    world.client.answer("no").unwrap();
    assert_eq!(answers(&mut world), [false]);
}
