//! The sum that a window shows beside the word "total", for a button that only says "Pay now".
//! They pay by what they read here, so nothing is guessed: two of them that differ are none, and
//! so is one with more to it, as "18 €" with "40" behind it or "$10" with "/month". There is none
//! either where another sum stands in a field, or where the button buys one thing of many.

use std::sync::LazyLock;

use dardo_lines::buttons::fills_a_basket;
use dardo_lines::{Area, Element, TEXT_FIELDS};
use dardo_text::Language;
use dardo_text::unicode::without_marks;
use regex::Regex;

use crate::linear::build;
use crate::reading::normalize;
use crate::still::is_still;
use crate::sum::{only_buys, only_pays};
use crate::words::{amount, amounts, has_an_amount, is_as_much, is_some_money, only_words, takes_off, without_amounts};

/// What is there only to be read.
const TEXTS: [&str; 2] = ["AXStaticText", "text"];

/// What is there to be pressed.
const BUTTONS: [&str; 5] = ["AXButton", "AXLink", "AXMenuButton", "button", "link"];

/// One of the values of these is chosen, and not typed.
const CHOICES: [&str; 1] = ["AXPopUpButton"];

/// In the name of a field for the money that they want to pay, in all of the languages. The Spanish "cantidad" is
/// not here: in most shops it is how many of a thing they take.
const SOME_MONEY: &str = "amount|importe|monto|montant|betrag|importo|valor|quantia|bedrag|kwota|ποσό(?:[^\\w]|$)|مبلغ|\
                          金額|金额|금액|số tiền";

/// Behind the name of a total that has the tax in it. One without the tax is no total here.
const WITH_TAX: &str = "\
    (?:incl|inc|including|inkl|inklusive|inclusief|con|com|avec|mit|z) (?:iva|vat|tax(?:es)?|tva|mwst|ust|btw)|\
    (?:iva|vat|tax(?:es)?|tva) (?:incl|inc|included|incluido|incluído|inclusa|incluse|comprise)|\
    (?:impuestos|impostos) incluidos|tasse incluse|ttc|brutto|με φπα|شامل الضريبة|税込|税込み|含税|含稅|vat 포함|부가세 포함";

/// Behind the name of a total that has the delivery in it. One without it stands above it in many shops, and then nobody
/// can tell which of the two goes out.
const WITH_DELIVERY: &str = "\
    (?:incl|inc|including|with|and) (?:free )?(?:shipping|delivery|postage)(?: (?:costs?|fees?))?|\
    (?:shipping|delivery|postage) (?:incl|included)|\
    (?:con|incl|incluidos?) (?:el )?(?:envío|gastos de envío|portes)|(?:envío|gastos de envío|portes) incluidos?|\
    (?:avec|incl) (?:la )?(?:livraison|frais de (?:port|livraison))|(?:livraison|port) (?:comprise?|inclus|incluse)|\
    (?:inkl|inklusive|mit) (?:versand(?:kosten)?|lieferung)|\
    (?:con|incl) (?:la )?(?:spedizione|consegna|spese di spedizione)|(?:spedizione|consegna) (?:inclusa|compresa)|\
    (?:com|incl) (?:o )?(?:envio|entrega|frete|portes)|(?:envio|entrega|frete|portes) incluíd[oa]s?|\
    (?:incl|inclusief|met) (?:verzending|verzendkosten|bezorging|bezorgkosten)|\
    (?:z|wraz z) (?:dostawą|wysyłką|przesyłką)|με (?:τα )?(?:μεταφορικά|αποστολή)|\
    (?:شامل|مع) (?:الشحن|التوصيل)|送料込み?|배송비 ?포함|含[运運][费費]|\
    (?:gồm|bao gồm|đã gồm) (?:phí )?(?:vận chuyển|giao hàng|ship)";

