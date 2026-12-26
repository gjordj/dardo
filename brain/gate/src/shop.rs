//! The shop that gets the money, as the browser names it: by the host of the page. When that is a name and what
//! names end in, it is spelled as the page spells it. What a page says of itself is no source for more.

use std::sync::LazyLock;

use dardo_lines::buttons::{Does, does};
use dardo_lines::{Element, TEXT_FIELDS};
use dardo_text::unicode::lower_without_marks;
use regex::Regex;

use crate::effect::Effect;
use crate::fields::is_address_bar;
use crate::linear::{any_word, build};
use crate::question::NAME_CHARS;
use crate::words::{effects, only_words};

/// They take the money for somebody else, and only their name is in the address: services, and the banks of
/// those who pay, which ask them once more.
#[rustfmt::skip]
const FOR_OTHERS: &[&str] = &[
    "2checkout", "adyen", "affirm", "afterpay", "alipay", "aplazame", "arcot", "authorize", "bizum", "braintree",
    "braintreegateway", "braintreepayments", "cardinalcommerce", "cash", "ceca", "checkout", "clearpay", "fastspring",
    "gocardless", "gumroad", "klarna", "lemonsqueezy", "mercadopago", "mollie", "monei", "multisafepay", "netcetera",
    "nexi", "paddle", "paycomet", "paypal", "paytrail", "payu", "przelewy24", "razorpay", "redsys", "sequra", "shop",
    "sibs", "skrill", "square", "squareup", "stripe", "sumup", "touchtechpayments", "trustly", "wise", "worldline",
    "worldlinesolutions", "worldpay",
    // Banks.
    "abanca", "abnamro", "americanexpress", "bancamarch", "bancosantander", "bancsabadell", "bankia", "bankinter",
    "bankofamerica", "barclays", "bbva", "bnpparibas", "boursobank", "bunq", "caixabank", "cajamar", "capitalone",
    "chase", "citi", "citibank", "commerzbank", "creditagricole", "deutschebank", "dkb", "evobanco", "halifax",
    "hsbc", "ibercaja", "imagin", "ing", "intesasanpaolo", "kutxabank", "labanquepostale", "laboralkutxa",
    "lloydsbank", "monzo", "n26", "nationwide", "natwest", "openbank", "postbank", "rabobank", "revolut",
    "ruralvia", "sabadell", "santander", "societegenerale", "sparkasse", "starlingbank", "triodos", "unicaja",
    "unicajabanco", "unicredit", "usbank", "wellsfargo", "wizink",
];
/// The same, on the ground of somebody who has a shop, too.
const FOR_OTHERS_AT: [&str; 3] = ["pay.amazon.", "payments.amazon.", "pay.google."];

/// Of a page with a total on it. `None`: it is no page, or nobody can tell who gets the money there.
pub(crate) fn shop(listed: &[Element], button: &Element) -> Option<String> {
    if is_a_transfer(button.name()) {
        return None;
    }
    let mut hosts = listed
        .iter()
        .filter(|it| is_of_the_browser(it))
        .map(|it| host(&it.value));
    let host = hosts.next()??;
    // Not every app says which fields are those of a page.
    if hosts.next().is_some() || host.len() > NAME_CHARS {
        return None;
    }
    if FOR_OTHERS.contains(&letters(name_in(host)).as_str()) || FOR_OTHERS_AT.iter().any(|at| host.starts_with(at)) {
        return None;
    }
    let texts = listed.iter().flat_map(|it| [it.name(), it.value.as_str()]);
    let own = own_name(host);
    let is_spelled = |part: &&str| part.contains(char::is_uppercase) && own.is_some_and(|name| spells(part, name));
    Some(texts.flat_map(parts).find(is_spelled).unwrap_or(host).to_owned())
}

/// The field with the address. A page has fields and lists, too, and can name them as it likes. Only of those that take a
/// text an app says that they are in a page, so nothing else counts.
fn is_of_the_browser(it: &Element) -> bool {
    TEXT_FIELDS.contains(&it.role.as_str()) && !it.is_in_a_page && is_address_bar(it)
}

