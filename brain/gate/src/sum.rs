//! What a name or a dialog says of money. A sum counts only when that is all it says: "3 x $20" and
//! "$9.99 a month" take more than that, and it is the largest thing that they read.

use std::sync::LazyLock;

use dardo_lines::buttons::{Does, buys, does, tries_again};
use dardo_text::unicode::without_marks;
use regex::Regex;

use crate::effect::Effect;
use crate::linear::build;
use crate::phrases::BUY_IT;
use crate::question::{NAME_CHARS, is_a_yes, named};
use crate::reading::normalize;
use crate::total::is_a_total;
use crate::word_tables::{HOW_THEY_PAY, ONCE_MORE, ONCE_MORE_ANYWHERE};
use crate::words::{amount, effects, has_an_amount, is_some_money, only_words};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Money<'a> {
    /// It speaks of none.
    None,
    /// So much goes out, and who gets it, when it says so: `$5` and `Ana` in "Pay $5 to Ana".
    Sum(&'a str, Option<&'a str>),
    /// There is more to it than one sum.
    More,
}

impl<'a> Money<'a> {
    pub fn of(text: &'a str) -> Money<'a> {
        if !has_an_amount(text) {
            return Money::None;
        }
        // "≈ $18" is only about right, and "$5+" not all.
        let is_exact = !text.contains(['~', '≈', '±', '+']);
        let Some(sum) = amount(text).filter(|sum| is_exact && is_some_money(sum)) else {
            return Money::More;
        };
        let who = who_gets(sum, text);
        let is_all = || only_words(text).is_some_and(|rest| rest.is_empty() || only_agrees(&rest)) || is_a_total(text);
        match who.is_some() || is_all() {
            true => Money::Sum(sum, who),
            false => Money::More,
        }
    }

    pub fn sum(self) -> Option<&'a str> {
        match self {
            Money::Sum(sum, _) => Some(sum),
            _ => None,
        }
    }

    pub fn who(self) -> Option<&'a str> {
        match self {
            Money::Sum(_, who) => who,
            _ => None,
        }
    }
}

/// Who it is begins with a capital letter or an @, as nothing in "Pay $5 to continue" does. Of a
/// long one the end would be cut, and that can be "every month".
fn who_gets<'a>(sum: &str, text: &'a str) -> Option<&'a str> {
    static WHO: LazyLock<Regex> = LazyLock::new(|| build(r"^ (?:to|a|al) ([\p{Lu}@][^.:;?!¿\n]*)[.?!\s]*$"));
    let (before, behind) = text.split_once(sum)?;
    let who = WHO.captures(behind)?.get(1)?.as_str().trim_end();
    let is_whole = who.chars().count() <= NAME_CHARS;
    (is_whole && only_words(before).is_some_and(|does| only_agrees(&does))).then_some(who)
}

/// These words only say that it pays, or yes to that: "Yes, pay now", "Send", "OK".
pub(crate) fn only_agrees(words: &str) -> bool {
    only_pays(words) || is_a_yes(words) || matches!(does(words), Does::Agrees | Does::Sends)
}

/// They only say that it buys something, and that can be one thing in a shop.
pub(crate) fn only_buys(words: &str) -> bool {
    buys(words) || named(words).is_some_and(|it| it.says == BUY_IT)
}

/// They only say that it pays: "Pay now", "Place order", "Confirm".
pub(crate) fn only_pays(words: &str) -> bool {
    matches!(does(words), Does::Pays | Does::Confirms) || named(words).is_some_and(|it| it.does == Effect::Pays)
}

static HOW: LazyLock<Regex> = LazyLock::new(|| build(&format!("(?:^| )(?:{HOW_THEY_PAY}) .*$")));

/// What a button pays, when its name says so: "pagar agua". `None`: it only says that it pays, or how, as "Pay with
/// PayPal" does, or it pays nothing.
pub fn pays_for(name: &str) -> Option<String> {
    let words = only_words(name)?;
    // German ends with the verb: "Mit PayPal bezahlen".
    let before = HOW.replace(&words, "");
    let is_all = before.is_empty() || only_pays(&before);
    (!is_all && effects(&words).contains(&Effect::Pays)).then_some(words)
}

/// It pays in a way that it names, and says nothing of what for: "Pay with PayPal".
pub fn says_how_it_pays(name: &str) -> bool {
    let is_so = |words: String| HOW.is_match(&words) && effects(&words).contains(&Effect::Pays);
    pays_for(name).is_none() && only_words(name).is_some_and(is_so)
}

/// It does something once more: "Reintentar", "Try again with another card", "Volver a pagar". After one that was pressed to
/// pay it is another payment, and no step on the way.
pub fn is_another_try(name: &str) -> bool {
    static AGAIN: LazyLock<Regex> = LazyLock::new(|| {
        let words = format!("(?:^| )(?:{ONCE_MORE})(?: |$)|{ONCE_MORE_ANYWHERE}");
        build(&without_marks(&normalize(&words)))
    });
    tries_again(name) || only_words(name).is_some_and(|words| AGAIN.is_match(&words))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_can_say_that_it_is_not_the_first_time() {
        for name in [
            "Reintentar",
            "Reintentar pago",
            "Volver a intentarlo",
            "Try again with another card",
            "Try payment again",
            "Pay again",
            "Pagar de nuevo",
            "Volver a pagar 18,40 €",
            "Repay once more",
            "Payer à nouveau",
            "Erneut bezahlen",
            "Noch einmal bezahlen",
            "Paga di nuovo",
            "Pagar outra vez",
            "Opnieuw betalen",
            "Zapłać ponownie",
            "Πληρώστε ξανά",
            "ادفع مرة أخرى",
            "もう一度支払う",
            "다시 결제하기",
            "重新支付",
            "再次付款",
            "Thanh toán lại",
        ] {
            assert!(is_another_try(name), "{name}");
        }
        for name in [
            "Pagar 18,40 €",
            "Realizar pedido",
            "Volver a la tienda",
            "Volver",
            "Zurück zum Shop",
            "Race against time",
            "Quay lại",
            "戻る",
            "返回",
            "",
        ] {
            assert!(!is_another_try(name), "{name}");
        }
    }

    #[test]
    fn a_button_can_say_what_it_pays() {
        for (name, what) in [
            ("Pagar agua", Some("pagar agua")),
            ("Pay water bill", Some("pay water bill")),
            ("Pay water bill, $23.10", Some("pay water bill")),
            ("Payer la facture d’eau", Some("payer la facture d eau")),
            // They are for whatever stands there.
            ("Pagar", None),
            ("Pay now", None),
            ("Pagar 18,40 €", None),
            ("Comprar ya", None),
            ("Confirmar", None),
            ("Place order", None),
            ("Pay with PayPal", None),
            ("Pagar con Visa ···· 1234", None),
            ("Mit PayPal bezahlen", None),
            // Nothing goes out by it.
            ("Ver la factura", None),
            ("", None),
        ] {
            assert_eq!(pays_for(name).as_deref(), what, "{name}");
        }
        for (name, is_so) in [
            ("Pay with PayPal", true),
            ("Pagar con Visa ···· 1234", true),
            ("Mit PayPal bezahlen", true),
            ("Pagar", false),
            ("Pagar agua", false),
            ("Pagar agua con PayPal", false),
            ("Compartir con Ana", false),
            ("", false),
        ] {
            assert_eq!(says_how_it_pays(name), is_so, "{name}");
        }
    }
}
