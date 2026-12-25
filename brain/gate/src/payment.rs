//! What a button, the dialog that it is in and the window around it say of the money that goes out
//! by it. A sum is exactly what goes out, or there is none, and they read the whole name of the
//! button.

use std::sync::LazyLock;

use dardo_lines::Element;
use dardo_protocol::Payment;
use regex::Regex;

use crate::linear::build;
use crate::shop::{is_a_transfer, shop};
use crate::sum::{Money, only_agrees, only_pays};
use crate::total::total;
use crate::words::{amount, has_an_amount, is_as_much, only_words};

/// What it says itself counts before what its dialog says, and that before what the window shows:
/// `listed` is all of that, and nothing when nobody has looked.
pub(crate) fn paid_by(on: &Element, listed: &[Element]) -> Payment {
    let (own, asked) = (Money::of(on.name()), asked_in(&on.dialog));
    // "$9.99 a month or $99.00 a year": nobody can tell which of them a total there is about.
    let is_a_choice = has_an_amount(&on.dialog) && amount(&on.dialog).is_none();
    let total = total(listed, on).filter(|_| !is_a_choice && !is_a_transfer(on.name()));
    let sum = match own {
        // "Pay the minimum" is less than all.
        Money::None => only_words(on.name()).and_then(|words| {
            let all = total.filter(|_| only_pays(&words));
            let asked = asked.sum().filter(|_| only_agrees(&words));
            let is_one = asked.zip(all).is_none_or(|(asked, all)| is_as_much(asked, all));
            asked.or(all).filter(|_| is_one)
        }),
        own => own.sum(),
    };
    // "Pay $5" in "Pay $4 to Ana" is more than she gets.
    let differs = own
        .sum()
        .zip(asked.sum())
        .is_some_and(|(own, asked)| !is_as_much(own, asked));
    let who = own.who().or(asked.who().filter(|_| !differs));
    // They check out where there is a total, and the page is that of the shop then.
    let seller = || total.and_then(|_| shop(listed, on));
    Payment {
        amount: sum.map(str::to_owned),
        to: who.map(str::to_owned).or_else(seller),
        what: None,
    }
}

/// There is more to say of the money than one sum does.
pub(crate) fn costs_more_than_a_sum(on: &Element) -> bool {
    [Money::of(on.name()), asked_in(&on.dialog)].contains(&Money::More)
}

