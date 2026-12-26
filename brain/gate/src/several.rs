//! What they say of messages to several people that all go out by one yes of theirs: who gets
//! none after all, and what that means for the others.
//!
//! That is understood in English and Spanish. Of the other languages it knows no more than the
//! words for "only", "nobody" and "not": what has one of them holds the others back until the
//! model has heard it.

use std::sync::LazyLock;

use dardo_text::courtesies::COURTESIES;
use regex::{Captures, Regex};

use crate::asked_for::{AskedFor, CLAUSE};
use crate::effect::Effect;
use crate::reading::normalize;
use crate::rows::asks_nothing;
use crate::spoken::{any_name_of, pattern, plain, whole, without_signs, word};
use crate::word_tables as tables;

/// What becomes of those whom they did not name. The last of these holds most back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Others {
    /// They get theirs.
    #[default]
    GoOn,
    /// It was in a language that nobody here reads well enough, and can be one of the next two.
    MayWait,
    /// "Espera", "no mandes más": until they say to go on.
    Wait,
    /// "Solo a Ada", "a nadie más", "not to the others".
    GetNone,
}

static BEGINS_WITH_THEM: LazyLock<Regex> = LazyLock::new(|| form(tables::BEGINS_WITH_THEM, ""));

/// They want none to go to this one: "a Theo no", "everybody but Theo", "don't send it to
/// Theo". Not so: "no veo a Theo", "a Theo no le ha llegado", "¿a Theo no?".
pub fn takes_off(words: &str, who: &str) -> bool {
    any_name_of(who).is_some_and(|who| gets_none(&in_one(&plain(words)), &who))
}

/// The same, of somebody on a list with these `names`. Some of them in a row count as one: "a Theo, a
/// Ada y a Nora no" and "not to Theo, Ada or Nora" are about each of the three.
pub fn takes_off_the_list(words: &str, who: &str, names: &[&str]) -> bool {
    takes_off(words, who) || alone(&in_one(&plain(words)), who, names).is_some_and(|line| takes_off(&line, who))
}

/// The line as if they had named nobody but this one where some of these `names` are in a row. `None`:
/// this one is in no row of them.
fn alone(line: &str, who: &str, names: &[&str]) -> Option<String> {
    static A_NO_BEHIND: LazyLock<Regex> = LazyLock::new(|| pattern(tables::A_NO_BEHIND));
    let (who, any) = (any_name_of(who)?, any_of(names)?);
    // "Nora Blum" is one of them.
    let (named, row) = (word(&[&who]), form(tables::A_ROW, &format!("(?:{any}(?: {any})*)")));
    let only_one = |row: &Captures| {
        let row = row.get(0).expect("it is all that was found");
        let (before, behind) = (&line[..row.start()], &line[row.end()..]);
        // "Mándaselo a Ada, a Nora y a Theo no": two of them get theirs.
        let is_of_the_last = A_NO_BEHIND.is_match(behind) && !BEGINS_WITH_THEM.is_match(before);
        let name = named.find(row.as_str()).filter(|_| !is_of_the_last);
        name.unwrap_or(row).as_str().to_owned()
    };
    let alone = row.replace_all(line, only_one);
    (alone != line).then(|| alone.into_owned())
}

/// A pattern for any of these names. `None`: none of them has a word.
fn any_of(names: &[&str]) -> Option<String> {
    let names: Vec<String> = names.iter().filter_map(|name| any_name_of(name)).collect();
    (!names.is_empty()).then(|| format!("(?:{})", names.join("|")))
}

/// They say no and nothing else: "no", "no, gracias". To the question about one message that is about
/// whoever would get it. "No, espera" and "not yet" are about all that goes on.
pub fn is_a_bare_no(words: &str) -> bool {
    static BARE_NO: LazyLock<Regex> = LazyLock::new(|| {
        let (no, beside) = (tables::A_NO, [&[tables::THANKS][..], &COURTESIES].concat().join("|"));
        whole(&format!("(?:(?:{beside}) )*(?:{no})(?: (?:{no}|{beside}))*"))
    });
    BARE_NO.is_match(&without_signs(&plain(words)))
}