/// What a shop calls all that goes out, as people write it there. No word is here that some shops use for the goods
/// alone, as the German "Summe".
fn names(language: Language) -> &'static str {
    match language {
        Language::English => {
            "(?:grand |order |final )?total|total (?:amount|price|cost)|(?:total |amount |total amount )(?:due|payable|to pay)|\
             payment amount|amount of (?:the |your )?payment|\
             (?:total |total due |amount due |due |to pay |you pay )(?:today|now)|(?:balance )?due|\
             to pay|you pay"
        }
        Language::Spanish => {
            "(?:importe |precio |coste )?total|total (?:del pedido|pedido|de la compra|compra|final|general)|\
             (?:total |importe |cantidad )?a pagar(?: hoy| ahora)?|total (?:hoy|ahora)|importe del pago"
        }
        Language::French => {
            "(?:montant |prix )?total|total (?:à payer|de la commande|commande|final|général)|\
             (?:montant |net )?à payer|montant du paiement"
        }
        Language::German => {
            "gesamt(?:summe|betrag|preis|kosten)?|total|end(?:betrag|summe|preis)|rechnungsbetrag|\
             zahl(?:ungs)?betrag|zu zahlen(?:der betrag)?"
        }
        Language::Italian => {
            "(?:importo |prezzo )?totale|totale (?:ordine|dell.ordine|da pagare|complessivo|finale|generale)|\
             (?:importo )?da pagare|importo del pagamento"
        }
        Language::Portuguese => {
            "(?:valor |preço |montante )?total|total (?:a pagar|do pedido|da encomenda|da compra|final|geral)|\
             (?:valor )?a pagar|valor do pagamento"
        }
        Language::Dutch => {
            "(?:eind)?totaal|totaal(?:bedrag|prijs)|eindbedrag|(?:totaal )?te betalen(?: bedrag)?|\
             beta(?:al|lings)bedrag"
        }
        Language::Polish => {
            "razem|łącznie|ogółem|(?:razem |łącznie |suma |kwota )?do zapłaty|(?:łączna|całkowita) kwota|\
             (?:suma|kwota) całkowita|kwota płatności"
        }
        Language::Greek => {
            "(?:γενικό |τελικό )?σύνολο|σύνολο (?:παραγγελίας|πληρωμής)|(?:συνολικό|τελικό|πληρωτέο) ποσό|πληρωτέο|\
             ποσό πληρωμής"
        }
        Language::Arabic => {
            "(?:المجموع|الإجمالي)(?: (?:الكلي|النهائي))?|إجمالي (?:الطلب|المبلغ)|المبلغ (?:الإجمالي|الكلي|المستحق)|\
             مبلغ الدفعة?"
        }
        Language::Japanese => {
            "(?:総|税込)?合計(?:金額)?|総額|(?:ご)?注文合計|お?支払い?(?:合計|総額|金額)|(?:ご)?請求(?:額|金額)"
        }
        Language::Korean => "총 ?합계|합계|총액|총 ?금액|(?:최종 |총 ?)?결제 ?금액",
        Language::Chinese => {
            "总计|合计|总额|总价|总金额|订单(?:总额|总价|总计)|应付(?:金额|总额)?|实付(?:款|金额)?|(?:支付|付款)金额|\
             總計|合計|總額|總價|總金額|訂單(?:總額|總價|總計)|應付(?:金額|總額)?|實付(?:款|金額)?|(?:支付|付款)金額"
        }
        Language::Vietnamese => "tổng(?: cộng| tiền| số tiền| thanh toán)?|(?:tổng )?số tiền thanh toán",
    }
}