/// The texts of a dialog stand one behind the other there: "2" and "120,00 €" are "2 120,00 €".
fn asked_in(dialog: &str) -> Money<'_> {
    static JOINED: LazyLock<Regex> = LazyLock::new(|| build(r"\d \d"));
    match Money::of(dialog) {
        Money::Sum(sum, _) if JOINED.is_match(sum) => Money::More,
        money => money,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::element;

    #[test]
    fn a_payment_is_what_its_button_and_its_dialog_say() {
        for (name, dialog, amount, to) in [
            ("Pagar 18,40 €", "", Some("18,40 €"), None),
            ("Pay $41.20", "Checkout", Some("$41.20"), None),
            ("Pagar", "Total: 1.250,00 €", Some("1.250,00 €"), None),
            ("Pay $5 to Ana", "", Some("$5"), Some("Ana")),
            (
                "Pagar",
                "¿Pagar 18,40 € a Café del Puerto?",
                Some("18,40 €"),
                Some("Café del Puerto"),
            ),
            ("Pay €20", "Pay €20 to Ana", Some("€20"), Some("Ana")),
            // What it presses costs more than she gets.
            ("Pay €21", "Pay €20 to Ana", Some("€21"), None),
            ("Pay $5", "You have $90 on your card", Some("$5"), None),
            ("Sí", "¿Pagar 20 €?", Some("20 €"), None),
            ("Pay ₹1,29,999", "", Some("₹1,29,999"), None),
            ("Payer 18€40", "", Some("18€40"), None),
            // Nobody can tell which one counts.
            ("Pay", "$39.00 and $2.20 of taxes", None, None),
            ("Pagar 3 plazos de 20 € o 58 €", "", None, None),
            ("Pay now", "", None, None),
            ("", "", None, None),
            // More goes out, or more often, or nobody knows what for.
            ("Pagar 3 plazos de 20 €", "", None, None),
            ("Subscribe for $9.99/month, billed yearly", "", None, None),
            ("Pay $25.00 CAD", "", None, None),
            ("Pay $18 40", "", None, None),
            ("Pay ١٬٢٩٩٫٠٠ $", "", None, None),
            ("Pay $0.00", "", None, None),
            ("Pay $5 to continue", "", None, None),
            ("Pay ≈ $18.40", "", None, None),
            ("Pay $5+", "", None, None),
            ("Pay $5 to Ana Maria de la Cruz Fernandez every month", "", None, None),
            ("Pay", "7 days free, then $9.99 a month", None, None),
            ("Pay", "Te faltan 11,60 € para el envío gratis", None, None),
            ("See more", "$5 to Ana", None, None),
            ("", "¿Pagar 20 €?", None, None),
            // The texts of a dialog are put together: two for 120 €.
            ("Pagar", "Total 2 120,00 €", None, None),
        ] {
            let button = Element {
                dialog: dialog.into(),
                ..element("AXButton", name)
            };
            let known = Payment {
                amount: amount.map(str::to_owned),
                to: to.map(str::to_owned),
                what: None,
            };
            assert_eq!(paid_by(&button, &[]), known, "{name} in {dialog}");
        }
    }

    #[test]
    fn the_window_says_what_the_button_does_not() {
        let total = Element {
            value: "Total: 58,00 €".into(),
            ..element("AXStaticText", "")
        };
        for (name, dialog, amount) in [
            ("Pagar", "", Some("58,00 €")),
            ("Submit order", "", Some("58,00 €")),
            ("Pagar 20 €", "", Some("20 €")),
            ("Pagar", "¿Pagar 20 €?", Some("20 €")),
            // That is the page behind the dialog.
            ("Pagar", "18,40 € y 3,40 € de envío", None),
            ("Pagar", "¿Seguro?", None),
            ("Pagar 3 plazos de 20 € o 58 €", "", None),
            // It is a part of that, or may be nothing yet.
            ("Pay water bill", "", None),
            ("Pay minimum", "", None),
            ("Pay deposit", "", None),
            ("Continue", "", None),
            // On the page of a bank that is all they have.
            ("Transferir", "", None),
        ] {
            let button = Element {
                dialog: dialog.into(),
                ..element("AXButton", name)
            };
            let listed = [total.clone(), button.clone()];
            assert_eq!(
                paid_by(&button, &listed).amount.as_deref(),
                amount,
                "{name} in {dialog}"
            );
        }
    }

    /// Beside one thing of a shop the total can be that of the basket, or of what people buy with it.
    #[test]
    fn what_buys_one_thing_takes_no_total_of_others() {
        let all = Some("36,80 €");
        for (pressed, others, amount) in [
            ("Buy Now", &["Add to cart, Ethiopia, 250 g"][..], None),
            ("Jetzt kaufen", &["In den Einkaufswagen"], None),
            ("Comprar ya", &["Añadir a la cesta"], None),
            ("Comprar", &["Finalizar compra"], None),
            // In Germany the last button of a shop is called so, too.
            ("Jetzt kaufen", &["Zurück", "Gutschein einlösen"], all),
            // This one pays all of the basket, whatever else one can put into it.
            ("Pagar ahora", &["Añadir al carrito", "Finalizar compra"], all),
        ] {
            let total = Element {
                value: "Total: 36,80 €".into(),
                ..element("AXStaticText", "")
            };
            for role in ["AXButton", "AXLink"] {
                let others = others.iter().map(|name| element(role, name));
                let listed: Vec<Element> = others.chain([total.clone(), element("AXButton", pressed)]).collect();
                let paid = paid_by(&element("AXButton", pressed), &listed);
                assert_eq!(
                    paid.amount.as_deref(),
                    amount,
                    "{pressed} beside {others:?}",
                    others = &listed
                );
            }
            // That is no button: the page is called so.
            let heading = element("AXHeading", others[0]);
            let listed = [heading, total, element("AXButton", pressed)];
            assert_eq!(paid_by(&listed[2], &listed).amount.as_deref(), all, "{pressed}");
        }
    }

    /// Its text is cut at some point, and the first price in it is that of one thing.
    #[test]
    fn what_a_dialog_costs_is_the_total_in_it() {
        let basket = "Your basket. Ethiopia, light roast, 250 g, whole beans $15.00 Remove";
        let text = |words: &str, dialog: &str| Element {
            value: words.into(),
            dialog: dialog.into(),
            ..element("AXStaticText", "")
        };
        let of = |dialog: &str| Element {
            dialog: dialog.into(),
            ..element("AXButton", "Checkout")
        };
        let (behind, inside) = (text("Total: $58.00", ""), text("Total: $18.40", basket));
        let plans = "7 days free, then $9.99 a month or $99.00 a year";
        for (dialog, listed, amount) in [
            (basket, vec![&behind, &inside], Some("$18.40")),
            (basket, vec![&behind], None),
            (plans, vec![&text("Total: $9.99", plans)], None),
            // They differ, or its list does not say what is in the dialog.
            ("Total: $15.00", vec![&text("Total: $18.40", "Total: $15.00")], None),
            (basket, vec![&text("Total: $18.40", "")], None),
        ] {
            let listed: Vec<Element> = listed.into_iter().cloned().chain([of(dialog)]).collect();
            assert_eq!(paid_by(&of(dialog), &listed).amount.as_deref(), amount, "{listed:?}");
        }
        assert_eq!(paid_by(&of(basket), &[inside, of("")]).amount, None);
    }

    #[test]
    fn a_shop_gets_it_where_a_total_stands() {
        let text = |role: &str, title: &str, value: &str| Element {
            value: value.into(),
            ..element(role, title)
        };
        let address = text("AXTextField", "Address and search bar", "tostado.example");
        let total = text("AXStaticText", "", "Total: 18,40 €");
        for (button, around, to) in [
            ("Pagar 18,40 €", vec![&address, &total], Some("tostado.example")),
            ("Pagar", vec![&address, &total], Some("tostado.example")),
            ("Pagar 18,40 € a Ana", vec![&address, &total], Some("Ana")),
            // It can be the page of a bank.
            ("Pagar 18,40 €", vec![&address], None),
            ("Pagar 18,40 €", vec![&total], None),
        ] {
            let button = element("AXButton", button);
            let listed: Vec<Element> = around.into_iter().chain([&button]).cloned().collect();
            assert_eq!(paid_by(&button, &listed).to.as_deref(), to, "{listed:?}");
        }
    }
}