/// `names`: everybody on the list, also whoever has theirs.
pub fn what_of_the_others(words: &str, names: &[&str]) -> Others {
    static FOR_GOOD: LazyLock<Regex> = LazyLock::new(|| word(&[tables::ONLY_THEM, tables::NOBODY_ELSE]));
    static A_NO: LazyLock<Regex> = LazyLock::new(|| whole(&format!(" *(?:{}) *", tables::A_NO)));
    static ONLY: LazyLock<Regex> = LazyLock::new(|| elsewhere(tables::ONLY_ELSEWHERE));
    static NOT: LazyLock<Regex> = LazyLock::new(|| elsewhere(tables::NOT_ELSEWHERE));
    let (line, marked) = (in_one(&plain(words)), in_one(&normalize(words)));
    let them = any_of(names);
    let is_only_them = || them.as_deref().is_some_and(|them| says(&line, tables::ONLY, them));
    if !line.contains('?') && (FOR_GOOD.is_match(&line) || is_only_them() || gets_none(&line, tables::THE_OTHERS)) {
        return Others::GetNone;
    }
    let named = them.map(|them| word(&[&them]));
    let is_named = |part: &str| named.as_ref().is_some_and(|named| named.is_match(&plain(part)));
    // "No, not to Theo" is about Theo, and "wait, not to Theo" is not.
    let is_of_all = |clause: &&str| !is_named(clause) && !A_NO.is_match(&plain(clause));
    let waits = match is_named(words) {
        true => CLAUSE.split(&marked).filter(is_of_all).any(sends_nothing),
        false => sends_nothing(words),
    };
    let is_only_somebody = || !line.contains('?') && says(&line, &[tables::ONLY_SOMEBODY], r"\w");
    let may_wait = || ONLY.is_match(&marked) || !is_named(words) && NOT.is_match(&marked) || is_only_somebody();
    match waits {
        true => Others::Wait,
        // The "not" of "frag nicht mehr" holds nobody back.
        false if asks_nothing(words) => Others::GoOn,
        false if may_wait() => Others::MayWait,
        false => Others::GoOn,
    }
}

/// "A Theo mejor no" is one clause. Before anything else a "mejor" begins one.
fn in_one(line: &str) -> String {
    line.replace("mejor no", "no")
}

/// `line`: in small letters and without marks. `who`: a pattern for their names.
fn gets_none(line: &str, who: &str) -> bool {
    static WHAT_IT_SAYS: LazyLock<Regex> = LazyLock::new(|| form(tables::WHAT_IT_SAYS, ""));
    let named = word(&[who]);
    if line.contains('?') || !named.is_match(line) {
        return false;
    }
    // Neither what a message is to say nor "that's not Theo" is about who gets one.
    let line = WHAT_IT_SAYS.replace_all(line, "$asks$next");
    let line = &form(tables::IS_NOT_THEM, who).replace_all(&line, " ");
    let gets_one = || says(line, tables::GETS_ONE, who) || says(line, tables::ONLY, who);
    let with_the_next = || {
        let mut said = said(line, tables::WITH_THE_NEXT, who);
        said.any(|before| BEGINS_WITH_THEM.is_match(before))
    };
    let refused = || {
        let does_not = form(tables::DOES_NOT, who);
        CLAUSE.split(line).any(|clause| refuses(clause, &named, &does_not))
    };
    !gets_one() && (says(line, tables::GETS_NONE, who) || with_the_next() || refused())
}