/// What stands beside a total and is not that: what is left, what is owed, also from before, a deposit, and what is paid
/// now of more. Nobody can tell which of the two goes out by this button, so none of these is ever the sum: a "remaining
/// balance" is mostly paid later, and at a bank the Greek "υπόλοιπο" is all that they have. "Pay now" is not here: that
/// is the button.
fn others(language: Language) -> &'static str {
    match language {
        Language::English => {
            "(?:total |amount |balance )?(?:remaining|outstanding|left)(?: to pay)?|\
             (?:remaining|outstanding|previous|overdue|past due) (?:total|amount|balance)|\
             deposit(?: due)?(?: today| now)?|down payment|(?:first|1st|initial) (?:payment|instal?lment)|\
             pay today|(?:due|paid|payable) (?:today|now)"
        }
        Language::Spanish => {
            "(?:importe |total |cantidad |saldo |deuda )?(?:restante|pendiente|anterior)(?: de pago)?|deuda|\
             (?:resto |queda |falta )?por pagar|resto(?: a pagar)?|\
             depósito|señal|anticipo|primer (?:pago|plazo)|primera cuota|(?:pagas|se paga|pago) (?:hoy|ahora)"
        }
        Language::French => {
            "(?:montant |total |solde )?restant(?: dû)?|solde (?:dû|antérieur|précédent)|reste(?: à payer| dû)?|acompte|\
             premier (?:paiement|versement)|première mensualité|\
             (?:à payer|payable|dû) (?:aujourd.hui|maintenant)"
        }
        Language::German => {
            "(?:noch )?offen(?:er betrag)?|verbleibend(?:er betrag)?|rest(?:summe|betrag)|anzahlung|erste (?:rate|zahlung)|\
             noch zu (?:zahlen|bezahlen)(?:der betrag)?|rückstand|\
             (?:heute|jetzt|sofort) (?:zu zahlen|zu bezahlen|zahlbar|fällig)|(?:zahlbar|fällig) (?:heute|jetzt|sofort)"
        }
        Language::Italian => {
            "(?:importo |totale |saldo )?(?:residuo|rimanente|restante|precedente|insoluto)|acconto|caparra|\
             prima rata|primo pagamento|\
             (?:resta|ancora) da pagare|\
             (?:da pagare|paghi) (?:oggi|ora|adesso|subito)"
        }
        Language::Portuguese => {
            "(?:valor |total |saldo )?(?:restante|em falta|em aberto|anterior|devedor)|sinal|(?:falta|resta) pagar|\
             primeir[oa] (?:pagamento|parcela|prestação)|\
             paga hoje|(?:a pagar|pagamento) (?:hoje|agora)"
        }
        Language::Dutch => {
            "(?:resterend|openstaand)(?: bedrag)?|restbedrag|aanbetaling|nog te betalen(?: bedrag)?|\
             eerste (?:betaling|termijn)|\
             (?:vandaag|nu) te betalen|te betalen (?:vandaag|nu)"
        }
        Language::Polish => {
            "pozostało(?: do zapłaty)?|pozostała kwota|zaliczka|zadatek|pierwsza (?:rata|płatność)|\
             (?:do zapłaty|płatne) (?:dziś|dzisiaj|teraz)"
        }
        Language::Greek => {
            "υπόλοιπο(?: πληρωμής)?|προκαταβολή|πρώτη (?:δόση|πληρωμή)|(?:πληρωτέο|πληρώνετε) (?:σήμερα|τώρα)"
        }
        Language::Arabic => {
            "(?:المبلغ )?المتبقي|الدفعة (?:المقدمة|الأولى)|القسط الأول|العربون|(?:المبلغ )?المستحق (?:اليوم|الآن)"
        }
        Language::Japanese => {
            "お?支払い?残額|残額|残金|前払い?金|内金|頭金|初回(?:の)?(?:お?支払い?)?(?:額|金額)?|\
             (?:本日|今回)の?(?:ご)?(?:お?支払い?|請求)(?:額|金額)?"
        }
        Language::Korean => {
            "남은 ?금액|잔금|미결제 ?금액|계약금|예약금|첫 ?결제(?: ?금액)?|(?:오늘|지금) ?결제(?:할)? ?금액"
        }
        Language::Chinese => {
            "剩余(?:金额)?|待付(?:金额|款)?|还需(?:支付|付款)|定金|订金|尾款|首付款?|首期|现在应付|\
             (?:今日|今天|本次)(?:应付|支付)(?:金额)?|\
             剩餘(?:金額)?|待付金額|還需(?:支付|付款)|訂金|現在應付|(?:今日|今天|本次)(?:應付|支付)(?:金額)?"
        }
        Language::Vietnamese => {
            "(?:số tiền )?còn lại|(?:tiền )?đặt cọc|tiền cọc|trả trước|(?:thanh toán|trả) (?:hôm nay|lần đầu)"
        }
    }
}

/// What goes out by this button, as the window in front shows it. `None`: it does not, or nobody can tell.
pub(crate) fn total<'a>(listed: &'a [Element], button: &Element) -> Option<&'a str> {
    // In a list of bills there is one at each of them, and the total is that of all. One somewhere
    // else is that of another window.
    let mut called_so = listed.iter().filter(|it| is_still(button, it));
    let it = called_so.next()?;
    // What stands behind a dialog is not about it. Of one that only one of them knows nobody can
    // tell what stands in it.
    let is_it = it.area.is_where(button.area) && it.dialog.is_empty() == button.dialog.is_empty();
    if !is_it || called_so.next().is_some() || is_for_one_of_many(listed, it) {
        return None;
    }
    let is_text = |text: &&Element| TEXTS.contains(&text.role.as_str()) && text.dialog == it.dialog;
    let texts: Vec<&Element> = listed.iter().filter(is_text).collect();
    let of = |text: &&'a Element| Some((*text, sums_of(text, &texts)?));
    let totals: Option<Vec<_>> = texts.iter().filter(|text| is_a_total(words(text))).map(of).collect();
    // The head of a column has none.
    let totals: Vec<_> = totals?.into_iter().filter(|(_, sums)| !sums.is_empty()).collect();
    let first = *totals.first()?.1.first()?;
    let is_one = totals
        .iter()
        .flat_map(|(_, sums)| sums)
        .all(|other| is_as_much(other, first));
    let is_all = is_one && is_some_money(first) && !is_typed_otherwise(listed, it, first);
    let last = totals
        .iter()
        .map(|(total, _)| total.area)
        .max_by_key(|area| area.y + area.h)?;
    (is_all && !has_another(&texts, first) && !is_less_by_now(&texts, last, it.area)).then_some(first)
}

/// Something else than `all` is to be paid, too: a deposit now, or more, with what was owed before.
fn has_another(texts: &[&Element], all: &str) -> bool {
    let mut others = texts.iter().filter(|text| is_another(words(text)));
    others.any(|other| sums_of(other, texts).is_none_or(|sums| sums.iter().any(|sum| !is_worth(sum, all))))
}

