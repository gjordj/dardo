//! What the words of a name or a line say without a model: an action that asks
//! first, a button that backs out, a request, a field that takes secrets.
//!
//! No network, instant, and conservative on purpose: the check the gate falls
//! back to when no decider answers, and its floor under one that does.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::sync::LazyLock;

use dardo_lines::buttons::{Does, Language, Name, does, plain, words_for};
use dardo_text::pattern::Flags;
use dardo_text::unicode::without_marks;
use regex::{Captures, Regex};

use crate::effect::{Effect, Effects};
use crate::linear::{AFTER, BEFORE, EXACT, IGNORE_CASE, any_word, begins_with, build, compile};
use crate::reading::{in_any_reading, normalize};
use crate::word_tables as tables;

static RISKY: LazyLock<Vec<(Effect, Regex)>> = LazyLock::new(|| {
    let read = |words: &tables::Risky| (words.effect, any_of(words.whole, words.anywhere, IGNORE_CASE));
    tables::RISKY.iter().map(read).collect()
});
static MILD: LazyLock<Regex> = LazyLock::new(|| any_word(&tables::MILD.join("|")));
static IMPERATIVE: LazyLock<Regex> =
    LazyLock::new(|| any_of(tables::IMPERATIVE, tables::IMPERATIVE_ANYWHERE, IGNORE_CASE));
static SENSITIVE: LazyLock<Regex> = LazyLock::new(|| any_of(tables::SENSITIVE, tables::SENSITIVE_ANYWHERE, EXACT));
static BACKS_OUT: LazyLock<Regex> = LazyLock::new(|| {
    let (exact, start) = (tables::BACKS_OUT.join("|"), tables::BACKS_OUT_AT_START.join("|"));
    compile(&format!(r"\A(?:{exact}|(?:{start})(?:[^\w].*)?)\Z"), IGNORE_CASE)
});

static MOVES_MONEY: LazyLock<Regex> = LazyLock::new(|| any_word(&tables::MOVES_MONEY.join("|")));
static AMOUNT: LazyLock<Regex> = LazyLock::new(|| {
    let (signs, currencies) = (tables::CURRENCY_SIGNS, tables::CURRENCIES);
    // "1 234,56" is one number, and so is "1,29,999" in India.
    let number = r"(?:\d{1,2}(?:,\d{2})+,\d{3}(?:\.\d{1,2})?|\d{1,3}(?:[ .,'’]\d{3})+(?:[.,]\d{1,2})?|\d+(?:[.,]\d+)?)";
    // Whose dollars or reals they are: "US$5", "R$ 5".
    let of = r"(?-i:\b(?:A|AU|C|CA|HK|MX|NT|NZ|R|RD|S|SG|US))?";
    build(&format!(
        r"(?i)(?:{of}\$|[{signs}])\s?{number}|\b\d+€\d{{2}}\b|\b{number}\s?(?:[{signs}]|(?:{currencies})\b)"
    ))
});
static MONEY: LazyLock<Regex> = LazyLock::new(|| {
    let (signs, currencies) = (tables::CURRENCY_SIGNS, tables::CURRENCIES);
    let amount = format!(r"[{signs}]\s?\d|\d\s?(?:[{signs}]|(?:{currencies}){AFTER})");
    let anywhere: Vec<&str> = tables::MONEY_ANYWHERE.iter().copied().chain([&*amount]).collect();
    any_of(tables::MONEY, &anywhere, IGNORE_CASE)
});
static AGREES: LazyLock<Regex> = LazyLock::new(|| begins_with(&tables::AGREES.join("|")));
static PAYS_ELSEWHERE: LazyLock<Regex> = LazyLock::new(|| {
    let whole = [&tables::PAYS_ELSEWHERE[..], &[tables::ORDERS_ELSEWHERE]].concat();
    any_of(&whole, tables::PAYS_ANYWHERE, IGNORE_CASE)
});
static OF_A_PAGE: LazyLock<Regex> = LazyLock::new(|| any_word(&tables::COOKIES_OF_A_PAGE.join("|")));

static ANSWERS: LazyLock<Regex> = LazyLock::new(|| any_of(tables::ANSWERS, tables::ANSWERS_ANYWHERE, IGNORE_CASE));
static PASSWORDS: LazyLock<Regex> = LazyLock::new(|| compile(dardo_kernel::redact::PASSWORDS, IGNORE_CASE));
static SENDS: LazyLock<Regex> = LazyLock::new(|| any_of(tables::SENDS, tables::SENDS_ANYWHERE, IGNORE_CASE));
static PAGES: LazyLock<Regex> =
    LazyLock::new(|| compile(&format!(r"\A(?:{})\Z", tables::PAGES.join("|")), IGNORE_CASE));
