use crate::orders::{Did, Ended, Texts, Why};

pub const TEXTS: Texts = Texts {
    not_understood: "Not understood",
    without_words: "Without words",
    who_said: |who, said| format!("{who}: {said}"),
    hidden: |letters| match letters {
        "1" => "1 hidden letter".into(),
        _ => format!("{letters} hidden letters"),
    },

    ended: Ended {
        done: "Done",
        answered_you: "It answered you",
        answered: "It answered",
        asked_you: "It asked you something",
        asked: "It asked something",
        for_somebody_else: "It was for somebody else",
        went_on: "You went on before it was done",
        failed: "It did not work",
        by_esc: "You stopped it with Esc",
        by_voice: "You stopped it by voice",
        by_hand: "You stopped it",
        stopped: "It was stopped",
    },

    did: Did {
        clicked: |it| to_it("Clicked", it),
        double_clicked: |it| to_it("Double-clicked", it),
        went_to: |it| to_it("Went to", it.or(Some("something"))),
        typed: |text, into| into_it("Typed", text, into),

        pressed: "Pressed",
        held: "Held",
        let_go: "Let go of",
        there: |it| format!("in {it}"),

        pressed_hidden: |keys, into| into_it("Pressed", keys, into),
        held_it: |it| format!("Held {it}"),
        let_go_of_it: |it| format!("Let go of {it}"),
        everything: "everything",
        mouse_button: "the mouse button",

        last_tab: "Went to the last tab of the terminal",
        numbered_tab: |number| format!("Went to tab {number} of the terminal"),
        chose: |command| format!("Chose {command}"),
        looked_at: |page| format!("Looked at {page}"),
        opened: |it| format!("Opened {it}"),
        cancelled: "Cancelled what an app asked",
        dragged: "Dragged",
        moved: "Moved the pointer",
        scrolled: "Scrolled",
        copied: "Copied a picture",
        waited: "Waited",
        looked_closer: "Looked closer",
        gave_time: "Gave you time to look",
        stopped: "Stopped what went on",
        looked_at_your_list: "Looked at your list",
        made_a_list: |of| format!("Made a list of {of}"),
        crossed_off: "Crossed one off the list",
        skipped_one: "Skipped one of the list",
        one_did_not_work: "Could not do one of the list",
        told_you: |what| format!("Told you something: {what}"),
        said_done: |what| format!("Said that it was done: {what}"),
        noted: |what| format!("Took a note: {what}"),
        put_on_your_list: |what| format!("Put it on your list: {what}"),
        took_off_your_list: |what| format!("Took it off your list: {what}"),
        remembered: |what| format!("Will remember it: {what}"),
        forgot_it: |what| format!("Forgot it: {what}"),
        began_a_task: |what| format!("Began a task in the background: {what}"),
        learned: |word| format!("Learned a word: {word}"),
        forgot: |word| format!("Forgot a word: {word}"),
        changed_your_shortcuts: "Changed your shortcuts",
        answered: "Answered",

        pointed_at: |it| to_it("Pointed at", it.or(Some("something"))),
        highlighted: |it| to_it("Highlighted", it.or(Some("something"))),
        circled: |it| to_it("Circled", it.or(Some("something"))),
        wrote: "Wrote something on the screen",
        drew: "Drew something on the screen",
        erased: "Erased a drawing",
        cleared: "Cleared the drawings",
        reported: "Wrote a report on GitHub, for you to send",

        no_command: |line| format!("Wrote what is no command: {line}"),
    },

    why: Why {
        you_said_no: "you said no",
        you_stopped_it: "you stopped it",
        you_did_not_answer: "you were asked, and did not answer",
        you_said_something_else: "you were asked, and said something else",
        may_not: |why| format!("it may not do that: {why}"),
    },
};

fn to_it(did: &str, it: Option<&str>) -> String {
    it.map_or_else(|| did.to_owned(), |it| format!("{did} {it}"))
}

fn into_it(did: &str, what: &str, it: Option<&str>) -> String {
    it.map_or_else(|| format!("{did} {what}"), |it| format!("{did} {what} in {it}"))
}
