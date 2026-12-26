use std::slice;

use dardo_gate::AskedFor;
use dardo_lines::testing::element;

use super::*;
use crate::session::asked::Cause;

/// These are pressed to pay for it, one after the other.
fn presses(asked: &Asked, names: &[&str]) {
    for name in names {
        asked.acts();
        asked.presses_to_pay(Some(&element("AXButton", name)));
    }
}

/// The names of all that may be paid for what they want now, or was refused.
fn known(asked: &Asked) -> Vec<String> {
    let open = asked.leaves_open();
    let name = |it: &Pressed| it.button.as_ref().unwrap().name().to_owned();
    open.pressed.iter().map(name).collect()
}

/// Two copies side by side, after one payment that both know.
fn side_by_side() -> [Asked; 2] {
    let first = Asked::default();
    presses(&first, &["Pay water"]);
    let second = Asked::default();
    second.takes_up(&first.leaves_open());
    [first, second]
}

/// They have asked for this, and somebody begins with it who knows nothing yet.
fn asks(payments: &Payments, words: &str) -> Asked {
    let asked = Asked::default();
    payments.begin(&asked, || asked.asks_anew(words));
    asked
}

/// The same, of another program.
fn a_program_asks(payments: &Payments) -> Asked {
    let cause = Cause {
        asked: AskedFor::by_a_program("Claude Code"),
        ..Cause::default()
    };
    let asked = Rc::into_inner(Asked::once(cause)).unwrap();
    payments.begin(&asked, || asked.asks_anew("order the tea"));
    asked
}

#[test]
fn what_the_one_pressed_is_known_to_the_other() {
    let [first, second] = side_by_side();
    presses(&second, &["Pay gas"]);
    first.takes_up(&second.leaves_open());
    assert_eq!(known(&first), ["Pay water", "Pay gas"]);
    // It has the next number, though somebody else pressed the last one.
    presses(&first, &["Pay rent"]);
    second.takes_up(&first.leaves_open());
    assert_eq!(known(&second), ["Pay water", "Pay gas", "Pay rent"]);
}

/// "What time is it?" is said to the conversation while a job pays.
#[test]
fn what_they_say_to_the_one_takes_nothing_from_the_other() {
    let [job, conversation] = side_by_side();
    conversation.hear("what time is it?", true, false);
    assert_eq!(
        (known(&conversation).len(), conversation.can_be_tried_again()),
        (0, true)
    );
    job.takes_up(&conversation.leaves_open());
    assert_eq!(known(&job), ["Pay water"]);
    conversation.takes_up(&job.leaves_open());
    assert_eq!(known(&conversation), ["Pay water"], "once, and for what they want now");
}

/// Whichever copy is brought to the other, and also when they have asked for something else since.
#[test]
fn what_the_page_said_stays_said() {
    for is_paid in [true, false] {
        for is_newer in [true, false] {
            let [first, second] = side_by_side();
            first.is_answered(is_paid);
            let (from, to) = if is_newer { (&first, &second) } else { (&second, &first) };
            to.takes_up(&from.leaves_open());
            assert_eq!(
                (known(to).is_empty(), to.was_refused(), to.may_be_paid()),
                (is_paid, !is_paid, None),
                "{is_paid}, {is_newer}"
            );
        }
        let [first, second] = side_by_side();
        second.hear("what time is it?", true, false);
        first.is_answered(is_paid);
        second.takes_up(&first.leaves_open());
        assert_eq!(second.can_be_tried_again(), !is_paid);
    }
    // The app says that it did not press that one.
    let [first, second] = side_by_side();
    presses(&first, &["Pay gas"]);
    second.takes_up(&first.leaves_open());
    first.was_not_pressed();
    second.takes_up(&first.leaves_open());
    assert_eq!(known(&second), ["Pay water"]);
}

/// The card was declined, and then it was tried again.
#[test]
fn what_was_tried_again_is_over_with_that_try() {
    let [first, second] = side_by_side();
    first.is_answered(false);
    presses(&first, &["Try again"]);
    second.takes_up(&first.leaves_open());
    assert_eq!(
        (known(&second), second.was_refused()),
        (vec!["Try again".into()], false)
    );
    first.is_answered(true);
    second.takes_up(&first.leaves_open());
    assert!(known(&second).is_empty());
}

/// The model that goes on with it is another one than the one that has heard it.
#[test]
fn each_model_hears_once_that_it_may_be_paid() {
    let button = element("AXButton", "Pay water");
    let [first, second] = side_by_side();
    let third = Asked::default();
    for asked in [&first, &second, &third] {
        asked.takes_up(&first.leaves_open());
        assert!(asked.may_be_paid_by(&button));
    }
    for asked in [&first, &second, &third] {
        asked.takes_up(&first.leaves_open());
        assert!(!asked.may_be_paid_by(&button), "it has heard that");
    }
}