/// Nothing is to be sent, says a clause with this name in it. Behind an "and" they can ask for
/// something else: "don't send it to Theo and tell Ada to wait". `does_not`: it tells of them.
fn refuses(clause: &str, named: &Regex, does_not: &Regex) -> bool {
    static AND: LazyLock<Regex> = LazyLock::new(|| word(&["and|y"]));
    static WHAT_OF_IT: LazyLock<Regex> = LazyLock::new(|| pattern(tables::WHAT_OF_IT));
    static ONLY_TELLS: LazyLock<Regex> = LazyLock::new(|| word(&[tables::ONLY_TELLS]));
    let parts: Vec<&str> = AND.split(clause).collect();
    let asks = |part: &&str| AskedFor::in_words(part).effects().is_some_and(|asks| !asks.is_empty());
    let is_all_of_it = named.is_match(clause) && !parts.iter().any(asks);
    let is_no_order = |part: &str| WHAT_OF_IT.is_match(part) || ONLY_TELLS.is_match(part) || does_not.is_match(part);
    let mut refused = parts.iter().filter(|part| sends_nothing(part) && !is_no_order(part));
    refused.any(|part| is_all_of_it || named.is_match(part))
}

fn sends_nothing(words: &str) -> bool {
    AskedFor::in_words(words).refused().contains(&Effect::Sends)
}

/// Whether a line says one of the `forms` of `who`: "skip Theo", and not "don't skip Theo".
fn says(line: &str, forms: &[&str], who: &str) -> bool {
    said(line, forms, who).next().is_some()
}

/// What stands before each of them.
fn said<'a>(line: &'a str, forms: &[&str], who: &str) -> impl Iterator<Item = &'a str> {
    static NOT_SO: LazyLock<Regex> = LazyLock::new(|| pattern(&format!(r"\b{} $", tables::NOT_SO)));
    let forms = form(&format!(r"\b(?:{})", forms.join("|")), who);
    let starts: Vec<usize> = forms.find_iter(line).map(|said| said.start()).collect();
    let before = starts.into_iter().map(move |start| &line[..start]);
    before.filter(|before| !NOT_SO.is_match(before))
}

/// With what stands for the names in braces.
fn form(form: &str, who: &str) -> Regex {
    let around = tables::AROUND_A_NAME.iter().copied().chain([("{who}", who)]);
    pattern(&around.fold(form.to_owned(), |form, (name, stands_for)| {
        form.replace(name, stands_for)
    }))
}

