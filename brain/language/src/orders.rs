//! What they asked for and what came of it, in the box and in the history.

/// What was done to something. `None`: nobody knows to what.
pub type ToIt = fn(it: Option<&str>) -> String;
/// What was done, and with what: a name, a text, a number.
pub type With = fn(what: &str) -> String;

#[derive(Debug)]
pub struct Texts {
    // What they said.
    pub not_understood: &'static str,
    pub without_words: &'static str,
    /// Another program asked for it.
    pub who_said: fn(who: &str, said: &str) -> String,
    /// In place of a text that is not kept.
    pub hidden: fn(letters: &str) -> String,

    pub ended: Ended,
    pub did: Did,
    pub why: Why,
}

/// How an order was over.
#[derive(Debug)]
pub struct Ended {
    pub done: &'static str,
    pub answered_you: &'static str,
    pub answered: &'static str,
    pub asked_you: &'static str,
    pub asked: &'static str,
    pub for_somebody_else: &'static str,
    pub went_on: &'static str,
    pub failed: &'static str,
    pub by_esc: &'static str,
    pub by_voice: &'static str,
    pub by_hand: &'static str,
    pub stopped: &'static str,
}

/// What it did, a line for each thing.
#[derive(Debug)]
pub struct Did {
    pub clicked: ToIt,
    pub double_clicked: ToIt,
    pub went_to: ToIt,
    pub typed: fn(text: &str, into: Option<&str>) -> String,

    // With keys, which are drawn after it.
    pub pressed: &'static str,
    pub held: &'static str,
    pub let_go: &'static str,
    /// After them: what it pressed them in.
    pub there: With,

    // The same where nobody knows which.
    pub pressed_hidden: fn(keys: &str, into: Option<&str>) -> String,
    pub held_it: With,
    pub let_go_of_it: With,
    pub everything: &'static str,
    pub mouse_button: &'static str,

    pub last_tab: &'static str,
    pub numbered_tab: With,
    pub chose: With,
    pub looked_at: With,
    pub opened: With,
    pub cancelled: &'static str,
    pub dragged: &'static str,
    pub moved: &'static str,
    pub scrolled: &'static str,
    pub copied: &'static str,
    pub waited: &'static str,
    pub looked_closer: &'static str,
    pub gave_time: &'static str,
    pub stopped: &'static str,
    pub looked_at_your_list: &'static str,
    pub made_a_list: With,
    pub crossed_off: &'static str,
    pub skipped_one: &'static str,
    pub one_did_not_work: &'static str,
    pub told_you: With,
    pub said_done: With,
    pub noted: With,
    pub put_on_your_list: With,
    pub took_off_your_list: With,
    pub remembered: With,
    pub forgot_it: With,
    pub began_a_task: With,
    pub learned: With,
    pub forgot: With,
    pub changed_your_shortcuts: &'static str,
    pub answered: &'static str,

    // On the screen.
    pub pointed_at: ToIt,
    pub highlighted: ToIt,
    pub circled: ToIt,
    pub wrote: &'static str,
    pub drew: &'static str,
    pub erased: &'static str,
    pub cleared: &'static str,
    pub reported: &'static str,

    pub no_command: With,
}

/// Why it did not do something.
#[derive(Debug)]
pub struct Why {
    pub you_said_no: &'static str,
    pub you_stopped_it: &'static str,
    pub you_did_not_answer: &'static str,
    pub you_said_something_else: &'static str,
    pub may_not: With,
}