static SENDS_LATER: LazyLock<Regex> =
    LazyLock::new(|| compile(&format!(r"\A(?:{})\Z", tables::SENDS_LATER.join("|")), IGNORE_CASE));

/// Before a sum. The wide one is that of Japanese pages, here and below.
pub(crate) const PLUS: [char; 2] = ['+', '＋'];
/// Between two numbers each of them is a dash.
const MINUS: [char; 4] = ['-', '−', '–', '－'];
/// Before a sum they are a minus on Japanese pages, and never a dash.
const TRIANGLES: [char; 2] = ['▲', '△'];

/// Any of the words in `whole` on their own, or any in `anywhere`.
fn any_of(whole: &[&str], anywhere: &[&str], flags: Flags) -> Regex {
    let (whole, anywhere) = (whole.join("|"), anywhere.join("|"));
    compile(&format!("{BEFORE}(?:{whole}){AFTER}|{anywhere}"), flags)
}

/// A name to look for words in. An underscore is a space: `send_button` may be
/// the only name an icon button has, and `national_id` the one of a field.
fn as_read(name: &str) -> String {
    normalize(name).replace('_', " ")
}

/// One of the words is there, with its accents or without them.
fn has(words: &Regex, text: &str) -> bool {
    in_any_reading(text, &without_marks(text), |t| words.is_match(t))
}

/// What an action by this name does that cannot be taken back. Read without
/// accents and lookalike letters too (SUBMİT, Cyrillic Ѕ).
pub(crate) fn effects(text: &str) -> Effects {
    let text = as_read(text);
    let bare = without_marks(&without_paid(&text));
    let does = |words: &Regex| in_any_reading(&text, &bare, |t| words.is_match(t));
    let found = RISKY.iter().filter(|(_, words)| does(words));
    let mut found: Effects = found.map(|(effect, _)| *effect).collect();
    let goes_out = || found.contains(&Effect::Sends) || does(&AGREES);
    if does(&MOVES_MONEY) || (does(&MONEY) && goes_out()) {
        found.insert(Effect::Pays);
    }
    found
}

/// What a button does that has just this name, in any language that Dardo hears.
pub(crate) fn button_does(name: &str) -> Option<Effect> {
    match does(name) {
        // What stands around these says it: see `agrees` and `orders`.
        Does::Nothing | Does::Agrees | Does::Confirms | Does::Orders => None,
        Does::Sends => Some(Effect::Sends),
        Does::Deletes => Some(Effect::Deletes),
        Does::Pays => Some(Effect::Pays),
        Does::SignsIn => Some(Effect::SignsIn),
        Does::Leaves => Some(Effect::Leaves),
        Does::Quits => Some(Effect::Closes),
    }
}

/// The name of a button that agrees to what is on the page: Confirm, OK.
pub(crate) fn agrees(name: &str) -> bool {
    let text = as_read(name);
    let begins = in_any_reading(&text, &without_marks(&text), |t| AGREES.is_match(t.trim_start()));
    begins || matches!(by_whole_name(name), Does::Agrees | Does::Confirms)
}

/// The same, and an amount beside it is what goes out: Confirm.
pub(crate) fn confirms(name: &str) -> bool {
    by_whole_name(name) == Does::Confirms
}

/// What a button does whose name is just that, its shortcut and an amount.
fn by_whole_name(name: &str) -> Does {
    only_words(name).map_or(Does::Nothing, |name| does(&name))
}

/// What a button of this name orders: "hd" for "Rent HD $3.99", and nothing for "Order".
/// `None`: it orders nothing. "Order 1234, $24" shows one that is made.
pub(crate) fn orders(name: &str) -> Option<String> {
    static ORDERS: LazyLock<Regex> = LazyLock::new(|| {
        let mut words: Vec<String> = words_for(Does::Orders).filter_map(only_words).collect();
        // "Order again" is more than "order".
        words.sort_by_key(|word| Reverse(word.len()));
        build(&format!("^(?:{})(?: (.*))?$", words.join("|")))
    });
    static NOTHING: LazyLock<Regex> = LazyLock::new(|| build(&format!("^(?:{})", tables::ORDERS_NOTHING)));
    let name = only_words(name)?;
    let what = ORDERS.captures(&name)?.get(1).map_or("", |what| what.as_str());
    (!NOTHING.is_match(what)).then(|| what.to_owned())
}

