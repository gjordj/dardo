//! One thing that the user asked for, or another program: its line in a list, all
//! there is to know of it, and that as a text.

use dardo_app::Wish;
use dardo_app::words::{self, Came, Keyed};
use dardo_language::window::Texts;
use dardo_language::{ENGLISH, Written, texts};
use dardo_protocol::brain::{By, End, Order, OrderBegan, OrderLine};

use super::{apart, capital, with_a_note};
use crate::clock::Clock;
use crate::page::{Mark, Page, Row, bare, button, line, picture, sentence};

/// Its line among others. `when`: what they do not say of that yet.
pub fn line_of(order: &Order, when: String, reads: Option<Written>) -> Row {
    // Nothing is to be said of what is done.
    let mark = sign(order).filter(|sign| *sign == Mark::Failed);
    let row = line(words::asked(order, reads)).noted(when).cut();
    with_a_sign(row, mark, reads)
}

/// The same of one that goes on.
pub fn line_of_open(order: &OrderBegan, when: String, reads: Option<Written>) -> Row {
    let row = line(words::asks(order, reads)).noted(when).cut();
    with_a_sign(row, Some(Mark::Runs), reads)
}

fn with_a_sign(row: Row, sign: Option<Mark>, reads: Option<Written>) -> Row {
    sign.into_iter().fold(row, |row, sign| row.marked(sign, texts(reads)))
}

/// `None`: it is not done, and nothing went wrong.
fn sign(order: &Order) -> Option<Mark> {
    match order.ended {
        End::Done => Some(Mark::Done),
        End::Failed => Some(Mark::Failed),
        ended if ended.is_stop() => Some(Mark::Failed),
        _ => None,
    }
}

/// In the language of the clock.
pub fn page_of(order: &Order, clock: &Clock) -> Page {
    let reads = clock.language;
    let texts = &texts(reads).window;
    let text = text(order, clock);
    let copy = button(texts.copy, move |own| own.copy(text.clone()));
    let again = words::to_say_again(order).map(|said| {
        let said = said.to_owned();
        button(texts.rehearse, move |own| own.wish(Wish::Rehearse(said.clone())))
    });
    let buttons = again.into_iter().fold(bare(copy), Row::with);
    let ended = with_a_sign(line(words::ended(order, reads)), sign(order), reads);
    let all = [
        vec![sentence(words::asked(order, reads))],
        with_a_note(ended, words::why(order, reads).as_deref().map(capital)),
        vec![
            line(began(order, texts)).noted(when(order, clock, texts)),
            line(texts.took).noted(clock.took(seconds(order.took_ms))),
            buttons.leading().loose(),
        ],
        lines(order, clock),
    ];
    Page(all.into_iter().flatten().collect())
}

fn began(order: &Order, texts: &Texts) -> &'static str {
    match order.by {
        _ if order.who.is_some() => texts.was_asked,
        By::Voice => texts.was_said,
        By::Typed => texts.was_typed,
        By::Again => texts.went_on,
    }
}

fn when(order: &Order, clock: &Clock, texts: &Texts) -> String {
    let [day, time] = [clock.day_name(order.at), clock.time(order.at)];
    texts.when(order.app.as_deref(), &day, &time)
}

/// Each with how long it was after the one before it, and under one that opened
/// something a picture of that, if there is one.
fn lines(order: &Order, clock: &Clock) -> Vec<Row> {
    let before = [0].into_iter().chain(order.did.iter().map(|line| line.after_ms));
    let lines = order.did.iter().zip(before);
    let rows = lines.flat_map(|(line, before)| {
        let took = clock.took(seconds(line.after_ms - before));
        let did = one_of_them(line, took, clock.language);
        let seen = line.seen.as_ref().map(|path| picture(path, texts(clock.language)));
        [Some(did), seen].into_iter().flatten()
    });
    apart(rows.collect())
}

/// Its sign says whether it worked. Why it did not is in what "Copy" gives.
fn one_of_them(did: &OrderLine, took: String, reads: Option<Written>) -> Row {
    let row = match words::keyed(did, reads) {
        Some(Keyed { did, keys, there }) => line(did).keyed(keys, there, texts(reads)),
        None => line(words::did(did, reads)),
    };
    let sign = match words::came(did, reads) {
        Came::Done => Some(Mark::Done),
        // Nobody knows whether that went wrong.
        Came::NothingChanged => None,
        Came::NotDone(_) => Some(Mark::Failed),
    };
    with_a_sign(row.noted(took).cut(), sign, reads)
}