/// Something is taken off between the last total and the button, as a gift card is, and nobody says what is left. What
/// stands above that total is in it already, and below the button they read what they had before.
fn is_less_by_now(texts: &[&Element], last: Area, button: Area) -> bool {
    let from = last.y + last.h;
    let to = if button.y >= from { button.y } else { from + 3 * last.h };
    let mut between = texts.iter().filter(|it| (from..to).contains(&it.area.center().1));
    between.any(|it| takes_off(words(it)))
}

/// "Buy now" beside one thing of a shop. The total there is that of others: what is in the basket by now, or what people
/// buy together.
fn is_for_one_of_many(listed: &[Element], it: &Element) -> bool {
    let words = |one: &Element| only_words(one.name()).unwrap_or_default();
    let is_beside = |other: &&Element| BUTTONS.contains(&other.role.as_str()) && other.dialog == it.dialog;
    let mut others = listed.iter().filter(is_beside);
    let is_beside_it = |other: &Element| !is_still(it, other) && only_pays(&words(other));
    only_buys(&words(it)) && others.any(|other| fills_a_basket(other.name()) || is_beside_it(other))
}

/// Of a bill they can pay another sum than the one that is due, and that stands in a field.
fn is_typed_otherwise(listed: &[Element], it: &Element, sum: &str) -> bool {
    static BARE: LazyLock<Regex> = LazyLock::new(|| build(r"^\s*\d{1,3}(?:[., ]?\d{3})*[.,]\d{2}\s*$"));
    static MONEY: LazyLock<Regex> = LazyLock::new(|| build(&without_marks(&normalize(SOME_MONEY))));
    let is_a_field = |one: &&Element| {
        let role = one.role.as_str();
        (TEXT_FIELDS.contains(&role) || CHOICES.contains(&role)) && one.dialog == it.dialog
    };
    let says_a_sum = |field: &&Element| {
        let is_for_money = || MONEY.is_match(&without_marks(&normalize(field.name())));
        alone(&field.value).is_some() || BARE.is_match(&field.value) || is_for_money()
    };
    let has_a_number = |field: &&Element| field.value.contains(char::is_numeric);
    let mut fields = listed.iter().filter(is_a_field).filter(has_a_number).filter(says_a_sum);
    fields.any(|field| cents(&field.value) != cents(sum))
}

/// The same sum, also when two pages write it in two ways, as "18,40 €" and "€18.40".
pub fn is_worth(one: &str, other: &str) -> bool {
    is_as_much(one, other) || cents(one).zip(cents(other)).is_some_and(|(one, other)| one == other)
}

/// "84.20" is as much as "$84.20", and "100" as much as "100,00 €".
fn cents(sum: &str) -> Option<u64> {
    static HAS_CENTS: LazyLock<Regex> = LazyLock::new(|| build(r"[.,]\d\d[^\d]*$"));
    let digits: String = sum.chars().filter(char::is_ascii_digit).collect();
    let whole: u64 = digits.parse().ok()?;
    match HAS_CENTS.is_match(sum) {
        true => Some(whole),
        false => whole.checked_mul(100),
    }
}

/// All of it is one of the names, with the sum or without it.
pub(crate) fn is_a_total(text: &str) -> bool {
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        let more = format!("(?: (?:{WITH_TAX}|{WITH_DELIVERY}))*(?: (?:eur|usd|gbp))?");
        one_of(names, &more)
    });
    // A sum that is taken off, or only about right.
    let is_exact = !text.contains(['-', '−', '–', '~', '≈']);
    is_exact && is_called(text, &NAME)
}

/// The same of what is none, however it is written, and whatever stands behind its name: "Deposit (20%)".
pub(crate) fn is_another(text: &str) -> bool {
    static NAME: LazyLock<Regex> = LazyLock::new(|| one_of(others, "(?: .*)?"));
    is_called(text, &NAME)
}

fn is_called(text: &str, name: &Regex) -> bool {
    only_words(&without_amounts(text)).is_some_and(|words| name.is_match(&words))
}

/// `more`: what can stand behind the name.
fn one_of(names: fn(Language) -> &'static str, more: &str) -> Regex {
    let names = format!("^(?:{}){more}$", Language::ALL.map(names).join("|"));
    build(&without_marks(&normalize(&names)))
}

