//! What a button and the dialog that it is in say of the money that goes out by it.
//! Nothing is guessed: a line that is not there is better than one that is wrong.

use dardo_lines::Element;
use dardo_protocol::Payment;

use crate::effect::Effect;
use crate::question::{NAME_CHARS, short};
use crate::words::{amount, amount_to, effects};

/// What it says itself counts before what its dialog says.
pub(crate) fn paid_by(on: &Element) -> Payment {
    let own = amount(on.name());
    // "Pay $5" in "Pay $4 to Ana" is more than she gets.
    let is_as_much = |(amount, _): &(&str, &str)| own.is_none_or(|own| own == *amount);
    let somebody = pays_somebody(on.name()).or_else(|| pays_somebody(&on.dialog).filter(is_as_much));
    Payment {
        amount: own.or_else(|| amount(&on.dialog)).map(str::to_owned),
        to: somebody.map(|(_, who)| short(who, NAME_CHARS)),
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
            assert_eq!(paid_by(&button), known, "{name} in {dialog}");
        }
    }

    #[test]
    fn a_long_name_is_cut_as_it_is_in_the_question() {
        let button = element("AXButton", &format!("Pay $5 to A{}", "a".repeat(80)));
        let cut = format!("A{}…", "a".repeat(NAME_CHARS - 1));
        assert_eq!(paid_by(&button).to, Some(cut));
    }
}
