//! What a button, the dialog that it is in and the window around it say of the money that goes out
//! by it. Nothing is guessed: a line that is not there is better than one that is wrong.

use dardo_lines::Element;
use dardo_protocol::Payment;

use crate::effect::Effect;
use crate::question::{NAME_CHARS, short};
use crate::shop::shop;
use crate::total::total;
use crate::words::{amount, amount_to, effects, has_an_amount};

/// What it says itself counts before what its dialog says, and that before what the window shows:
/// `listed` is all of that, and nothing when nobody has looked.
pub(crate) fn paid_by(on: &Element, listed: &[Element]) -> Payment {
    let own = amount(on.name());
    // "Pay $5" in "Pay $4 to Ana" is more than she gets.
    let is_as_much = |(amount, _): &(&str, &str)| own.is_none_or(|own| own == *amount);
    let somebody = pays_somebody(on.name()).or_else(|| pays_somebody(&on.dialog).filter(is_as_much));
    let total = total(listed, on);
    // "3 x $20 or $58" is not clear, and the total does not make it so.
    let all = total.filter(|_| !has_an_amount(on.name()));
    // They check out where there is a total, and the page is that of the shop then.
    let seller = || total.and_then(|_| shop(listed, on));
    Payment {
        amount: own.or_else(|| amount(&on.dialog)).or(all).map(str::to_owned),
        to: somebody.map(|(_, who)| short(who, NAME_CHARS)).or_else(seller),
        what: None,
    }
}

/// How much, and who gets it: `$5` and `Ana` in "Pay $5 to Ana".
pub(crate) fn pays_somebody(text: &str) -> Option<(&str, &str)> {
    amount_to(text).filter(|_| effects(text).contains(&Effect::Pays))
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
            // Nobody can tell which one counts.
            ("Pay", "$39.00 and $2.20 of taxes", None, None),
            ("Pagar 3 plazos de 20 € o 58 €", "", None, None),
            ("Pay now", "", None, None),
            ("", "", None, None),
            // That gets no money.
            ("Pay $5 to continue", "", Some("$5"), None),
            ("See more", "$5 to Ana", Some("$5"), None),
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
    fn a_long_name_is_cut_as_it_is_in_the_question() {
        let button = element("AXButton", &format!("Pay $5 to A{}", "a".repeat(80)));
        let cut = format!("A{}…", "a".repeat(NAME_CHARS - 1));
        assert_eq!(paid_by(&button, &[]).to, Some(cut));
    }

    #[test]
    fn the_window_says_what_the_button_does_not() {
        let total = Element {
            value: "Total: 58,00 €".into(),
            ..element("AXStaticText", "")
        };
        for (name, dialog, amount) in [
            ("Pagar", "", Some("58,00 €")),
            ("Pagar", "18,40 € y 3,40 € de envío", Some("58,00 €")),
            ("Pagar", "¿Pagar 20 €?", Some("20 €")),
            ("Pagar 20 €", "", Some("20 €")),
            ("Pagar 3 plazos de 20 € o 58 €", "", None),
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