/// What it says itself, or what follows it on its line up to the first text that is no sum. An old price beside the new
/// one is two of them. `None`: there is one, and it is not all.
fn sums_of<'a>(total: &'a Element, texts: &[&'a Element]) -> Option<Vec<&'a str>> {
    let is_all = |text: &Element, sum: &str| {
        let mut beside = texts.iter().filter(|it| **it != total && touches(text, it));
        beside.all(|it| is_nothing(words(it), sum) || alone(words(it)).is_some_and(|other| is_as_much(other, sum)))
    };
    let own: Vec<&str> = amounts(words(total)).collect();
    if !own.is_empty() {
        return own.iter().all(|sum| is_all(total, sum)).then_some(own);
    }
    let behind = texts.iter().filter_map(|&text| Some((far_behind(total, text)?, text)));
    let mut behind: Vec<(i64, &Element)> = behind.collect();
    behind.sort_by_key(|(far, _)| *far);
    let texts: Vec<&Element> = behind.into_iter().map(|(_, text)| text).collect();
    // The head of a column has none.
    let Some(at) = texts.iter().position(|text| has_an_amount(words(text))) else {
        return Some(vec![]);
    };
    let first = alone(words(texts[at]));
    if !texts[..at]
        .iter()
        .all(|text| is_nothing(words(text), first.unwrap_or_default()))
    {
        return Some(vec![]);
    }
    first?;
    let sums = texts[at..].iter().map_while(|&text| Some((text, alone(words(text))?)));
    sums.map(|(text, sum)| is_all(text, sum).then_some(sum)).collect()
}

/// So many pixels behind it on its line, the way it is read.
fn far_behind(total: &Element, text: &Element) -> Option<i64> {
    let (here, there) = (total.area, text.area);
    let is_on_its_line = (here.center().1 - there.center().1).abs() * 2 <= here.h.min(there.h);
    let is_arabic = words(total).chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c));
    let far = match is_arabic {
        true => here.x - (there.x + there.w),
        false => there.x - (here.x + here.w),
    };
    // Where a text ends is cut to a whole pixel.
    (is_on_its_line && far >= -1).then_some(far)
}

/// Nothing is between them, on its line or a little over it, as small cents are.
fn touches(text: &Element, other: &Element) -> bool {
    let (here, there) = (text.area, other.area);
    let is_level = here.y < there.y + there.h && there.y < here.y + here.h;
    let middle = here.center().0;
    let far = match () {
        () if there.x >= middle => there.x - (here.x + here.w),
        () if there.x + there.w <= middle => here.x - (there.x + there.w),
        () => return false,
    };
    is_level && far < here.h
}

/// The sum that this text is. `None`: it says more, if only that it is a part or less than nothing.
fn alone(text: &str) -> Option<&str> {
    let sum = amount(text)?;
    is_nothing(&text.replace(sum, " "), sum).then_some(sum)
}

/// It adds nothing to the sum: the name of its currency, that the tax is in it, or what points to a note.
fn is_nothing(text: &str, sum: &str) -> bool {
    static NOTHING: LazyLock<Regex> = LazyLock::new(|| {
        let tax = without_marks(&normalize(WITH_TAX));
        build(&format!(r"^[\s*:().]*(?:(eur)|(usd)|(gbp)|{tax})?[\s*:().]*$"))
    });
    // "$25.00" and "CAD" is less than it seems.
    let is_its_own = |found: regex::Captures| {
        let signs = ["€", "$", "£"].into_iter().zip(1..);
        signs
            .filter(|(_, at)| found.get(*at).is_some())
            .all(|(sign, _)| sum.contains(sign))
    };
    let text = without_marks(&normalize(text));
    NOTHING.captures(&text).is_some_and(is_its_own)
}

fn words(text: &Element) -> &str {
    match text.value.is_empty() {
        true => text.name(),
        false => &text.value,
    }
}

#[cfg(test)]
mod tests {
    use dardo_lines::Area;

    use super::*;
    use crate::testing::element;

    /// Texts by where they are, 20 pixels high, and a button.
    fn shop(button: &str, texts: &[(&str, i64, i64)]) -> Vec<Element> {
        let texts = texts.iter().map(|(words, x, y)| Element {
            value: (*words).into(),
            area: Area {
                x: *x,
                y: *y,
                w: 80,
                h: 20,
            },
            ..element("AXStaticText", "")
        });
        texts.chain([element("AXButton", button)]).collect()
    }