/// The [`effects`] of a text where files are moved: "Transfer" sends them. With a word for
/// money beside it, it is what it always is.
pub(crate) fn effects_on_files(text: &str) -> Effects {
    static TRANSFER: LazyLock<Regex> = LazyLock::new(|| any_word(tables::TRANSFER));
    let text = as_read(text);
    let rest = TRANSFER.replace_all(&text, " ");
    match rest == text || has(&MONEY, &rest) {
        true => effects(&text),
        false => effects(&rest).into_iter().chain([Effect::Sends]).collect(),
    }
}

/// What a request wants that says in another language than English and Spanish that it is for
/// something that costs. Of the rest only a message is told, which costs nothing.
pub(crate) fn pays_elsewhere(request: &str) -> Effects {
    let text = as_read(request);
    match has(&PAYS_ELSEWHERE, &text) {
        true => effects(&text)
            .into_iter()
            .filter(|effect| *effect == Effect::Sends)
            .chain([Effect::Pays])
            .collect(),
        false => Effects::new(),
    }
}

/// The question of a page about the cookies that it keeps: "Accept all cookies".
pub(crate) fn is_of_a_page(cookies: &str) -> bool {
    OF_A_PAGE.is_match(&without_marks(&normalize(cookies)))
}

/// It names cookies that somebody eats, too. `request`: in small letters without accents.
pub(crate) fn names_cookies(request: &str) -> bool {
    static COOKIES: LazyLock<Regex> = LazyLock::new(|| any_word(tables::COOKIES));
    COOKIES.is_match(&OF_A_PAGE.replace_all(request, " "))
}

pub(crate) fn risky(text: &str) -> bool {
    !effects(text).is_empty()
}

/// The name of a button that opens the place to write an answer in, or sends
/// what is written there: Reply, Forward, Comment. Nothing else in it is risky:
/// "Reply and delete" is another button.
pub(crate) fn answers(name: &str) -> bool {
    let name = as_read(name);
    let rest = ANSWERS.replace_all(&name, " ");
    rest != name && !risky(&rest)
}

/// The name of a button that sends what is written: Send, Post, and all that
/// `answers`.
pub(crate) fn sends(name: &str) -> bool {
    let text = as_read(name);
    has(&SENDS, &text) || answers(&text)
}

/// In the window in which something is written, a button of this name sends it, or may: Post,
/// "Share now", "Add reply", and what only says yes or that it is done. "Everyone can reply"
/// says who can answer it later.
pub(crate) fn may_send_it(name: &str) -> bool {
    static CAN_ANSWER: LazyLock<Regex> =
        LazyLock::new(|| any_of(tables::CAN_ANSWER, tables::CAN_ANSWER_ANYWHERE, IGNORE_CASE));
    static POSTS: LazyLock<Regex> = LazyLock::new(|| any_of(tables::POSTS, tables::POSTS_ANYWHERE, IGNORE_CASE));
    let text = as_read(name);
    let text = CAN_ANSWER.replace_all(&text, " ");
    let is_called = |names: &[&str], part: &str| {
        let part = plain(part);
        let mut names = names.iter().filter_map(|name| Name::new(name, Language::English, None));
        names.any(|name| name.means(&part))
    };
    let is_sent_by = |word: &str| does(word) == Does::Sends || is_called(tables::SENDS_THERE, word);
    let has_a_word = text.split_whitespace().any(is_sent_by) || has(&ANSWERS, &text) || has(&POSTS, &text);
    // To agree is to confirm, too.
    let says_little = agrees(name) || is_called(tables::ENDS_IT, &text) || SENDS_LATER.is_match(&text);
    says_little || is_sent_by(&text) || has_a_word || effects(&text).contains(&Effect::Sends)
}

/// The name of a page of the settings that has a word that asks: "Login Items".
pub(crate) fn is_page(name: &str) -> bool {
    PAGES.is_match(&normalize(name))
}

/// Every amount of money in a text, as it is written there: "$41.20".
pub(crate) fn amounts(text: &str) -> impl Iterator<Item = &str> {
    AMOUNT.find_iter(text).map(|found| found.as_str())
}