/// For whoever has to find out what went wrong, so it is in English whatever they read:
/// with every line as it was written, when it was over, and why it did not work.
fn text(order: &Order, clock: &Clock) -> String {
    let clock = Clock {
        language: None,
        ..*clock
    };
    let began = began(order, &ENGLISH.window);
    let app = order.app.as_ref().map(|app| format!(", in {app}")).unwrap_or_default();
    let why = words::why(order, None).map(|why| format!(": {why}"));
    let [date, time] = [clock.date_name(order.at), clock.time(order.at)];
    let mut text = vec![
        words::asked(order, None),
        words::ended(order, None).to_owned() + &why.unwrap_or_default(),
        format!("{began} on {date} at {time}{app}"),
        format!("Took {}", clock.took(seconds(order.took_ms))),
    ];
    text.extend(order.did.iter().map(|did| {
        let OrderLine {
            line, wrote, on, how, ..
        } = did;
        let wrote = wrote.as_ref().map(|wrote| format!(" for {wrote}")).unwrap_or_default();
        let on = on.as_ref().map(|on| format!(" on {on}")).unwrap_or_default();
        let why = words::explained(did, None);
        let why = why.map(|why| format!(": {why}")).unwrap_or_default();
        format!("{:.2} s  {line}{wrote}{on} ({how}){why}", seconds(did.after_ms))
    }));
    text.join("\n")
}

