//! The shop that gets the money, as the browser names it: by the host of the page, and spelled as the page spells it.
//! What a page says of itself is no source for more than the spelling.

use std::sync::LazyLock;

use dardo_lines::Element;
use dardo_lines::buttons::{Does, does};
use dardo_text::unicode::lower_without_marks;
use regex::Regex;

use crate::effect::Effect;
use crate::fields::is_address_bar;
use crate::linear::{any_word, build};
use crate::question::NAME_CHARS;
use crate::words::{effects, only_words};

/// They take the money for somebody else, and only their name is in the address.
#[rustfmt::skip]
const FOR_OTHERS: &[&str] = &[
    "adyen", "alipay", "authorize", "bizum", "cash", "checkout", "gocardless", "klarna", "mercadopago", "mollie",
    "paddle", "paypal", "paytrail", "payu", "przelewy24", "razorpay", "redsys", "revolut", "square", "squareup",
    "stripe", "sumup", "trustly", "worldpay",
];

/// Of a page with a total on it. `None`: it is no page, or nobody can tell who gets the money there.
pub(crate) fn shop(listed: &[Element], button: &Element) -> Option<String> {
    if is_a_transfer(button.name()) {
        return None;
    }
    let mut hosts = listed.iter().filter(|it| is_address_bar(it)).map(|it| host(&it.value));
    let host = hosts.next()??;
    // Pages have fields, too, and can name them as they like.
    if hosts.next().is_some() || host.len() > NAME_CHARS {
        return None;
    }
    let name = letters(name_in(host));
    if FOR_OTHERS.contains(&name.as_str()) {
        return None;
    }
    let texts = listed.iter().flat_map(|it| [it.name(), it.value.as_str()]);
    let is_spelled = |part: &&str| part.contains(char::is_uppercase) && letters(part) == name;
    Some(texts.flat_map(parts).find(is_spelled).unwrap_or(host).to_owned())
}

/// It goes to a person, and the page is that of a bank: a total there is all that they have.
pub(crate) fn is_a_transfer(button: &str) -> bool {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| {
        any_word("transfer(?:ir)?|transférer|transférez|virement|überweisen|überweisung|wire|bonifico|przelew|przelej")
    });
    let is_one = |word: &&str| button.contains(word);
    let sends = WORDS.is_match(button)
        || effects(button).contains(&Effect::Sends)
        || ["转账", "轉帳", "送金", "송금"].iter().any(is_one);
    // "Submit order" sends one.
    sends && !only_words(button).is_some_and(|name| does(&name) == Does::Pays)
}

/// `tostado.example` of "https://www.tostado.example/checkout/3". `None`: they are writing something else there.
fn host(address: &str) -> Option<&str> {
    static HOST: LazyLock<Regex> =
        LazyLock::new(|| build(r"^(?:https?://)?(?:www\.)?((?:[\p{L}\d-]+\.)+\p{L}{2,})(?::\d+)?(?:[/?#].*)?$"));
    Some(HOST.captures(address.trim())?.get(1)?.as_str())
}

/// `tostado` of `orders.tostado.example` and of `tostado.co.uk`.
fn name_in(host: &str) -> &str {
    let mut labels = host.rsplit('.').skip(1).peekable();
    let is_of_a_country = |label: &&str| ["co", "com", "net", "org"].contains(label);
    let country = labels.next_if(is_of_a_country);
    labels.next().or(country).unwrap_or(host)
}

/// "Tostado", "Checkout" and "Step 3 of 3" of "Tostado | Checkout | Step 3 of 3".
fn parts(title: &str) -> impl Iterator<Item = &str> {
    let parts = title
        .split(['|', '·', '•', '–', '—'])
        .flat_map(|part| part.split(" - "));
    parts.flat_map(|part| part.split(": ")).map(str::trim)
}

fn letters(name: &str) -> String {
    let mut letters = lower_without_marks(name);
    letters.retain(char::is_alphanumeric);
    letters
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::element;

    fn address(host: &str) -> Element {
        Element {
            value: host.into(),
            ..element("AXTextField", "Address and search bar")
        }
    }

    #[test]
    fn a_shop_is_called_as_its_page_spells_its_address() {
        for (at, title, shop) in [
            (
                "https://www.tostado.example/checkout/3",
                "Tostado | Checkout | Step 3 of 3",
                Some("Tostado"),
            ),
            ("tostado.example", "Checkout - Tostado", Some("Tostado")),
            ("orders.tostado.example", "Orders: Tostado", Some("Tostado")),
            ("tostado.co.uk/pay?id=7", "TOSTADO – your order", Some("TOSTADO")),
            (
                "cafe-del-puerto.example",
                "Pago · Café del Puerto",
                Some("Café del Puerto"),
            ),
            // Nothing there is spelled like it.
            ("www.tostado.example", "Checkout", Some("tostado.example")),
            ("tostado.example", "Tostado Coffee Roasters", Some("tostado.example")),
            ("tostad0.example", "Tostado | Checkout", Some("tostad0.example")),
            // Who gets it there is somebody else.
            ("checkout.stripe.com/c/pay", "Tostado", None),
            // A long one could end in something that nobody sees.
            (
                "tostado.example.orders.of.this.week.and.the.next.example",
                "Tostado",
                None,
            ),
            // They are writing there, or it is no page of a shop.
            ("cheap coffee", "Tostado", None),
            ("localhost:3000", "Tostado", None),
            ("127.0.0.1", "Tostado", None),
            ("", "Tostado", None),
        ] {
            let listed = [address(at), element("AXRadioButton", title)];
            let pay = element("AXButton", "Pay now");
            assert_eq!(super::shop(&listed, &pay).as_deref(), shop, "{title} at {at}");
        }
    }

    #[test]
    fn nobody_is_named_who_may_not_get_it() {
        let (tab, bank) = (element("AXRadioButton", "Tostado"), address("tostado.example"));
        for (button, shop) in [
            ("Pagar", Some("Tostado")),
            ("Place order", Some("Tostado")),
            ("Transferir", None),
            ("Send money", None),
            ("Überweisen", None),
            ("送金する", None),
            // That is what is sent.
            ("Submit order", Some("Tostado")),
        ] {
            let listed = [bank.clone(), tab.clone()];
            assert_eq!(
                super::shop(&listed, &element("AXButton", button)).as_deref(),
                shop,
                "{button}"
            );
        }
        // A field of the page that calls itself so.
        let listed = [address("shop.example"), address("tostado.example"), tab];
        assert_eq!(super::shop(&listed, &element("AXButton", "Pagar")), None);
        assert_eq!(super::shop(&[], &element("AXButton", "Pagar")), None);
    }
}