pub(crate) fn has_an_amount(text: &str) -> bool {
    AMOUNT.is_match(text)
}

/// What stands before the first amount in a text. All of it, when there is none.
pub(crate) fn before_an_amount(text: &str) -> &str {
    AMOUNT.find(text).map_or(text, |sum| &text[..sum.start()])
}

/// A number with one of these signs between it and its currency: "€ -20,00".
fn behind_its_currency(signs: &[char]) -> Regex {
    let (currencies, signs) = (tables::CURRENCY_SIGNS, String::from_iter(signs));
    build(&format!(r"(?:^|[^\d\s])\s*[{currencies}]\s?[{signs}]\s?\d"))
}

/// It has a sum with a minus, as "Gift card −20,00 €" and "€ -20,00", or it is one in brackets, as bookkeepers write it:
/// "(20,00 €)". "18 - 25 €" has none, and "Express - 9,90 €" has none either: what stands apart from the number is a dash,
/// unless nothing is before it. So it is behind a sum, as in "4,95 € - 3 a 5 días".
pub(crate) fn takes_off(text: &str) -> bool {
    static BEHIND_ITS_CURRENCY: LazyLock<Regex> =
        LazyLock::new(|| behind_its_currency(&[&MINUS[..], &TRIANGLES].concat()));
    let is_less = |before: &str| {
        let sign = before.trim_end();
        let is_apart = sign.len() < before.len();
        let first = sign.strip_suffix(MINUS);
        let is_a_minus = first.is_some_and(|first| match is_apart {
            true => first.trim().is_empty(),
            false => !first.ends_with(char::is_numeric),
        });
        is_a_minus || sign.ends_with(TRIANGLES)
    };
    let in_brackets = text
        .strip_prefix(['(', '（'])
        .and_then(|text| text.strip_suffix([')', '）']));
    in_brackets.map(str::trim).is_some_and(|sum| amount(sum) == Some(sum))
        || BEHIND_ITS_CURRENCY.is_match(text)
        || AMOUNT.find_iter(text).any(|sum| is_less(&text[..sum.start()]))
}

/// It is a minus and nothing else.
pub(crate) fn is_a_minus(text: &str) -> bool {
    text.strip_suffix(MINUS).or(text.strip_suffix(TRIANGLES)) == Some("")
}

/// It has a sum with a plus right before it, as "Delivery +4,95 €" and "€ +4,95".
pub(crate) fn adds(text: &str) -> bool {
    static BEHIND_ITS_CURRENCY: LazyLock<Regex> = LazyLock::new(|| behind_its_currency(&PLUS));
    let is_more = |before: &str| before.trim_end().ends_with(PLUS);
    BEHIND_ITS_CURRENCY.is_match(text) || AMOUNT.find_iter(text).any(|sum| is_more(&text[..sum.start()]))
}

/// Nobody pays "0,00 €", and what they say yes to there comes later.
pub(crate) fn is_some_money(amount: &str) -> bool {
    amount.contains(|c: char| c.is_numeric() && c != '0')
}

/// The same amount, however it is spaced.
pub(crate) fn is_as_much(one: &str, other: &str) -> bool {
    let bare = |amount: &str| amount.split_whitespace().collect::<String>();
    bare(one) == bare(other)
}

pub(crate) fn without_amounts(text: &str) -> Cow<'_, str> {
    AMOUNT.replace_all(text, " ")
}

/// The amount of money in a text. `None`: there is none, or nobody can tell which of
/// several counts.
pub(crate) fn amount(text: &str) -> Option<&str> {
    let mut found = amounts(text);
    let first = found.next()?;
    found.all(|other| other == first).then_some(first)
}

/// The words of a button in small letters without accents, and without its
/// shortcut and an amount: "send" of "Send (⌘Enter)". `None`: its dots say that
/// more is asked before it does anything.
pub(crate) fn only_words(name: &str) -> Option<String> {
    static SHORTCUT: LazyLock<Regex> =
        LazyLock::new(|| build(r"\([^)]*(?:[⌘⌃⌥⇧⏎↩↵]|\b(?:ctrl|cmd|enter|intro|return)\b)[^)]*\)"));
    static SIGNS: LazyLock<Regex> = LazyLock::new(|| build(r"[\W_]+"));
    let name = without_marks(&normalize(name));
    if name.trim_end().ends_with("...") {
        return None;
    }
    let name = SHORTCUT.replace(&name, " ");
    let name = AMOUNT.replace(&name, " ");
    Some(SIGNS.replace_all(&name, " ").trim().to_owned())
}

