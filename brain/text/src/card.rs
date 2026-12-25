//! The numbers of cards for paying in a text: nobody else has to read them.

use std::borrow::Cow;

use crate::text::digit_value;

/// The longest one, and the shortest.
const LONGEST: usize = 19;
const SHORTEST: usize = 13;

/// Digits side by side, and where they stand in the text.
struct Group {
    start: usize,
    end: usize,
    digits: Vec<u32>,
}

/// The text with `mark` in the place of every number that a card can have, in one piece or in groups. Of ten long
/// numbers of something else, one looks like that as well.
pub fn without_cards<'a>(text: &'a str, mark: &str) -> Cow<'a, str> {
    if text.chars().filter(|c| digit_value(*c).is_some()).count() < SHORTEST {
        return Cow::Borrowed(text);
    }
    let (groups, mut out, mut done) = (groups(text), String::new(), 0);
    let mut first = 0;
    while first < groups.len() {
        match card_from(text, &groups[first..]) {
            Some(count) => {
                out += &text[done..groups[first].start];
                out += mark;
                first += count;
                done = groups[first - 1].end;
            }
            None => first += 1,
        }
    }
    match done {
        0 => Cow::Borrowed(text),
        _ => Cow::Owned(out + &text[done..]),
    }
}

/// The text with `mark` in the place of every number with so many digits or more, in one piece or in groups: the code
/// of a card, or the month and the year until which it is good.
pub fn without_numbers<'a>(text: &'a str, least: usize, mark: &str) -> Cow<'a, str> {
    let (mut out, mut done) = (String::new(), 0);
    let mut groups = groups(text).into_iter().peekable();
    while let Some(first) = groups.next() {
        let (mut count, mut end) = (first.digits.len(), first.end);
        let is_next = |end: usize, group: &Group| {
            let between = &text[end..group.start];
            is_between_groups(between) || between.trim() == "/"
        };
        while let Some(group) = groups.next_if(|group| is_next(end, group)) {
            count += group.digits.len();
            end = group.end;
        }
        if count >= least {
            out += &text[done..first.start];
            out += mark;
            done = end;
        }
    }
    match done {
        0 => Cow::Borrowed(text),
        _ => Cow::Owned(out + &text[done..]),
    }
}

pub fn has_a_card(text: &str) -> bool {
    matches!(without_cards(text, ""), Cow::Owned(_))
}

fn groups(text: &str) -> Vec<Group> {
    let mut groups: Vec<Group> = vec![];
    for (at, c) in text.char_indices() {
        let Some(digit) = digit_value(c) else { continue };
        let end = at + c.len_utf8();
        match groups.last_mut().filter(|group| group.end == at) {
            Some(group) => {
                group.end = end;
                group.digits.push(digit);
            }
            None => groups.push(Group {
                start: at,
                end,
                digits: vec![digit],
            }),
        }
    }
    groups
}

/// How many of these, from the first one on, are the number of a card: as many as can be.
fn card_from(text: &str, groups: &[Group]) -> Option<usize> {
    let (mut digits, mut found) = (vec![], None);
    for (at, group) in groups.iter().enumerate() {
        let is_next = at == 0 || is_between_groups(&text[groups[at - 1].end..group.start]);
        if !is_next || digits.len() + group.digits.len() > LONGEST {
            break;
        }
        digits.extend_from_slice(&group.digits);
        if is_card(&digits) {
            found = Some(at + 1);
        }
    }
    found
}

fn is_between_groups(text: &str) -> bool {
    matches!(
        text,
        " " | "-" | "." | "\u{a0}" | "\u{202f}" | "\u{2009}" | "  " | " - "
    )
}

/// Its first digits say who gave it out and how long it is, and its last one is a check of the others.
fn is_card(digits: &[u32]) -> bool {
    if digits.len() < SHORTEST {
        return false;
    }
    let begins = digits[..4].iter().fold(0, |number, digit| 10 * number + digit);
    let is_as_long = match begins {
        4000..=4999 => matches!(digits.len(), 13 | 16 | 19),
        2221..=2720 | 5100..=5599 => digits.len() == 16,
        3400..=3499 | 3700..=3799 => digits.len() == 15,
        3000..=3059 | 3095 | 3600..=3699 | 3800..=3999 => digits.len() >= 14,
        3528..=3589 | 6011 | 6200..=6299 | 6440..=6599 => digits.len() >= 16,
        5000..=5099 | 5600..=6999 => true,
        _ => false,
    };
    is_as_long && is_checked(digits)
}

/// By the rule of Luhn.
fn is_checked(digits: &[u32]) -> bool {
    let worth = |(at, digit): (usize, &u32)| match (at % 2, 2 * digit) {
        (0, _) => *digit,
        (_, twice) if twice > 9 => twice - 9,
        (_, twice) => twice,
    };
    digits.iter().rev().enumerate().map(worth).sum::<u32>() % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those that everybody uses in tests. No bank gave them out.
    const CARDS: [&str; 7] = [
        "4242424242424242",
        "4111 1111 1111 1111",
        "5555-5555-5555-4444",
        "378282246310005",
        "3782 822463 10005",
        "6011.1111.1111.1117",
        "30569309025904",
    ];

    #[test]
    fn numbers_are_taken_out_with_all_their_groups() {
        for (text, least, clean) in [
            ("the code is 482 913, thanks", 3, "the code is …, thanks"),
            ("12/28 and 123", 2, "… and …"),
            ("12 / 28", 3, "…"),
            ("at 9 with 14 people", 3, "at 9 with 14 people"),
            ("el código es ٤٨٢٩١٣", 3, "el código es …"),
            ("1", 2, "1"),
            ("", 2, ""),
        ] {
            assert_eq!(without_numbers(text, least, "…"), clean, "{text}");
        }
    }

    #[test]
    fn the_number_of_a_card_is_taken_out_and_the_rest_stays() {
        for card in CARDS {
            assert_eq!(without_cards(card, "…"), "…", "{card}");
            let text = format!("pay with {card} 12/28 123, please");
            assert_eq!(without_cards(&text, "…"), "pay with … 12/28 123, please", "{card}");
            assert!(has_a_card(&text));
        }
        assert_eq!(without_cards("4242 4242 4242 4242 12 28 123", "…"), "… 12 28 123");
        assert_eq!(without_cards("4242424242424242 y 4111111111111111", "…"), "… y …");
        assert_eq!(without_cards("٤٢٤٢ ٤٢٤٢ ٤٢٤٢ ٤٢٤٢", "…"), "…");
    }

    #[test]
    fn other_numbers_stay() {
        for text in [
            "",
            "4242",
            "4242 4242 4242 4243",
            "+1 202 555 0143 and +1 202 555 0178",
            "ES91 2100 0418 4502 0005 1332",
            // Of a telephone, which has the same check.
            "356938035643809",
            "1234 5678 9012 3456",
            "Order 2026-12-25-000012345678",
            "424242424242424242424242424242424242",
            "4242 4242 or 4242 4242",
        ] {
            assert_eq!(without_cards(text, "…"), text);
        }
    }
}
