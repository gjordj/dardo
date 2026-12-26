//! Whether what they said yes to is still there: the same button, for the same money.

use std::sync::LazyLock;

use dardo_lines::Element;
use regex::Regex;

use crate::linear::build;
use crate::words::{amounts, before_an_amount};

/// It is the one they were asked about, whatever amount it shows by now.
pub fn is_still(then: &Element, now: &Element) -> bool {
    // One of them can come from a list that says less of it.
    let agree = |one: &str, other: &str| one.is_empty() || other.is_empty() || letters(one) == letters(other);
    let is_called_so = match letters(then.name()).is_empty() {
        false => letters(then.name()) == letters(now.name()),
        // A price alone, or an icon.
        true => then.describe() == now.describe(),
    };
    then.role == now.role && is_called_so && agree(&then.dialog, &now.dialog) && agree(&then.app, &now.app)
}

/// It costs what they heard: it and its dialog show the same amounts, and it takes them as
/// often. Where there is none, it buys as many of whatever it is. A clock that runs says
/// nothing of that.
pub fn costs_the_same(then: &Element, now: &Element) -> bool {
    let is_one_dialog =
        then.dialog.is_empty() || now.dialog.is_empty() || numbers(&then.dialog) == numbers(&now.dialog);
    let is_as_often = how_often(then.name()) == how_often(now.name());
    is_one_dialog && is_as_often && numbers(then.name()) == numbers(now.name())
}

/// 3 in "Pagar 3 plazos de 20 €". A number behind the amount can be a clock without a colon.
fn how_often(name: &str) -> Vec<String> {
    counts(before_an_amount(name))
}

fn letters(text: &str) -> String {
    let letters = text.chars().filter(|c| c.is_alphabetic());
    letters.flat_map(char::to_lowercase).collect()
}

/// The amounts in it, or all of its numbers when it has none.
fn numbers(text: &str) -> Vec<String> {
    let money: Vec<String> = amounts(text)
        .map(|amount| amount.split_whitespace().collect())
        .collect();
    match money.is_empty() {
        true => counts(text),
        false => money,
    }
}

/// Its numbers without a clock: "4:59", "59 s". Minutes stay, as one can buy those.
fn counts(text: &str) -> Vec<String> {
    static CLOCK: LazyLock<Regex> = LazyLock::new(|| build(r"\d+(?::\d+)+|\d+ ?(?:s|sec|seg)\b"));
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| build(r"\d+(?:[.,]\d+)*"));
    let text = CLOCK.replace_all(text, " ");
    NUMBER
        .find_iter(&text)
        .map(|number| number.as_str().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use dardo_lines::testing::element;

    use super::*;

    #[test]
    fn it_is_the_same_button_whatever_it_costs_by_now() {
        for (then, now, is_one, costs_the_same) in [
            ("Pagar 41,20 €", "Pagar 41,20 €", true, true),
            ("Pagar 41,20 €", "Pagar 41,20\u{a0}€", true, true),
            ("Pagar 41,20 €", "Pagar 43,20 €", true, false),
            ("Pagar 41,20 €", "Pagar 412,00 €", true, false),
            ("Pay $5", "Pay $5.00", true, false),
            ("Pagar", "Pagar 43,20 €", true, false),
            // Its time runs, and that is no other price.
            ("Pagar 41,20 € (4:59)", "Pagar 41,20 € (1:07)", true, true),
            ("Pagar (4:59)", "Pagar (1:07)", true, true),
            ("Comprar 2 billetes", "Comprar 3 billetes", true, false),
            (
                "Comprar 2 billetes por 40 €",
                "Comprar 2 billetes por 44 €",
                true,
                false,
            ),
            // How many of them there are stands before the amount. A number behind it can be a clock.
            ("Pagar 3 plazos de 20 €", "Pagar 4 plazos de 20 €", true, false),
            ("Pagar 3 plazos de 20 €", "Pagar 3 plazos de 20 €", true, true),
            ("2 x 20 € (4:59)", "2 x 20 € (1:07)", true, true),
            ("(4:59) 2 x 20 €", "(1:07) 2 x 20 €", true, true),
            ("Pagar 41,20 € 59 s", "Pagar 41,20 € 12 s", true, true),
            ("Pagar (59 s) 41,20 €", "Pagar (12 s) 41,20 €", true, true),
            ("Comprar 100 min", "Comprar 300 min", true, false),
            ("Pagar 41,20 €", "Cancelar", false, false),
            ("Pagar 41 EUR", "Pagar 41 USD", false, false),
            // A price alone may be the one of something else.
            ("$4.99", "$4.99", true, true),
            ("$4.99", "$5.99", false, false),
            ("", "", true, true),
            ("", "Pagar", false, true),
        ] {
            let (then, now) = (element("AXButton", then), element("AXButton", now));
            assert_eq!(is_still(&then, &now), is_one, "{} and {}", then.title, now.title);
            let is_as_much = super::costs_the_same(&then, &now);
            assert_eq!(is_as_much, costs_the_same, "{} and {}", then.title, now.title);
        }
        assert!(!is_still(
            &element("AXButton", "Pagar"),
            &element("AXTextField", "Pagar")
        ));
    }

    #[test]
    fn its_dialog_says_what_it_is_about() {
        let ok = |dialog: &str, app: &str| Element {
            dialog: dialog.into(),
            app: app.into(),
            ..element("AXButton", "Confirmar")
        };
        let (shop, bank) = ("org.example.shop", "org.example.bank");
        let then = ok("¿Enviar 20 € a Ana?", shop);
        for (now, is_one, as_much) in [
            (ok("¿Enviar 20 € a Ana?", shop), true, true),
            (ok("¿Enviar 30 € a Ana?", shop), true, false),
            (ok("¿Enviar 20 € a Eva?", shop), false, true),
            (ok("¿Enviar 20 € a Ana?", bank), false, true),
            // A list may leave that out.
            (ok("", ""), true, true),
        ] {
            assert_eq!(is_still(&then, &now), is_one, "{now:?}");
            assert_eq!(costs_the_same(&then, &now), as_much, "{now:?}");
        }
        // It can count the seconds, wherever they stand in it.
        let left = |seconds| ok(&format!("Quedan {seconds} s para pagar 20 €"), shop);
        assert!(costs_the_same(&left(59), &left(12)));
    }
}