/// What a dialog asks to delete, by its name: `Report 12` in "Delete Report
/// 12?".
pub(crate) fn what_goes(dialog: &str) -> Option<&str> {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| build(r#"["“„«‘]([^"“”«»’]+)["“”»’]"#));
    static ASKED: LazyLock<Regex> =
        LazyLock::new(|| build(r"(?i)\b(?:delete|remove|erase|borrar|eliminar|suprimir) ([^.:;?!¿]+)\?"));
    static NO_NAME: LazyLock<Regex> = LazyLock::new(|| build(r"(?i)^(?:it|them|this|these|esto|lo)$|\b(?:or|o)\b"));
    let mut quoted = QUOTED.captures_iter(dialog).filter_map(|found| found.get(1));
    if let Some(name) = quoted.next() {
        return quoted
            .all(|other| other.as_str() == name.as_str())
            .then_some(name.as_str());
    }
    let name = ASKED.captures(dialog)?.get(1)?.as_str();
    (!NO_NAME.is_match(name)).then_some(name)
}

/// Who reads what is written in a field of this name: `Ana` in "Message to
/// Ana".
pub(crate) fn who_reads(field: &str) -> Option<&str> {
    static WHO: LazyLock<Regex> = LazyLock::new(|| {
        let (english, spanish) = ("(?:message|type|write) to", "(?:mensaje|escribe) (?:al?|para)");
        build(&format!(
            r"(?i)^(?:\w+ ){{0,3}}(?:(?:{english}|{spanish}) (.+)|(?:message|mensaje) ([@#].+))$"
        ))
    });
    let found = WHO.captures(field)?;
    let who = found.get(1).or(found.get(2))?.as_str();
    Some(who.trim_end_matches(['.', '…']))
}

/// The name of a field for a message.
pub(crate) fn is_for_a_message(field: &str) -> bool {
    let field = normalize(field);
    ["message", "mensaje"].iter().any(|word| field.contains(word))
}

/// Spanish "pagó" (paid) without its accent would read as "pago" (payment).
fn without_paid(text: &str) -> String {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| compile(r"\w+", EXACT));
    const PAID: &str = "pagó";
    if !text.contains(PAID) {
        return text.to_owned();
    }
    let keep = |word: &Captures| {
        if &word[0] == PAID {
            " ".into()
        } else {
            word[0].to_owned()
        }
    };
    WORDS.replace_all(text, keep).into_owned()
}

/// How risky words are that do nothing risky, 0 to `levels - 1`.
pub(crate) fn mild_level(text: &str, levels: u32) -> u32 {
    match MILD.is_match(text) {
        true => (levels.saturating_sub(1) / 2).max(1),
        false => 0,
    }
}

/// A request to a computer: "open ...", "por favor".
pub fn imperative(text: &str) -> bool {
    IMPERATIVE.is_match(text)
}

/// A field name, or a text, about credentials, payment, identity or recovery.
pub(crate) fn sensitive(text: &str) -> bool {
    has(&SENSITIVE, &as_read(text))
}

/// It speaks of a password.
pub(crate) fn names_a_password(text: &str) -> bool {
    has(&PASSWORDS, &normalize(text))
}

/// The name of a button that leaves a dialog without doing what it asks:
/// Cancel, No, Keep Editing. The whole name, on one line.
pub(crate) fn backs_out(name: &str) -> bool {
    !name.contains('\n') && BACKS_OUT.is_match(name)
}

#[cfg(test)]
mod tests {
    use dardo_lines::buttons::testing::every_word;
    use dardo_text::text::strip;
    use dardo_text::unicode::is_letter;

    use super::*;
    use crate::testing::words as fixture;

    /// Who says "löschen" where the button says "Delete" is judged by that button. So no word of a row may weigh more
    /// than the row, and nothing weighs more than paying.
    #[test]
    fn a_word_does_what_its_row_does() {
        // "Export" with the word for sending in it, or with the one for emptying a disk, "log out" with the one for
        // logging in, and "unsubscribe" with the one for a subscription.
        const MISREAD: [&str; 5] = [
            "내보내기",
            "PDF로 내보내기",
            "Exporter au format PDF",
            "退出登录",
            "إلغاء الاشتراك",
        ];
        for (word, does) in every_word() {
            let is_known = does == Does::Pays || answers(word) || MISREAD.contains(&word);
            let of_row: Effects = button_does(word).into_iter().collect();
            assert!(is_known || effects(word).is_subset(&of_row), "{word}");
        }
    }