fn seconds(milliseconds: i64) -> f64 {
    milliseconds as f64 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::Todo;
    use crate::page::Gap;
    use crate::testing::samples::{NOW, asked_by, did, order, own};

    const AGAIN: &str = "Show what it would do";
    const PICTURE: &str = "/home/ana/.dardo/pictures/2025-12-22 15.03.02.118.jpg";

    /// The words of every row, with its keys, its note and its sign, or the path of
    /// its picture.
    fn read(page: &Page) -> Vec<String> {
        let read = |row: &Row| {
            let sign = match row.mark {
                Some(Mark::Done) => "+",
                Some(Mark::Failed) => "x",
                _ => "",
            };
            let keys = row.keys.as_ref().map(|(_, heard)| format!("[{heard}]"));
            let keys = keys.unwrap_or_default();
            let picture = row.picture.as_deref().unwrap_or_default();
            let mut read = vec![&*row.words, &*keys, &*row.then, &*row.note, sign, picture];
            read.retain(|part| !part.is_empty());
            read.join(" ")
        };
        page.0.iter().map(read).collect()
    }

    fn shown(order: &Order) -> Page {
        page_of(order, &own().clock)
    }

    fn dentist() -> Order {
        Order {
            app: Some("Calendar".into()),
            did: vec![
                OrderLine {
                    seen: Some(PICTURE.into()),
                    ..did("open \"Calendar\"", None, "ok", 910)
                },
                OrderLine {
                    wrote: Some("click @\"Month\"".into()),
                    ..did("click 80 40", Some("\"Next week\""), "ok", 1200)
                },
                did("click 712 116", Some("\"New Event\""), "nothing changed", 1550),
                did("type (19 letters)", None, "error: no_echo", 3050),
            ],
            why: Some("no network".into()),
            took_ms: 12_400,
            ..order("Book the dentist", NOW - 60.0, End::Failed)
        }
    }

    #[test]
    fn a_line_says_what_they_asked_for_and_when_and_whether_it_did_not_work() {
        let line = |ended| line_of(&order("Open Notes\nand write", NOW, ended), "15:04".into(), None);
        for (ended, mark) in [
            (End::Done, None),
            (End::Asked, None),
            (End::WentOn, None),
            (End::Failed, Some(Mark::Failed)),
            (End::ByEsc, Some(Mark::Failed)),
            (End::Stopped, Some(Mark::Failed)),
        ] {
            let row = line(ended);
            assert_eq!(
                (&*row.words, &*row.note, row.mark),
                ("Open Notes and write", "15:04", mark),
                "{ended:?}"
            );
            assert!(!row.wraps, "it is one line");
        }
    }

    #[test]
    fn all_there_is_to_know_of_one() {
        let page = shown(&dentist());
        assert_eq!(
            read(&page),
            [
                "Book the dentist",
                "It did not work x",
                "No network",
                "Said Today 15:03, in Calendar",
                "Took 12 s",
                "",
                "Opened Calendar 0.9 s +",
                PICTURE,
                "Clicked \"Next week\" 0.3 s +",
                "Clicked \"New Event\" 0.3 s",
                "Typed 19 hidden letters 1.5 s x",
            ],
            "each thing that was done is one row"
        );
        let picture = page.0.iter().find(|row| row.picture.is_some()).unwrap();
        assert_eq!(picture.gap, Gap::None, "it belongs to what is over it");
    }

    #[test]
    fn keys_are_there_as_they_are_on_the_keyboard() {
        let order = Order {
            did: vec![
                did("press cmd+shift+t", None, "ok", 300),
                did("press return", Some("\"Message\""), "nothing changed", 500),
                did("hold shift", None, "ok", 600),
                did("release all", None, "ok", 700),
                did("press (1 letter)", None, "error: no_echo", 900),
            ],
            ..order("send it", NOW, End::Done)
        };
        let page = read(&shown(&order));
        assert_eq!(
            page[page.len() - 5..],
            [
                "Pressed [shift, command and T] 0.3 s +",
                "Pressed [return] in \"Message\" 0.2 s",
                "Held [shift] 0.1 s +",
                "Let go of everything 0.1 s +",
                "Pressed 1 hidden letter 0.2 s x",
            ]
        );
    }

    #[test]
    fn it_says_what_it_asked_them() {
        let asked = Order {
            why: Some("which Marta?".into()),
            ..order("text Marta", NOW, End::Asked)
        };
        let page = read(&shown(&asked));
        assert_eq!(page[1..3], ["It asked you something", "Which Marta?"]);
        assert!(text(&asked, &own().clock).contains("\nIt asked you something: which Marta?\n"));
    }

    #[test]
    fn what_was_only_answered_has_no_lines() {
        let answered = Order {
            by: By::Typed,
            ..order("What time is it?", NOW - 90_000.0, End::Done)
        };
        assert_eq!(
            read(&shown(&answered)),
            [
                "What time is it?",
                "It answered you +",
                "Typed Yesterday 14:04",
                "Took 2.4 s",
                "",
            ]
        );
    }

    #[test]
    fn it_says_how_it_began() {
        for (by, began) in [
            (By::Voice, "Said"),
            (By::Typed, "Typed"),
            // It had to wait for something else, and went on by itself.
            (By::Again, "Started again"),
        ] {
            let order = Order {
                by,
                ..order("check the box", NOW, End::Done)
            };
            assert!(read(&shown(&order)).contains(&format!("{began} Today 15:04")));
            assert!(text(&order, &own().clock).contains(&format!("\n{began} on Dec 22 at 15:04\n")));
        }
    }

    #[test]
    fn it_says_which_other_program_asked() {
        let order = asked_by("Claude Code", order("open the budget", NOW, End::Done));
        let page = read(&shown(&order));
        assert_eq!(
            (&*page[0], &*page[2]),
            ("Claude Code: open the budget", "Asked Today 15:04")
        );
        let row = line_of(&order, "15:04".into(), None);
        assert_eq!(row.words, "Claude Code: open the budget");
        assert!(text(&order, &own().clock).starts_with("Claude Code: open the budget\n"));
    }

    #[test]
    fn what_they_asked_for_is_there_to_be_read_whole() {
        let long = "Find a train to Valencia, ".repeat(20);
        let page = shown(&order(long.trim(), NOW, End::Done));
        assert!(page.0[0].wraps && page.0[0].words == long.trim());
    }

    #[test]
    fn it_can_be_copied_into_a_report() {
        let mut own = own();
        own.clock.language = Written::of("es");
        page_of(&dentist(), &own.clock).press("Copiar", &mut own);
        let [Todo::Copy(text)] = &own.todo[..] else {
            panic!("it is copied")
        };
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "Book the dentist",
                "It did not work: no network",
                "Said on Dec 22 at 15:03, in Calendar",
                "Took 12 s",
                "0.91 s  open \"Calendar\" (ok)",
                "1.20 s  click 80 40 for click @\"Month\" on \"Next week\" (ok)",
                "1.55 s  click 712 116 on \"New Event\" (nothing changed)",
                "3.05 s  type (19 letters) (error: no_echo): the terminal does not show the text",
            ]
        );
    }

    #[test]
    fn it_can_be_shown_again_when_its_words_are_there() {
        let mut own = own();
        let page = |said: &str| shown(&order(said, NOW, End::Done));
        assert!(!page("(22 letters)").has(AGAIN), "nobody knows what they said");
        let page = page("Send the invoice");
        page.press(AGAIN, &mut own);
        assert!(matches!(&own.wishes()[..], [Wish::Rehearse(said)] if said == "Send the invoice"));
    }
}