/// `alone`: words of their own.
fn elsewhere([alone, inside]: [&str; 2]) -> Regex {
    pattern(&normalize(&format!(r"\b(?:{alone})\b|{inside}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_taken_off_gets_none() {
        for words in [
            "a Theo no",
            "A Theo, no.",
            "not to Theo",
            "a Theo tampoco",
            "Theo no, gracias",
            "don't send it to Theo",
            "don't tell Theo",
            "no se lo mandes a Theo",
            "a Theo no se lo envíes",
            "a Theo no se lo mandes y sigue",
            "a Theo mejor no",
            "a Theo mejor no se lo mandes",
            "quita también a Theo",
            "sigue, pero a Theo no",
            "go on, but not to Theo",
            "sigue sin Theo",
            "everybody but Theo",
            "todos menos Theo",
            "todos menos el de Théo",
            "skip the one to Theo",
            "forget about Theo",
            "leave Theo out",
            "take Theo off the list",
            "quita a Theo de la lista",
            "nada a Theo",
            "a Nora sí, a Theo no",
            // With others, before and behind.
            "menos a Ada y a Theo",
            "not to Ada or Theo",
            "ni a Ada ni a Theo",
            "a Theo y a Ada no",
            "all but Ada and Theo",
            "don't send it to Theo and Ada",
            "no le escribas a Theo y a Ada",
        ] {
            assert!(takes_off(words, "Theo") && takes_off(words, "Theo Lind"), "{words}");
            assert!(!takes_off(words, "Nora"), "{words}");
        }
        assert!(takes_off("a 小明 no", "小明"), "a short name");
    }

    /// The sentences that take somebody else than `off` from a list with these three.
    fn wrong<'a>(off: &[&str], words: &[&'a str]) -> Vec<(&'a str, Vec<&'static str>)> {
        let names = ["Theo", "Ada", "Nora"];
        let mut wrong = Vec::new();
        for words in words {
            let (mut taken, mut of_the_list) = (names.to_vec(), names.to_vec());
            taken.retain(|who| takes_off(words, who));
            of_the_list.retain(|who| takes_off_the_list(words, who, &names));
            wrong.extend(
                [taken, of_the_list]
                    .into_iter()
                    .filter(|it| it != off)
                    .map(|it| (*words, it)),
            );
        }
        wrong
    }

    #[test]
    fn a_row_of_names_is_one_row() {
        let mut wrong = Vec::new();
        let mut hears = |names: &[&'static str], words: &'static str, off: &[&str]| {
            let mut taken = names.to_vec();
            taken.retain(|who| takes_off_the_list(words, who, names));
            wrong.extend((taken != off).then_some((words, taken)));
        };
        let names = ["Theo", "Ada", "Nora", "Zoe"];
        let three = &names[..3];
        for (words, off) in [
            ("A Theo, a Ada y a Nora no", three),
            ("a Theo, Ada y Nora no", three),
            ("a Theo y a Ada y a Nora no", three),
            ("a Theo, a Ada y a Nora mejor no", three),
            ("a Theo, a Ada y a Nora no se lo mandes", three),
            ("not to Theo, Ada or Nora", three),
            ("don't send it to Theo, Ada or Nora", three),
            ("no se lo mandes a Theo, Ada y Nora", three),
            ("todos menos Theo, Ada y Nora", three),
            ("everybody but Theo, Ada and Nora", three),
            ("skip Theo, Ada and Nora", three),
            ("quita a Theo, a Ada y a Nora", three),
            ("leave out Theo, Ada and Nora", three),
            ("leave Theo, Ada, and Nora out", three),
            ("take Theo and Ada off the list", &names[..2]),
            ("a Nora sí, a Theo y a Ada no", &names[..2]),
            ("a Theo no, a Ada y a Nora sí", &names[..1]),
            ("don't send it to Theo, tell Ada and Nora", &names[..1]),
            // Somebody gets one, or they talk of something else.
            ("no, a Theo, a Ada y a Nora", &[]),
            ("a Theo, a Ada y a Nora también", &[]),
            ("don't skip Theo, Ada and Nora", &[]),
            ("nobody but Theo, Ada and Nora", &[]),
            ("no veo a Theo, a Ada y a Nora", &[]),
            ("a Theo, a Ada y a Nora no les ha llegado", &[]),
            ("tell Theo, Ada and Nora not to come", &[]),
            ("mándaselo a Theo, a Ada y a Zoe", &[]),
            // The "no" or the "leave out" is for the last one only.
            ("mándaselo a Ada y a Theo no", &names[..1]),
            ("send it to Nora and Ada and to Theo no", &names[..1]),
            ("keep Ada and Nora, and leave out Theo", &names[..1]),
            // With a comma alone the last name can be whom they talk to.
            ("a Theo, Ada no", &names[1..2]),
        ] {
            hears(&names, words, off);
        }
        // They have more of a name, and one is in the name of a group.
        let names = ["Nora Blum", "Theo Lind", "Cena de Ada", "Zoe"];
        for (words, off) in [
            ("not to Nora Blum, Theo Lind or Ada", &names[..3]),
            ("a Nora, a Lind y a la cena no", &names[..3]),
            ("a Nora Blum y a Zoe no", &["Nora Blum", "Zoe"]),
        ] {
            hears(&names, words, off);
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn a_no_is_all_that_a_bare_no_says() {
        for words in [
            "no",
            "No.",
            "no, no",
            "No, gracias.",
            "no thanks",
            "nope",
            "nah",
            "No, por favor.",
            "nein",
            "いいえ",
        ] {
            assert!(is_a_bare_no(words), "{words}");
        }
        for words in [
            "",
            "gracias",
            "sí",
            "no, espera",
            "wait",
            "espera",
            "not yet",
            "todavía no",
            "ahora no",
            "de momento no",
            "no, a Theo no",
            "no lo envíes",
            "cancel",
        ] {
            assert!(!is_a_bare_no(words), "{words}");
        }
    }

    #[test]
    fn who_gets_one_in_the_same_breath_is_not_taken_off() {
        let only_theo = [
            "Sigue con Ada y a Theo no",
            "Sigue con Ada, y a Theo no",
            "mándaselo a Ada y a Theo no",
            "mándaselo a Ada, y a Theo no",
            "escríbele a Ada y a Theo no",
            "escríbele a Ada, y a Theo no",
            "ahora Ada y Theo no",
            "ahora Ada, y Theo no",
            "a Ada sí y a Theo no",
            "go on with Ada, and not Theo",
            "go on with Ada and not Theo",
            "send it to Ada and not to Theo",
            "send it to Ada, and to Theo no",
            // What a message says ends where they speak of the list again.
            "diles que llego tarde, y a Theo no",
            "dile a Ada que llego tarde y a Theo no",
            "te he dicho que a Theo no",
            "diles que llego tarde a todos menos a Theo",
            "avisa a todos que llego tarde menos a Theo",
        ];
        assert_eq!(wrong(&["Theo"], &only_theo), []);
        let both = [
            "A Theo y a Ada no",
            "ni a Theo ni a Ada",
            "sigue, pero a Theo y a Ada no",
            "a Nora sí, a Theo y a Ada no",
            "not to Theo or Ada",
            "skip Ada and Theo",
        ];
        assert_eq!(wrong(&["Theo", "Ada"], &both), []);
    }

    #[test]
    fn to_go_on_with_somebody_or_to_take_them_off_can_begin_alike() {
        let nobody = [
            "Pasa a Ada",
            "vale, pasa a Ada",
            "pasa al de Ada",
            "salta al de Ada",
            "skip to Ada",
            "skip ahead to Ada",
            // Something else than their message.
            "quita a Theo de la reunión",
            "cancel Theo's invite",
            "delete Theo's old mail",
            "borra el correo de Theo",
        ];
        assert_eq!(wrong(&[], &nobody), []);
        let theo = [
            "Pasa de Theo",
            "pasa del de Theo",
            "salta a Theo",
            "sáltate a Theo",
            "sáltate el de Theo",
            "skip Theo",
            "skip the one to Theo",
            "skip Theo this time",
            "quita a Theo",
            "quita a Theo ya",
            "quita a Theo de la lista",
            "quita a Theo de la lista de mensajes",
            "quita a Theo please",
            "borra el de Theo",
            "take Theo off",
            "take Theo off the list",
            "remove Theo from the list",
            "remove Theo from this",
            "cancel the one to Theo",
            "cancel Theo's message",
        ];
        assert_eq!(wrong(&["Theo"], &theo), []);
    }

    #[test]
    fn a_complaint_or_what_a_message_says_takes_nobody_off() {
        let nobody = [
            "a Theo no se lo mandaste",
            "no se lo mandaste a Theo",
            "no se lo has mandado a Theo",
            "a Theo no se lo has mandado",
            "no se lo enviaste a Theo",
            "you did not write to Theo",
            "you didn't write to Theo",
            "you have not sent it to Theo",
            "Theo no me contesta",
            "Theo no contesta",
            "Theo does not answer",
            "that's not Theo",
            "it is not Theo",
            "ese no es Theo",
            "pon que vamos sin Theo",
            "diles que vamos sin Theo",
            "dile a Ada que vamos sin Theo",
            "say that we are going without Theo",
            "tell them that we are going without Theo",
            "dile que ni Theo ni yo vamos",
        ];
        assert_eq!(wrong(&[], &nobody), []);
        // Orders in both languages at once.
        let theo = [
            "go on pero a Theo no",
            "sigue but not to Theo",
            "don't mandes a Theo",
            "not a Theo",
            "a Theo don't send it",
        ];
        assert_eq!(wrong(&["Theo"], &theo), []);
    }

    #[test]
    fn to_be_named_beside_a_no_is_not_that() {
        for words in [
            "sigue",
            "no veo a Theo",
            "a Theo no le ha llegado",
            "¿a Theo no?",
            "¿le ha llegado a Theo?",
            "no, a Theo sí",
            "a Nora no, a Theo sí",
            "a Nora no se lo mandes y a Theo sí",
            "not to Nora but to Theo",
            "don't send it to Nora and tell Theo that it is at six",
            "a Theo dile que no puedo ir",
            "tell Theo not to come",
            "but Theo said yes",
            "por qué no puedo ver las fotos de Theo",
            "no sé, a Theo mejor más corto",
            "a Theodora no",
            // They want it to go there, or nowhere else.
            "don't tell Theo that it is a surprise",
            "don't tell Theo why",
            "no le digas a Theo que a las seis",
            "no le digas a Theo lo de la fiesta",
            "don't forget Theo",
            "don't leave Theo out",
            "nobody but Theo",
            "a nadie más que a Theo",
            "no se lo mandes a nadie más que a Theo",
            "only to Theo",
            "no solo a Theo",
        ] {
            assert!(!takes_off(words, "Theo"), "{words}");
        }
        // Words that are in many names, or in none.
        assert!(!takes_off("no los mandes", "Los de la uni") && !takes_off("el viernes no", "Cena de viernes"));
        assert!(!takes_off("a Theo no", "") && !takes_off("a Theo no", "❤️"));
    }

    #[test]
    fn it_can_be_about_the_others_too() {
        use Others::{GetNone, GoOn, MayWait, Wait};
        for (all, means) in [
            (
                &[
                    "sigue",
                    "gracias",
                    "¿qué tal va?",
                    "a Nora no",
                    "don't send it to Theo",
                    "no se lo mandes a Theo",
                    "a Theo mejor no se lo mandes",
                    "no, a Theo no",
                    "nein, nicht an Theo",
                    "a Theo no, sigue con los demás",
                    "quedan solo dos",
                    "sigue tú solo",
                    "solo falta Theo",
                    "¿solo a Nora?",
                    "no solo a Nora",
                    "ja, frag nicht mehr",
                    "もう確認しないで",
                ][..],
                GoOn,
            ),
            (
                &[
                    "espera",
                    "wait",
                    "no",
                    "nein",
                    "don't send any more",
                    "no mandes más",
                    "don't send it, not even to Theo",
                    "espera, a Theo no",
                ],
                Wait,
            ),
            (
                &[
                    "only to Ada",
                    "solo a Nora",
                    "solo con Ada",
                    "solo quiero que le escribas a Ada",
                    "a Ada nada más",
                    "just tell Ada",
                    "solo a ella",
                    "nobody else",
                    "a nadie más",
                    "to nobody but Ada",
                    "a los demás no",
                    "a los demás no se lo mandes",
                    "not to the others",
                    "don't send it to anybody else",
                ],
                GetNone,
            ),
            (
                &[
                    "nur an Ada",
                    "nicht an Bob, und frag nicht mehr",
                    "seulement à Ada",
                    "tylko do Ady",
                    "不要发给西奥",
                    "跳过西奥",
                    "テオは外して",
                    "테오한테는 보내지 마",
                    "테오는 빼 줘",
                    "ليس لنورا",
                    "Norze nie",
                    "エイダだけ",
                    "só para a Ada",
                    "chỉ gửi cho Ada",
                    "solo a mi madre",
                    "only to my mother",
                ],
                MayWait,
            ),
        ] {
            for words in all {
                assert_eq!(what_of_the_others(words, &["Nora", "Theo", "Ada"]), means, "{words}");
            }
        }
        // Nobody is named who is not on the list.
        assert_eq!(what_of_the_others("a Bob no se lo mandes", &["Nora"]), Wait);
        assert_eq!(what_of_the_others("espera", &[]), Wait);
        assert!(GoOn < MayWait && MayWait < Wait && Wait < GetNone);
    }
}