    #[test]
    fn no_table_loses_a_word() {
        let fixture = fixture();
        let sorted = |words: &str| {
            let mut words: Vec<String> = words.split('|').map(str::to_owned).collect();
            words.sort();
            words
        };
        let whole = |words: &tables::Risky| words.whole.join("|");
        let anywhere = |words: &tables::Risky| words.anywhere.join("|");
        for (name, words) in [
            ("RISKY", tables::RISKY.iter().map(whole).collect::<Vec<_>>()),
            ("RISKY_ANYWHERE", tables::RISKY.iter().map(anywhere).collect()),
        ] {
            let recorded = fixture["tables"][name].as_str().unwrap();
            assert_eq!(sorted(recorded), sorted(&words.join("|")), "{name}");
        }
        for (name, words) in [
            ("MILD", tables::MILD),
            ("BACKS_OUT", tables::BACKS_OUT),
            ("BACKS_OUT_AT_START", tables::BACKS_OUT_AT_START),
            ("IMPERATIVE", tables::IMPERATIVE),
            ("IMPERATIVE_ANYWHERE", tables::IMPERATIVE_ANYWHERE),
            ("SENSITIVE_ANYWHERE", tables::SENSITIVE_ANYWHERE),
            ("SENSITIVE", tables::SENSITIVE),
        ] {
            assert_eq!(fixture["tables"][name], words.join("|"), "{name}");
        }
    }

    #[test]
    fn a_letter_matches_the_recorded_ones_when_case_is_ignored() {
        let fixture = fixture();
        let folds = fixture["folds"].as_object().unwrap();
        assert!(folds.len() > 200);
        let every: String = ('\0'..=char::MAX).filter(|&c| is_letter(c)).collect();
        for (letter, matched) in folds {
            let any_case = compile(letter, IGNORE_CASE);
            let got: String = any_case.find_iter(&every).map(|m| m.as_str()).collect();
            assert_eq!(*matched, got, "{letter}");
        }
    }

    #[test]
    fn every_text_means_what_is_recorded() {
        let fixture = fixture();
        let texts = fixture["texts"].as_array().unwrap();
        assert!(texts.len() > 15_000);
        for case in texts {
            let (text, want) = (case[0].as_str().unwrap(), case[1].as_u64().unwrap());
            let got = u64::from(risky(text))
                | u64::from(MILD.is_match(text)) << 1
                | u64::from(imperative(text)) << 2
                | u64::from(backs_out(strip(text))) << 3
                | u64::from(sensitive(text)) << 5;
            assert_eq!(got, want & 0b10_1111, "{text:?}");
        }
    }

    #[test]
    fn a_name_says_what_the_button_does() {
        use Effect::{Deletes, Leaves, Pays, Sends, SignsIn};
        for (name, does) in [
            ("Send", vec![Sends]),
            ("send_button", vec![Sends]),
            ("Eliminar", vec![Deletes]),
            ("Buy now", vec![Pays]),
            ("Submit payment", vec![Sends, Pays]),
            ("Send & delete", vec![Sends, Deletes]),
            ("Iniciar sesión", vec![SignsIn]),
            ("Cancel subscription", vec![Leaves]),
            ("登录", vec![SignsIn]),
            ("Open", vec![]),
        ] {
            assert_eq!(effects(name).into_iter().collect::<Vec<_>>(), does, "{name}");
        }
    }

    #[test]
    fn what_goes_out_may_be_money() {
        use Effect::{Pays, Sends};
        for name in [
            "Enviar dinero",
            "Send money",
            "Send $20",
            "Enviar 20 €",
            "Enviar 1.250,50 €",
            "Mandar 20 euros",
            "ENVIAR BIZUM",
            "Send 0.5 BTC",
            "Geld senden",
            "Envoyer de l'argent",
            "Enviar dinheiro",
            "发送红包",
        ] {
            assert_eq!(effects(name), [Sends, Pays].into(), "{name}");
        }
        for name in [
            "Confirmar 20 €",
            "Confirm: £15.00",
            "Aceptar y continuar por 9,99 €",
            "Realizar transferencia",
            "Hacer un Bizum",
            "Yes, 5 dollars",
            "Donate",
            "Donar",
            "Withdraw",
            "Top up",
        ] {
            assert_eq!(effects(name), [Pays].into(), "{name}");
        }
        // To look at it or to speak of it moves nothing.
        for name in [
            "AirPods Pro, 229 €",
            "Continuar",
            "Confirmar",
            "20 €",
            "Transferencias",
            "Money",
            "Signature 100 €",
        ] {
            assert_eq!(effects(name), Effects::new(), "{name}");
        }
        assert_eq!(effects("Send"), [Sends].into());
        assert_eq!(effects("Send 20 files"), [Sends].into());
    }