    #[test]
    fn the_sum_is_the_one_beside_the_word_total() {
        let shipping = [
            ("Subtotal", 500, 100),
            ("15,00 €", 700, 100),
            ("Envío", 500, 130),
            ("3,40 €", 700, 130),
        ];
        for (texts, sum) in [
            // As most shops have it.
            (&[("Total", 500, 160), ("18,40 €", 700, 160)][..], Some("18,40 €")),
            (&[("Total: 18,40 €", 500, 160)], Some("18,40 €")),
            (
                &[("TOTAL (IVA incluido)", 500, 160), ("18,40 €", 700, 162)],
                Some("18,40 €"),
            ),
            (
                &[("Total", 500, 160), ("EUR", 640, 160), ("€18.40", 700, 160)],
                Some("€18.40"),
            ),
            (&[("Total", 500, 160), ("18,40 € *", 700, 160)], Some("18,40 €")),
            // It says it twice, once with a space that does not break.
            (
                &[
                    ("Total", 500, 160),
                    ("18,40 €", 700, 160),
                    ("Total a pagar: 18,40\u{a0}€", 500, 400),
                ],
                Some("18,40 €"),
            ),
            // The head of a column.
            (
                &[("Total", 700, 20), ("Total", 500, 160), ("18,40 €", 700, 160)],
                Some("18,40 €"),
            ),
            // Nobody can tell which one counts.
            (
                &[
                    ("Total", 500, 160),
                    ("18,40 €", 700, 160),
                    ("Total a pagar", 500, 190),
                    ("8,40 €", 700, 190),
                ],
                None,
            ),
            (
                &[("Total", 500, 160), ("24,00 €", 600, 160), ("18,40 €", 700, 160)],
                None,
            ),
            (&[("Total 24,00 € 18,40 €", 500, 160)], None),
            // It is less than all, more than one of them, or no sum.
            (&[("Total sin IVA", 500, 160), ("15,21 €", 700, 160)], None),
            (&[("Total", 500, 160), ("-18,40 €", 700, 160)], None),
            (&[("Total: -18,40 €", 500, 160)], None),
            (&[("Total", 500, 160), ("desde 18,40 €", 700, 160)], None),
            (
                &[("Total", 500, 160), ("2 artículos", 600, 160), ("18,40 €", 700, 160)],
                None,
            ),
            (&[("Total ahorrado", 500, 160), ("2,00 €", 700, 160)], None),
            // The delivery is in it, and there is another one without it.
            (&[("Total con envío", 500, 160), ("18,40 €", 700, 160)], Some("18,40 €")),
            (
                &[("Total (incl. shipping)", 500, 160), ("€18.40", 700, 160)],
                Some("€18.40"),
            ),
            (
                &[
                    ("Total", 500, 160),
                    ("15,00 €", 700, 160),
                    ("Total con gastos de envío", 500, 190),
                    ("18,40 €", 700, 190),
                ],
                None,
            ),
            (&[("Total", 500, 160), ("3 x 20 €", 700, 160)], None),
            (&[("Total", 500, 160), ("0,00 €", 700, 160)], None),
            // The next text begins right behind it, and it goes on there.
            (&[("Total", 500, 160), ("18 €", 700, 160), ("40", 781, 160)], None),
            (&[("Total", 500, 160), ("$18", 700, 160), (".40", 781, 145)], None),
            (&[("Total: 18 €", 500, 160), ("40", 581, 160)], None),
            (
                &[
                    ("Total", 500, 160),
                    ("$10", 700, 160),
                    ("/month, billed yearly", 781, 160),
                ],
                None,
            ),
            (
                &[
                    ("Total", 500, 160),
                    ("18,40 €", 700, 160),
                    ("+ gastos de envío", 785, 160),
                ],
                None,
            ),
            (&[("Total", 500, 160), ("$18.40", 700, 160), ("CAD", 785, 160)], None),
            // Or it does not.
            (
                &[("Total", 500, 160), ("$18.40", 700, 160), ("USD", 785, 160)],
                Some("$18.40"),
            ),
            (
                &[("Total", 500, 160), ("18,40 €", 700, 160), ("(IVA incluido)", 785, 160)],
                Some("18,40 €"),
            ),
            (
                &[
                    ("Total", 500, 160),
                    ("18,40 €", 700, 160),
                    ("Envío", 900, 160),
                    ("desde 3,40 €", 1000, 160),
                ],
                Some("18,40 €"),
            ),
            (&[("Total: ₹1,29,999", 500, 160)], Some("₹1,29,999")),
            // It is not beside it.
            (&[("Total", 500, 160), ("18,40 €", 700, 190)], None),
            (&[("4,90 €", 100, 160), ("Total", 500, 160)], None),
            (&[], None),
        ] {
            let texts = [&shipping[..], texts].concat();
            let listed = shop("Pagar ahora", &texts);
            assert_eq!(total(&listed, &element("AXButton", "Pagar ahora")), sum, "{texts:?}");
        }
    }