/// Whether this is the shop that they heard of. By now its page can spell it in another way, or not at all, and then it is
/// its address that is left. Nobody is the same by sounding alike: `tostad0` is somebody else.
pub(crate) fn is_the_same_shop(now: Option<&str>, then: Option<&str>) -> bool {
    let (Some(now), Some(then)) = (now, then) else {
        return now == then;
    };
    let is_at = |called: &str, host: &str| own_name(host).is_some_and(|name| spells(called, name));
    now.to_lowercase() == then.to_lowercase() || is_at(now, then) || is_at(then, now)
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

/// `tostado` of `orders.tostado.example` and of `tostado.co.uk`. `None`: anybody can have the rest of it, as
/// `tostado.top` or `anybody.tostado.example`, and it takes all of it to know who that is.
fn own_name(host: &str) -> Option<&str> {
    static OWN: LazyLock<Regex> = LazyLock::new(|| {
        build(
            r"(?ix)^(?:(?:www|shop|store|checkout|pay|orders)\.)?
              ([^.]+)
              \.(?:com|net|org|shop|store|example|(?:(?:co|com|net|org)\.)?\p{L}{2})$",
        )
    });
    Some(OWN.captures(host)?.get(1)?.as_str())
}

/// "Café del Puerto" is `cafe-del-puerto` and `cafedelpuerto`, and "Tostado" is neither `tos-tado` nor `tostadó`.
fn spells(called: &str, name: &str) -> bool {
    let between = if name.contains('-') { "-" } else { "" };
    let joined = |words: String| {
        let words: Vec<&str> = words
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        words.join(between)
    };
    let name = name.to_lowercase();
    [called.to_lowercase(), lower_without_marks(called)]
        .map(joined)
        .contains(&name)
}

/// The same of any host, as `stripe` of `checkout.stripe.com`.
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

    /// Its name there is Chrome's own, letter for letter.
    #[test]
    fn a_browser_in_another_language_says_where_they_are_too() {
        let of_the_page = Element {
            value: "somebody.example".into(),
            ..element("AXTextField", "Address and search bar")
        };
        for name in [
            "Barra de direcciones y de búsqueda ",
            "Adress- und Suchleiste",
            "Γραμμή διευθύνσεων και αναζήτησης",
            "アドレス検索バー",
        ] {
            let there = Element {
                value: "tostado.example/pagar".into(),
                ..element("AXTextField", name)
            };
            let button = element("AXButton", "Pagar");
            assert_eq!(
                shop(&[there.clone(), button.clone()], &button).as_deref(),
                Some("tostado.example"),
                "{name}"
            );
            // A field of the page takes the place of none.
            assert_eq!(
                shop(&[there, of_the_page.clone(), button.clone()], &button),
                None,
                "{name}"
            );
        }
    }

    /// In full screen, and where a page was installed as an app, no field of the browser shows.
    #[test]
    fn a_field_of_the_page_never_says_who_gets_it() {
        let there = address("tostado.example");
        let in_the_page = Element {
            is_in_a_page: true,
            ..address("molido.example")
        };
        // Of a list its app does not say where it is, and no browser has its address in one.
        let list = Element {
            role: "AXPopUpButton".into(),
            ..address("molido.example")
        };
        let button = element("AXButton", "Pagar");
        for (fields, named) in [
            (vec![&in_the_page], None),
            (vec![&list], None),
            (vec![&in_the_page, &there], Some("tostado.example")),
            (vec![&there, &in_the_page, &list], Some("tostado.example")),
            // Both can be of the browser, as far as their app says.
            (vec![&there, &there, &in_the_page], None),
        ] {
            let listed: Vec<Element> = fields.into_iter().chain([&button]).cloned().collect();
            assert_eq!(shop(&listed, &button).as_deref(), named, "{listed:?}");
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
            ("shop.cafedelpuerto.com.es", "Café del Puerto", Some("Café del Puerto")),
            ("tostadó.example", "Tostadó", Some("Tostadó")),
            ("www.amazon.es/gp/buy", "Amazon", Some("Amazon")),
            // Nothing there is spelled like it.
            ("www.tostado.example", "Checkout", Some("tostado.example")),
            ("tostado.example", "Tostado Coffee Roasters", Some("tostado.example")),
            ("tostad0.example", "Tostado | Checkout", Some("tostad0.example")),
            ("tos-tado.example", "Tostado", Some("tos-tado.example")),
            ("tostadó.example", "Tostado", Some("tostadó.example")),
            // Anybody can have that.
            ("tostado.top", "Tostado", Some("tostado.top")),
            ("anybody.github.io", "GitHub", Some("anybody.github.io")),
            ("sites.google.com/view/coffee", "Google", Some("sites.google.com")),
            // Who gets it there is somebody else.
            ("checkout.stripe.com/c/pay", "Tostado", None),
            ("pay.shop.app/checkout", "Shop", None),
            ("payments.amazon.es/checkout", "Amazon", None),
            ("www.caixabank.es/paga", "CaixaBank", None),
            ("secure5.arcot.com", "Arcot", None),
            ("banque.credit-agricole.fr", "Crédit Agricole", None),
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

    /// The page goes on while they are asked, and its next title is spelled in capitals, or says nothing of the shop.
    #[test]
    fn a_shop_is_the_same_one_as_long_as_its_address_is() {
        for (then, now, is_it) in [
            (Some("Tostado"), Some("Tostado"), true),
            (Some("Tostado"), Some("TOSTADO"), true),
            (Some("Tostado"), Some("tostado.example"), true),
            (Some("orders.tostado.example"), Some("Tostado"), true),
            (Some("Café del Puerto"), Some("cafe-del-puerto.example"), true),
            (None, None, true),
            // Somebody else has that one.
            (Some("Tostado"), Some("tostad0.example"), false),
            (Some("Tostado"), Some("tostadó.example"), false),
            (Some("tostado.example"), Some("tos-tado.example"), false),
            (Some("tostado.example"), Some("tostado.top"), false),
            (Some("Tostado"), Some("tostado.top"), false),
            (Some("Tostado"), Some("Molido"), false),
            (Some("Tostado"), None, false),
            (None, Some("Tostado"), false),
        ] {
            assert_eq!(is_the_same_shop(now, then), is_it, "{then:?}, then {now:?}");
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