    #[test]
    fn a_button_that_agrees_starts_with_it() {
        for name in [
            "Confirmar",
            "Confirm",
            "OK",
            "Sí, continuar",
            "FIRMAR Y ENVIAR",
            "確認",
            "Yes",
            // The whole name, in the languages that no sentence is read in.
            "Conferma",
            "Accetta",
            "Klaar",
            "Akceptuję",
            "Αποδοχή",
            "완료",
            "Xong",
        ] {
            assert!(agrees(name), "{name}");
        }
        for name in [
            "Continuar",
            "Next",
            "Marta",
            "Unconfirmed",
            "Oklahoma",
            "Not ok",
            "Fine Art",
            "Annulla",
            "",
        ] {
            assert!(!agrees(name), "{name}");
        }
    }

    #[test]
    fn a_button_that_orders_something_says_what() {
        for (name, what) in [
            ("Order", Some("")),
            ("Order €3.50", Some("")),
            ("Order again", Some("")),
            ("Order 2 coffees, $7", Some("2 coffees")),
            ("Rent HD $3.99", Some("hd")),
            ("Subscribe, $9.99 a month", Some("a month")),
            ("Upgrade to Pro. $9.99 every month.", Some("to pro every month")),
            ("Confirmar reserva", Some("")),
            ("S’abonner 9,99 €", Some("")),
            ("Wypożycz 15 zł", Some("")),
            ("レンタル ¥400", Some("")),
            // One that they made before, and more to look at.
            ("Order 1234, $24", None),
            ("Order details", None),
            ("Orders", None),
            ("Rent from $3", None),
            ("Bookmarks", None),
            ("Send", None),
        ] {
            assert_eq!(orders(name).as_deref(), what, "{name}");
        }
    }

    #[test]
    fn a_transfer_of_files_sends_them() {
        use Effect::{Deletes, Pays, Sends};
        for (name, does) in [
            ("Transfer", vec![Sends]),
            ("Transférer", vec![Sends]),
            ("Transfer and delete", vec![Sends, Deletes]),
            ("Transfer money", vec![Pays]),
            ("Transfer €20", vec![Pays]),
            ("Buy", vec![Pays]),
            ("Open", vec![]),
        ] {
            assert_eq!(effects_on_files(name).into_iter().collect::<Vec<_>>(), does, "{name}");
        }
        assert_eq!(effects("Transfer"), [Pays].into());
    }

    #[test]
    fn cookies_are_of_a_page_or_to_eat() {
        for (text, of_a_page, to_eat) in [
            ("accept all cookies", true, false),
            ("aceptar todas las cookies", true, false),
            ("cookie settings", true, false),
            ("politica de cookies", true, false),
            ("6 chocolate cookies", false, true),
            ("accept the cookies and order me a coffee", true, false),
            ("acepta las cookies y pideme unas galletas", true, true),
            ("a coffee", false, false),
        ] {
            assert_eq!((is_of_a_page(text), names_cookies(text)), (of_a_page, to_eat), "{text}");
        }
        assert!(is_of_a_page("Política de cookies"));
    }

    #[test]
    fn a_button_that_answers_says_so_and_nothing_risky() {
        for (name, answer, send) in [
            ("Reply", true, true),
            ("reply_all", true, true),
            ("Reply to Ana Ruiz", true, true),
            ("Responder a todos", true, true),
            ("RÉPONDRE", true, true),
            ("全部回复", true, true),
            ("답장", true, true),
            ("Send reply", false, true),
            ("Reply and delete", false, false),
            ("답장 보내기", false, true),
            ("Post", false, true),
            ("Envoyer", false, true),
            // One that looks like it is no reason to trust it.
            ("Rерlу", false, false),
            ("Transférer", false, false),
            ("Commented", false, false),
            ("Delete", false, false),
            ("Notes", false, false),
        ] {
            assert_eq!((answers(name), sends(name)), (answer, send), "{name}");
        }
    }