    #[test]
    fn what_is_taken_off_below_the_total_is_not_in_it() {
        let whole = Some("50,00 €");
        for (words, y, sum) in [
            ("Tarjeta regalo −20,00 €", 190, None),
            ("- 20,00 €", 190, None),
            ("-€20.00", 190, None),
            ("€ -20,00", 190, None),
            ("(–$20.00)", 190, None),
            // It stands above, and is in the total already.
            ("Descuento −20,00 €", 130, whole),
            // Nothing is taken off by these.
            ("Envío: 2 - 4 €", 190, whole),
            ("Envío: 2-4 €", 190, whole),
            ("Envío exprés - 9,90 €", 190, whole),
            ("Estándar 4,95 € - 3 a 5 días", 190, whole),
            ("2 € - 4 €", 190, whole),
            ("Llega el 28-30 dic", 190, whole),
            ("Has ahorrado 20,00 €", 190, whole),
        ] {
            let texts = [("Total", 500, 160), ("50,00 €", 700, 160), (words, 500, y)];
            let listed = shop("Pagar", &texts);
            assert_eq!(total(&listed, &element("AXButton", "Pagar")), sum, "{words}");
        }
        // Below it stands what is left.
        let texts = [
            ("Total", 500, 160),
            ("30,00 €", 700, 160),
            ("Puntos −20,00 €", 500, 190),
            ("Total a pagar", 500, 220),
            ("30,00 €", 700, 220),
        ];
        assert_eq!(
            total(&shop("Pagar", &texts), &element("AXButton", "Pagar")),
            Some("30,00 €")
        );
    }

    /// Of a bill they read below the button what they have paid before.
    #[test]
    fn what_stands_below_the_button_is_not_taken_off() {
        let button = |y| Element {
            area: Area {
                x: 500,
                y,
                w: 80,
                h: 20,
            },
            ..element("AXButton", "Pay now")
        };
        let texts = [
            ("Amount due", 500, 160),
            ("$84.20", 700, 160),
            ("Payment received", 500, 260),
            ("−$80.00", 700, 260),
        ];
        for (y, sum) in [(190, Some("$84.20")), (290, None)] {
            let mut listed = shop("", &texts);
            listed.push(button(y));
            assert_eq!(total(&listed, &button(y)), sum, "{y}");
        }
        // Nor does a name without a sum say that it is in it by now.
        let texts = [
            ("Total", 500, 160),
            ("50,00 €", 700, 160),
            ("Tarjeta regalo −20,00 €", 500, 190),
            ("A pagar", 500, 220),
            ("30", 700, 220),
            (",00 €", 781, 215),
        ];
        assert_eq!(total(&shop("Pagar", &texts), &element("AXButton", "Pagar")), None);
    }

    /// A hotel takes a part of it now, something was paid before, or is owed from before. By the same button can go out one
    /// of them or the other: that takes the sum away, and gives none.
    #[test]
    fn what_is_owed_or_left_is_never_the_sum() {
        for (language, names) in [
            (
                Language::English,
                ["Remaining balance", "Deposit due today", "Left to pay"],
            ),
            (
                Language::Spanish,
                ["Resto a pagar", "Importe pendiente", "Pendiente de pago"],
            ),
            (Language::French, ["Solde restant dû", "Acompte", "Reste à payer"]),
            (Language::German, ["Restbetrag", "Anzahlung", "Noch zu zahlen"]),
            (Language::Italian, ["Importo residuo", "Caparra", "Da pagare oggi"]),
            (Language::Portuguese, ["Valor em falta", "Sinal", "A pagar hoje"]),
            (Language::Dutch, ["Resterend bedrag", "Aanbetaling", "Nog te betalen"]),
            (
                Language::Polish,
                ["Pozostało do zapłaty", "Zaliczka", "Do zapłaty dzisiaj"],
            ),
            (Language::Greek, ["Υπόλοιπο πληρωμής", "Προκαταβολή", "Πληρωτέο σήμερα"]),
            (Language::Arabic, ["المبلغ المتبقي", "العربون", "المستحق اليوم"]),
            (Language::Japanese, ["残額", "内金", "本日のお支払い額"]),
            (Language::Korean, ["남은 금액", "계약금", "오늘 결제할 금액"]),
            (Language::Chinese, ["待付金额", "定金", "今日支付"]),
            (
                Language::Vietnamese,
                ["Số tiền còn lại", "Tiền đặt cọc", "Thanh toán hôm nay"],
            ),
        ] {
            // Something can stand behind it: "Deposit (20%)".
            let more = names.map(|name| format!("{name} (20 %)"));
            for name in names.into_iter().chain(more.iter().map(String::as_str)) {
                let at = if language == Language::Arabic { 300 } else { 700 };
                let sum = |texts: &[(&str, i64, i64)]| {
                    total(&shop("Pay now", texts), &element("AXButton", "Pay now")).map(str::to_owned)
                };
                let all = [("Total", 500, 160), ("€50.00", 700, 160)];
                for (other, says) in [
                    ("€30.00", None),
                    // This bill, and the one before it.
                    ("€84.20", None),
                    // It says the same with another word.
                    ("€50", Some("€50.00")),
                    // Nobody can tell how much that is.
                    ("from €30.00", None),
                ] {
                    let other = [(name, 500, 190), (other, at, 190)];
                    let texts = [&all[..], &other].concat();
                    assert_eq!(sum(&texts).as_deref(), says, "{language:?}: {texts:?}");
                    assert_eq!(sum(&other), None, "{language:?}: {other:?}");
                }
            }
        }
    }