/// "Pay the bill", and nobody knows what came of it.
#[test]
fn whatever_begins_next_knows_what_may_be_paid() {
    // `acts`: something is done for it. `is_known`: that one is still what they want.
    for (requests, is_known, is_open) in [
        (&[("yes", true)][..], true, true),
        (&[("try it", true)], true, true),
        (&[("open the calendar", true)], false, true),
        (&[("open the calendar", true), ("try it", false)], false, true),
        (&[("open the calendar", true), ("read my mail", false)], false, false),
        // That was read to them, and nothing was done.
        (&[("what does it say?", false), ("read it to me", false)], false, true),
        (&[("what does it say?", false), ("then try it", false)], true, true),
        (
            &[
                ("open the calendar", true),
                ("what time is it?", false),
                ("try it", false),
            ],
            false,
            false,
        ),
    ] {
        let payments = Rc::new(Payments::default());
        let request = |words: &str, acts: bool, pays: &[&str]| {
            let asked = Rc::new(asks(&payments, words));
            let _pressing = Pressing::begin(&payments, &asked);
            if acts {
                asked.acts();
            }
            presses(&asked, pays);
            asked
        };
        let mut last = request("pay the bill", true, &["Pay"]);
        for &(words, acts) in requests {
            last = request(words, acts, &[]);
        }
        assert_eq!(
            (last.was_pressed(), last.can_be_tried_again()),
            (is_known, is_open),
            "{requests:?}"
        );
    }
}

/// "Buy now" leads to "Place order", whoever goes on with that request. For any other one it was a payment of its own.
#[test]
fn only_what_was_pressed_for_the_same_request_is_a_step_on_the_way() {
    let is_a_step = |asked: &Asked| {
        let order = element("AXButton", "Place order");
        asked.goes_on_to(&order, slice::from_ref(&order));
        assert!(asked.was_pressed());
        asked.may_be_paid().is_none()
    };
    let bought = || {
        let payments = Payments::default();
        let first = asks(&payments, "buy the coffee");
        presses(&first, &["Buy now"]);
        payments.left_by(&first);
        (payments, first)
    };
    for (words, is_the_same) in [("yes", true), ("buy the tea as well", false), ("pay the rest", false)] {
        let next = asks(&bought().0, words);
        assert_eq!(is_a_step(&next), is_the_same, "{words}");
    }
    // It is handed over, or it made room and goes on, also after something else that they asked for.
    let (payments, first) = bought();
    asks(&payments, "what time is it?");
    let job = Asked::default();
    job.takes_up(&first.leaves_open());
    payments.begin(&job, || ());
    assert!(is_a_step(&job));
    // By the time that the job has ended they want something else of whoever handed it over.
    let (payments, first) = bought();
    let conversation = asks(&payments, "and what does the tea cost?");
    conversation.takes_up(&first.leaves_open());
    assert!(!is_a_step(&conversation));
    // Nor does another program make a step of it, for itself or for them.
    let (payments, _) = bought();
    let program = a_program_asks(&payments);
    assert!(!is_a_step(&program));
    payments.left_by(&program);
    assert_eq!(asks(&payments, "yes").may_be_paid().as_deref(), Some("Buy now"));
}

/// It was one as far as anybody could tell in the first request. But what came after it was never pressed, or is paid and
/// was another bill. So nobody knows anything of the first one, and it is all that there is.
#[test]
fn what_looked_like_a_step_on_the_way_may_be_paid_in_the_next_request() {
    let gas = element("AXButton", "Pay gas");
    for is_pressed in [false, true] {
        let payments = Payments::default();
        let first = asks(&payments, "pay both bills");
        presses(&first, &["Pay water"]);
        first.goes_on_to(&gas, slice::from_ref(&gas));
        assert_eq!(first.may_be_paid(), None, "the second one goes as the first one did");
        if is_pressed {
            first.presses_to_pay(Some(&gas));
            first.is_answered(true);
        }
        payments.left_by(&first);
        let next = asks(&payments, "pay the rest");
        assert_eq!(next.may_be_paid().as_deref(), Some("Pay water"), "{is_pressed}");
    }
}

/// It neither ends what they want nor makes anything last that was over.
#[test]
fn what_another_program_asks_for_says_nothing_of_what_they_want() {
    for (acts, is_open) in [(true, false), (false, true)] {
        let payments = Payments::default();
        let first = asks(&payments, "pay the bill");
        presses(&first, &["Pay"]);
        payments.left_by(&first);
        let second = asks(&payments, "open the calendar");
        if acts {
            second.acts();
        }
        payments.left_by(&second);
        a_program_asks(&payments);
        assert_eq!(asks(&payments, "read my mail").can_be_tried_again(), is_open);
    }
}

/// The conversation did something long ago, and what they typed since was only a question.
#[test]
fn only_what_was_done_since_they_asked_last_ends_it() {
    let payments = Payments::default();
    let conversation = asks(&payments, "open the calendar");
    conversation.acts();
    payments.left_by(&conversation);
    let typed = asks(&payments, "pay the bill");
    presses(&typed, &["Pay"]);
    payments.left_by(&typed);
    asks(&payments, "what does it say?");
    payments.begin(&conversation, || conversation.asks_anew("and further down?"));
    assert!(conversation.can_be_tried_again());
}

/// "Try again" says itself what it is about, whatever they have asked for since.
#[test]
fn a_button_that_tries_again_is_about_the_payment_before() {
    let asked = Asked::default();
    presses(&asked, &["Pay"]);
    asked.hear("press the blue one", true, false);
    asked.comes_back_to(&element("AXButton", "Pay"));
    assert_eq!(asked.may_be_paid(), None, "that can be another bill");
    asked.comes_back_to(&element("AXButton", "Try again"));
    assert_eq!(asked.may_be_paid().as_deref(), Some("Pay"));
}