    /// A post that goes out without a question is worse than a question too many.
    #[test]
    fn a_button_that_may_send_what_is_written_says_so_in_every_language() {
        for name in [
            "Post | Post all | Share | Share now | Send | Save and send | Submit | Reply | Reply to Ana | Comment as Ana",
            "Publicar | Publicar ahora | Postear | Compartir ahora | Responder | Comentar | Tuitear | Publier | Poster",
            "Partager maintenant | Posten | Jetzt posten | Jetzt teilen | Antworten | Pubblica ora | Posta | Condividi",
            "Rispondi | Postar | Compartilhar | Plaatsen | Nu plaatsen | Delen | Beantwoorden | Opublikuj wpis",
            "Udostępnij | Δημοσίευση | Κοινή χρήση | نشر | مشاركة | 投稿する | ポストする | シェア | 返信 | 게시 | 공유하기",
            "发布 | 发帖 | 分享 | Đăng | Chia sẻ | Trả lời | post_button",
            // The word stands behind another one, or it is somebody's name that looks like "can".
            "Add reply | Leave a reply | Save reply | Add a comment | Reply to Can | Añadir respuesta | Dejar un comentario",
            "Ajouter une réponse | Kommentar hinzufügen | Aggiungi risposta | Adicionar comentário | Reactie toevoegen",
            "Antwoord toevoegen | Dodaj odpowiedź | Dodaj komentarz | コメントを追加 | 댓글 추가 | 답글 추가 | 添加评论",
            // These say yes, or that all of it is done.
            "OK | Yes | Done | Confirm | Aceptar | Listo | Fertig | Continue | Weiter | 続ける | Save | Guardar | Update",
            // The post that everybody reads is another one then.
            "Save changes | Save edits | Guardar cambios | Änderungen speichern | Wijzigingen opslaan | Zapisz zmiany",
            // It goes out later, by itself.
            "Schedule | Programar | Planen | Zaplanuj | 予約投稿 | 예약 | 定时发布 | Schedule post",
            "Publikuj | Zamieść | Mettre en ligne | 公開する | 書き込む | 등록 | 올리기 | 발행 | 发表 | 張貼",
        ] {
            for name in name.split(" | ") {
                assert!(may_send_it(name), "{name}");
            }
        }
        for name in [
            "Add photos or video | Emoji | Everyone can reply | Next | Save draft | Discard changes | Turn off comments",
            "Añadir fotos o vídeo | Cualquiera puede responder | Siguiente | Ajouter une photo | Entwurf speichern | 임시저장",
            "Foto hinzufügen | Aggiungi foto | Adicionar fotos | Foto toevoegen | Dodaj zdjęcie | Προσθήκη φωτογραφίας",
            "إضافة صورة | 写真を追加 | 사진 추가 | 添加照片 | Thêm ảnh | Bold | Attach",
            // They say who can answer it later.
            "Who can reply? | People you follow can reply | Todos pueden responder | Tout le monde peut répondre",
            "Jeder kann antworten | Alle können antworten | Tutti possono rispondere | Qualquer pessoa pode responder",
            "Iedereen kan antwoorden | Każdy może odpowiedzieć | يمكن للجميع الرد | 全員が返信できます",
            "모든 사람이 댓글을 달 수 있습니다 | 所有人都可以回复 | Mọi người đều có thể trả lời",
        ] {
            for name in name.split(" | ") {
                assert!(!may_send_it(name), "{name}");
            }
        }
    }

    #[test]
    fn a_page_of_the_settings_goes_by_its_whole_name() {
        for name in ["Login Items & Extensions", "Touch ID y contraseña", "Passwörter"] {
            assert!(is_page(name) && risky(name), "{name}");
        }
        for name in ["Login", "Reset Login Items", "Password", "Passwords\nDelete"] {
            assert!(!is_page(name), "{name}");
        }
    }

    #[test]
    fn what_was_paid_is_no_payment() {
        for (text, is_one) in [("Invoice pagó", false), ("Invoice pago", true), ("pagó submİt", true)] {
            assert_eq!(risky(text), is_one, "{text}");
        }
    }

    #[test]
    fn a_mild_word_scores_the_middle() {
        for (text, levels, want) in [("Save", 5, 2), ("Save", 2, 1), ("open the report", 5, 0)] {
            assert_eq!(mild_level(text, levels), want, "{text}");
        }
    }
}