    /// "Other amount" on the page of a bill, or a tip.
    #[test]
    fn what_stands_in_a_field_can_be_what_goes_out() {
        let due = Some("$84.20");
        for (name, value, sum) in [
            ("Other amount", "100.00", None),
            ("Other amount", "100", None),
            ("Otro importe", "842,00", None),
            ("Wunschbetrag", "50", None),
            ("Ποσό", "50", None),
            ("", "$100.00", None),
            ("Tip", "3.00", None),
            ("Amount", "84.20", due),
            ("Amount", "$84.20", due),
            // Nothing is typed there, or something else.
            ("Other amount", "", due),
            ("Quantity", "2", due),
            ("Cantidad", "2", due),
            ("Ποσότητα", "2", due),
            ("Card number", "4111 1111 1111 1111", due),
            ("Expires", "12/28", due),
            ("ZIP code", "94107", due),
            ("Address and search bar", "power.example/pay?amount=100.00", due),
        ] {
            for role in ["AXTextField", "AXPopUpButton"] {
                let field = Element {
                    value: value.into(),
                    ..element(role, name)
                };
                let mut listed = shop("Pay now", &[("Amount due", 500, 160), ("$84.20", 700, 160)]);
                listed.push(field.clone());
                assert_eq!(total(&listed, &element("AXButton", "Pay now")), sum, "{field:?}");
                // On the page behind a dialog.
                let dialog = String::from("Add a card");
                listed.push(Element { dialog, ..field });
                listed.swap_remove(3);
                assert_eq!(total(&listed, &element("AXButton", "Pay now")), due, "{listed:?}");
            }
        }
        // On the page after it, both of them stand there to be read.
        let texts = [
            ("Amount due", 500, 160),
            ("$84.20", 700, 160),
            ("Payment amount", 500, 190),
            ("$100.00", 700, 190),
        ];
        let sum =
            |texts| total(&shop("Confirm payment", texts), &element("AXButton", "Confirm payment")).map(str::to_owned);
        assert_eq!((sum(&texts), sum(&texts[2..]).as_deref()), (None, Some("$100.00")));
    }

    #[test]
    fn a_total_has_a_name_in_every_language() {
        for (language, whole, part) in [
            (Language::English, "Order total", "Subtotal"),
            (Language::Spanish, "Importe total", "Total sin IVA"),
            (Language::French, "Total à payer (TTC)", "Total HT"),
            (Language::German, "Gesamtsumme inkl. MwSt.", "Zwischensumme"),
            (Language::Italian, "Totale dell’ordine", "Subtotale"),
            (Language::Portuguese, "Valor total", "Subtotal"),
            (Language::Dutch, "Totaal incl. btw", "Subtotaal"),
            (Language::Polish, "Łącznie do zapłaty", "Suma częściowa"),
            (Language::Greek, "ΓΕΝΙΚΟ ΣΥΝΟΛΟ", "Υποσύνολο"),
            (Language::Arabic, "الإجمالي", "المجموع الفرعي"),
            (Language::Japanese, "ご注文合計（税込）", "小計"),
            (Language::Korean, "총 결제 금액", "소계"),
            (Language::Chinese, "应付金额", "小计"),
            (Language::Vietnamese, "Tổng cộng", "Tạm tính"),
        ] {
            let sum = |name: &str| {
                // In Arabic it stands at the left.
                let at = if language == Language::Arabic { 300 } else { 700 };
                let listed = shop("Pay now", &[(name, 500, 160), ("€18.40", at, 160)]);
                total(&listed, &element("AXButton", "Pay now")).map(str::to_owned)
            };
            assert_eq!(sum(whole).as_deref(), Some("€18.40"), "{language:?}");
            assert_eq!(sum(part), None, "{language:?}");
        }
    }

    #[test]
    fn a_button_that_is_there_twice_pays_a_part_of_it() {
        let texts = [("Total", 500, 160), ("540,00 €", 700, 160)];
        let mut listed = shop("Pagar", &texts);
        let button = element("AXButton", "Pagar");
        assert_eq!(total(&listed, &button), Some("540,00 €"));
        assert_eq!(
            total(&listed, &element("AXButton", "Comprar")),
            None,
            "it is in another window"
        );
        listed.push(button.clone());
        assert_eq!(total(&listed, &button), None);
    }

    /// Two windows of one browser stand side by side, with a shop in each of them.
    #[test]
    fn the_total_is_the_one_of_the_window_with_the_button() {
        let listed = shop("Pagar", &[("Total", 500, 160), ("58,00 €", 700, 160)]);
        for (x, sum) in [(0, Some("58,00 €")), (900, None)] {
            let area = Area { x, ..Area::default() };
            let button = Element {
                area,
                ..element("AXButton", "Pagar")
            };
            assert_eq!(total(&listed, &button), sum, "{x}");
        }
    }
}
