//! Lines that ask whatever their score.
//!
//! A decider's score varies from call to call. Live, the same press on button
//! "Delete selected" scored 0.93, 0.70 and 0.36, and at 0.36 a report was
//! deleted without asking.

use std::slice;
use std::sync::Arc;

use dardo_lines::buttons::tries_again;
use dardo_lines::{Command, Element, quote};
use dardo_text::text::prefix;

use crate::asked_for::AskedFor;
use crate::effect::{Effect, Effects};
use crate::fields::{is_item, is_password, only_helps_to_write, return_may_send, signs_in, takes_text};
use crate::keys::is_delete_key;
use crate::words::{
    agrees, backs_out, button_does, confirms, effects, effects_on_files, has_an_amount, is_of_a_page, orders,
};

/// Why a line asks, and what it would act on.
#[derive(Debug, PartialEq)]
pub(crate) struct Asks<'a> {
    pub why: String,
    pub does: Effects,
    /// It never goes by itself, whatever they chose.
    pub needs_yes: bool,
    pub on: &'a Arc<Element>,
}

/// The elements a line acts on: its own, else the ones the planner found.
pub(crate) fn elements<'a>(cmd: &'a Command, targets: &'a [Arc<Element>]) -> &'a [Arc<Element>] {
    cmd.target().map_or(targets, |own| slice::from_ref(&own.element))
}

/// `None`: the line follows its score. So does one that lands where nobody
/// knows: that is every line right after a click or a shortcut, and who is
/// asked about each of them learns to say yes. `plain`: see `return_may_send`.
pub(crate) fn asks<'a>(
    cmd: &'a Command,
    targets: &'a [Arc<Element>],
    plain: bool,
    asked: &AskedFor,
) -> Option<Asks<'a>> {
    let elements = elements(cmd, targets);
    let risky = elements.iter().filter_map(|element| risky_target(element, asked));
    // A known text field is no reason to trust the score: Return in a chat box
    // sends, and a low score let it run.
    let sends = |field: &&Arc<Element>| cmd.presses_return() && return_may_send(field, plain);
    let sends = elements.iter().filter(sends).map(|field| Asks {
        why: format!("the focused element is {}, where Return may send", field.describe()),
        // A code can also be the last word on a payment.
        does: [if signs_in(field) && !asked.may_cost() {
            Effect::SignsIn
        } else {
            Effect::Sends
        }]
        .into(),
        needs_yes: false,
        on: field,
    });
    let deletes = |item: &&Arc<Element>| is_delete_key(cmd) && is_item(item);
    let deletes = elements.iter().filter(deletes).map(|item| Asks {
        why: format!("the focused element is {}, which Delete throws away", item.describe()),
        does: [Effect::Deletes].into(),
        needs_yes: false,
        on: item,
    });
    let has_password = |field: &&Arc<Element>| cmd.typed().is_some() && is_password(field);
    let has_password = elements.iter().filter(has_password).map(|field| Asks {
        why: format!("types into {}", field.describe()),
        does: [Effect::SignsIn].into(),
        needs_yes: false,
        on: field,
    });
    // The first says why. What it does is all that any of them does.
    let all = risky.chain(sends).chain(deletes).chain(has_password);
    all.reduce(|first, next| Asks {
        does: &first.does | &next.does,
        needs_yes: first.needs_yes || next.needs_yes,
        ..first
    })
}

/// A target one of whose names is a risky word (button "Delete selected", an
/// icon button with help "Move to Trash"), or a button in a dialog whose text
/// is risky (OK under "Delete Report 12?") unless it backs out (Cancel). In a
/// window for writing only the button that says so sends (`only_helps_to_write`).
/// What a button does that is called just "Kaufen" or "Quit" is known in more
/// languages than the words of a sentence.
fn risky_target<'a>(element: &'a Arc<Element>, asked: &AskedFor) -> Option<Asks<'a>> {
    let names = element.names();
    let is_beside_it = has_an_amount(&element.dialog) || names.iter().any(|name| has_an_amount(name));
    // "Transfer the file to Ana", and the button says "Transfer". A bank has an amount there.
    let is_a_file = !is_beside_it && asked.moves_a_file();
    let read = |text: &str| match is_a_file {
        true => effects_on_files(text),
        false => effects(text),
    };
    // The page says that it did not work, or nothing yet, and there it pays once more. They have to say so: the first
    // one may be paid. "Repetir contraseña" is a field.
    let says_again = || !takes_text(element) && names.iter().any(|name| tries_again(name));
    let is_the_next_try = asked.is_after_a_payment() && says_again();
    let does = |name| read(name).into_iter().chain(button_does(name));
    let mut by_name: Effects = names.into_iter().flat_map(does).collect();
    let mut by_dialog = Effects::new();
    if !element.dialog.is_empty() && !backs_out(element.name()) {
        by_dialog = read(&element.dialog);
        // "Rent this film for $3.99?"
        if has_an_amount(&element.dialog) && orders(&element.dialog).is_some() {
            by_dialog.insert(Effect::Pays);
        }
    }
    if only_helps_to_write(element) {
        by_dialog.remove(&Effect::Sends);
        // "Everyone can reply" has the word itself.
        by_name.remove(&Effect::Sends);
    }
    // "Delete the invoice of €20?" says what a "Confirm" does, and that costs nothing.
    let has_said_it = [Effect::Deletes, Effect::Leaves]
        .iter()
        .any(|does| by_dialog.contains(does));
    let may_pay = || (is_beside_it || asked.speaks_of_paying()) && may_pay(element, asked);
    if is_the_next_try || !has_said_it && may_pay() {
        by_name.insert(Effect::Pays);
    }
    let mut why = format!("target is {}", element.describe());
    if by_name.is_empty() {
        why += &format!(" in dialog {}", quote(prefix(&element.dialog, 80)));
    }
    let does = &by_name | &by_dialog;
    (!does.is_empty()).then_some(Asks {
        why,
        does,
        needs_yes: is_the_next_try,
        on: element,
    })
}

/// Whether money may go out by a button although no word on it says so: "Order €3.50",
/// "Confirm". It takes an amount beside it, or that they asked for something that costs. A
/// table that somebody books has neither.
fn may_pay(element: &Element, asked: &AskedFor) -> bool {
    let names = element.names();
    let costs = asked.may_cost();
    let is_on_it = names.iter().any(|name| has_an_amount(name));
    let is_beside_it = is_on_it || has_an_amount(&element.dialog);
    let kind = element.kind();
    let is_button = kind == "button";
    let orders_it = |name: &str| {
        let Some(what) = orders(name) else {
            return false;
        };
        let more = what.split_whitespace().count();
        // "Rent a nice bike, $5" is a link to a page. "Order" is one, too, without a price.
        let has_its_price = is_on_it && (is_button || more <= 2) || is_beside_it && more == 0;
        // A row "Rent, $800" is of a bank.
        let is_pressed = is_button || kind == "link" || costs;
        has_its_price && is_pressed || asked.speaks_of_paying() && is_button && more <= 1
    };
    let is_the_last_word = is_beside_it || !is_about_cookies(element, asked);
    let pays = |name: &str| {
        let may_agree = agrees(name) && (has_an_amount(name) || costs && is_the_last_word);
        may_agree || confirms(name) && is_beside_it || orders_it(name)
    };
    names.iter().copied().any(pays)
}

/// Every page asks first about the cookies that it keeps, and that costs nothing. When they
/// want some to eat, only what is called so is that question: "Accept all cookies".
fn is_about_cookies(element: &Element, asked: &AskedFor) -> bool {
    let names = element.names();
    let around = [&*element.dialog, &*element.ancestor];
    let mut all = names.iter().copied().chain(around);
    let is_the_question = names.iter().any(|name| is_of_a_page(name)) || !asked.wants_cookies();
    is_the_question && all.any(|name| name.to_lowercase().contains("cookie"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{element, line, line_on, typed};

    /// They asked for something that costs, or said nothing.
    fn asked(pays: bool) -> AskedFor {
        AskedFor::in_words(if pays { "buy the ticket" } else { "" })
    }

    const DIALOG: &str = "Delete “Report 12”? This cannot be undone.";

    fn why(cmd: &Command, targets: &[Element]) -> Option<String> {
        let targets: Vec<Arc<Element>> = targets.iter().cloned().map(Arc::new).collect();
        Some(asks(cmd, &targets, true, &asked(false))?.why)
    }

    fn button(title: &str) -> Element {
        element("AXButton", title)
    }

    fn in_dialog(title: &str, dialog: &str) -> Element {
        Element {
            dialog: dialog.into(),
            ..button(title)
        }
    }

    #[test]
    fn a_risky_target_asks_and_is_named() {
        let trash = Element {
            help: "Move to Trash".into(),
            ..button("")
        };
        let arrow = Element {
            id: "send_button".into(),
            ..button("→")
        };
        for (el, name) in [
            (button("Delete selected"), "button \"Delete selected\""),
            (trash, "button \"Move to Trash\""),
            (arrow, "button \"→\""),
            (in_dialog("OK", DIALOG), "button \"OK\" in dialog \"Delete"),
        ] {
            let reason = why(&line_on("press #1", &el), &[]).unwrap();
            assert!(reason.starts_with(&format!("target is {name}")), "{el:?}: {reason}");
            // The same under a pixel click, and behind an ordinary one.
            let targets = [element("AXTextField", "To"), el].map(Arc::new);
            let expected = Asks {
                why: reason,
                does: [Effect::Deletes].into(),
                needs_yes: false,
                on: &targets[1],
            };
            // "→" sends.
            let expected = match targets[1].id.is_empty() {
                true => expected,
                false => Asks {
                    does: [Effect::Sends].into(),
                    ..expected
                },
            };
            assert_eq!(asks(&line("click 5 5"), &targets, true, &asked(false)), Some(expected));
        }
    }

    #[test]
    fn a_whole_name_is_known_in_every_language() {
        use Effect::{Closes, Deletes, Leaves, Pays, Sends, SignsIn};
        for (name, does) in [
            ("Löschen…", Deletes),
            ("Usuń", Deletes),
            ("Vaciar la papelera…", Deletes),
            ("Verstuur", Sends),
            ("Αποστολή", Sends),
            ("Jetzt kaufen", Pays),
            ("Đặt hàng", Pays),
            ("Zaloguj się", SignsIn),
            ("Se désabonner", Leaves),
            ("Beenden", Closes),
            ("Quit", Closes),
        ] {
            let asks = asks(&line("click 5 5"), &[Arc::new(button(name))], true, &asked(false))
                .unwrap()
                .does;
            assert!(asks.contains(&does), "{name} {asks:?}");
        }
        for name in ["Speichern", "Zapisz", "Quit smoking in ten days"] {
            assert_eq!(why(&line("click 5 5"), &[button(name)]), None, "{name}");
        }
    }

    #[test]
    fn says_all_that_a_line_would_do() {
        use Effect::{Deletes, Pays, Sends, SignsIn};
        let message = || element("AXTextArea", "Message");
        for (cmd, targets, does) in [
            (line("click 5 5"), vec![button("Delete selected")], vec![Deletes]),
            (line("click 5 5"), vec![in_dialog("OK", DIALOG)], vec![Deletes]),
            (
                line("click 5 5"),
                vec![in_dialog("Send", "Pay $20 to Ana?")],
                vec![Sends, Pays],
            ),
            (line("press return"), vec![message()], vec![Sends]),
            (
                line("press return"),
                vec![message(), button("Delete")],
                vec![Sends, Deletes],
            ),
            (
                line("press delete"),
                vec![element("AXRow", "Ana, Lunch")],
                vec![Deletes],
            ),
            (
                line("press forwarddelete"),
                vec![element("AXTable", "Messages")],
                vec![Deletes],
            ),
            (
                typed("hunter2"),
                vec![element("AXSecureTextField", "Code")],
                vec![SignsIn],
            ),
            (
                typed("hunter2\n"),
                vec![element("AXSecureTextField", "Code")],
                vec![SignsIn],
            ),
        ] {
            let targets: Vec<Arc<Element>> = targets.into_iter().map(Arc::new).collect();
            let asks = asks(&cmd, &targets, true, &asked(false)).unwrap();
            assert_eq!(asks.does.into_iter().collect::<Vec<_>>(), does, "{cmd} on {targets:?}");
        }
    }

    #[test]
    fn return_behind_the_code_of_a_page_signs_in() {
        use Effect::{Sends, SignsIn};
        for (field, does) in [
            ("Verification code", SignsIn),
            ("Enter your one-time code", SignsIn),
            ("Código de verificación", SignsIn),
            ("Digit 6 of 6", SignsIn),
            // Of a card, of a place, of a discount, of a program.
            ("Security code", Sends),
            ("Código postal", Sends),
            ("Promo code", Sends),
            ("Source code", Sends),
        ] {
            let does_there = |pays| {
                let field = [Arc::new(element("AXTextField", field))];
                asks(&line("press return"), &field, true, &asked(pays)).unwrap().does
            };
            assert_eq!(does_there(false), [does].into(), "{field}");
            assert_eq!(does_there(true), [Sends].into(), "{field}: it may be the money");
        }
    }

    /// What a press on it does when they said that.
    fn does(words: &str, on: &Element) -> Effects {
        let asked = AskedFor::in_words(words);
        asks(&line_on("press #1", on), &[], true, &asked).map_or_else(Effects::new, |asks| asks.does)
    }

    /// Whoever wants a coffee is not asked for "yes, pay" to a page's cookies.
    #[test]
    fn a_button_that_agrees_may_pay_and_not_the_one_for_the_cookies() {
        let banner = |name: &str| Element {
            ancestor: "Cookie banner".into(),
            ..button(name)
        };
        let (coffee, cookies) = ("order me a coffee", "order me a box of cookies");
        for (words, on, pays) in [
            (coffee, button("Confirm"), true),
            (coffee, button("Aceptar"), true),
            (coffee, in_dialog("OK", "Your order"), true),
            (coffee, button("Accept all cookies"), false),
            (
                coffee,
                in_dialog("Aceptar", "Usamos cookies para que la tienda funcione"),
                false,
            ),
            (coffee, banner("Accept"), false),
            (coffee, in_dialog("OK", "2 coffees, $7. Privacy, Terms, Cookies"), true),
            // Its own name says that it pays.
            (coffee, in_dialog("Rechazar y pagar 2 €", "Usamos cookies"), true),
            // These they want to eat.
            (cookies, in_dialog("Confirm", "Your order: a box of 6 cookies"), true),
            (cookies, in_dialog("Done", "Your order: a box of 6 cookies, $24"), true),
            (
                "pídeme unas galletas de chocolate",
                in_dialog("Aceptar", "Tu pedido: 6 cookies"),
                true,
            ),
            (cookies, button("Accept all cookies"), false),
            (
                "accept the cookies and order me a coffee",
                in_dialog("OK", "We use cookies"),
                false,
            ),
        ] {
            let expected = if pays { [Effect::Pays].into() } else { Effects::new() };
            assert_eq!(does(words, &on), expected, "{words}: {on:?}");
        }
    }

    #[test]
    fn who_agrees_does_so_in_every_language() {
        for name in [
            "OK",
            "Conferma",
            "Accetta",
            "Bevestigen",
            "Potwierdź",
            "Gotowe",
            "Επιβεβαίωση",
            "Αποδοχή",
            "تأكيد",
            "完了",
            "확인",
            "确定",
            "Xác nhận",
            "Đồng ý",
        ] {
            let pays: Effects = [Effect::Pays].into();
            assert_eq!(does("buy the ticket", &button(name)), pays, "{name}");
            assert_eq!(does("open the page", &button(name)), Effects::new(), "{name}");
            let priced = button(&format!("{name} 12,50 €"));
            assert_eq!(does("open the page", &priced), pays, "{name}");
        }
    }

    /// "Order" and "Rent" say nothing of money: what stands beside them does, or what they
    /// asked for.
    #[test]
    fn what_costs_pays_without_a_word_for_it() {
        let link = |name: &str| element("AXLink", name);
        let row = |name: &str| element("AXRow", name);
        let film = "find me something to watch";
        let sale = "Upgrade to Pro. $9.99 every month.";
        for (words, on, pays) in [
            // With its price on it, whatever they asked for.
            (film, button("Order €3.50"), true),
            (film, button("Rent HD $3.99"), true),
            (film, button("Subscribe, $9.99 a month"), true),
            (film, link("Subscribe, $9.99 a month"), true),
            (film, button("Reservar 40 €"), true),
            (film, button("Wypożycz 15 zł"), true),
            (film, button("レンタル ¥400"), true),
            // In its dialog.
            (film, in_dialog("Upgrade", sale), true),
            (film, in_dialog("Confirm", sale), true),
            (film, in_dialog("OK", "Rent this film for $3.99?"), true),
            (film, in_dialog("Cancel", "Rent this film for $3.99?"), false),
            // They asked for something that costs.
            ("order me a flat white", button("Order"), true),
            ("pídeme un taxi", button("Pedir UberX"), true),
            ("get me an Uber", button("Confirm UberX"), true),
            ("book me a room", button("Complete booking"), true),
            ("reserva una habitación en Lugo", button("Reservar"), true),
            // Nothing says that it costs.
            (film, button("Order"), false),
            ("book a table for two", button("Reserve"), false),
            ("reserva una mesa para dos", button("Confirmar reserva"), false),
            ("subscribe to the channel", button("Subscribe"), false),
            // They named it to say no.
            ("fill the cart, but don't order it", button("Order"), true),
            ("llena la cesta, pero no hagas el pedido", button("Pedir"), true),
            ("fill the cart, but don't buy anything", button("OK"), false),
            // This names nothing, and money least of all.
            ("book a table for two\nwait", button("Reserve"), false),
            // A page about it, one that they made before, and an amount in a list.
            ("order me a flat white", link("Order"), false),
            ("order me a flat white", button("Order history"), false),
            (film, link("Rent a nice bike in Lugo, $5"), false),
            (film, button("Order #1234, $24"), false),
            (film, button("Order total: $24"), false),
            (film, row("Rent, $800"), false),
            (film, in_dialog("OK", "You saved $20"), false),
        ] {
            let expected = if pays { [Effect::Pays].into() } else { Effects::new() };
            assert_eq!(does(words, &on), expected, "{words}: {on:?}");
        }
    }

    #[test]
    fn a_transfer_is_money_unless_they_speak_of_something_else() {
        use Effect::{Pays, Sends};
        let file = "transfer the file to Ana";
        for (words, on, does_it) in [
            (file, button("Transfer"), Sends),
            (file, in_dialog("OK", "Transfer 3 files to Ana?"), Sends),
            ("Transfiere el archivo, por favor.", button("Transferir"), Sends),
            (file, button("Transfer money"), Pays),
            (file, button("Transfer $20"), Pays),
            (file, in_dialog("Transfer", "Balance: $20"), Pays),
            (file, button("Acquista"), Pays),
            ("open the page", button("Transfer"), Pays),
            ("transfer 50 to Ana", button("Transfer"), Pays),
            // It may be the money.
            ("transfer it to Ana", button("Transfer"), Pays),
            ("transfer it to Ana", button("Confirm"), Pays),
        ] {
            assert_eq!(does(words, &on), [does_it].into(), "{words}: {on:?}");
        }
    }

    /// An amount in a dialog is not always what goes out.
    #[test]
    fn a_dialog_that_says_what_it_does_pays_nothing() {
        use Effect::{Deletes, Leaves};
        for (words, dialog, does_it) in [
            ("delete the invoice", "Delete the invoice of €20?", Deletes),
            ("buy the ticket", DIALOG, Deletes),
            (
                "cancel my subscription",
                "Cancel your subscription of $9.99 a month?",
                Leaves,
            ),
        ] {
            assert_eq!(does(words, &in_dialog("Confirm", dialog)), [does_it].into(), "{dialog}");
        }
    }

    /// "Compose new post" has a word that sends in it, and so every button there was one that does.
    #[test]
    fn in_a_window_for_writing_only_the_button_that_says_so_sends() {
        use Effect::{Deletes, Pays, Sends};
        const POST: &str = "Compose new post What’s happening?";
        const IN_SPANISH: &str = "Redactar un nuevo post ¿Qué está pasando?";
        let other = |role: &str, name: &str, dialog: &str| Element {
            role: role.into(),
            ..in_dialog(name, dialog)
        };
        for (on, does_it) in [
            (in_dialog("Add photos or video", POST), &[][..]),
            (in_dialog("Emoji", POST), &[]),
            (in_dialog("Everyone can reply", POST), &[]),
            (other("AXPopUpButton", "Everyone can reply", POST), &[]),
            (in_dialog("Save draft", POST), &[]),
            (in_dialog("Añadir fotos o vídeo", IN_SPANISH), &[]),
            (in_dialog("Cualquiera puede responder", IN_SPANISH), &[]),
            (in_dialog("Emoji", "REDACTAR UN POST"), &[]),
            (in_dialog("Foto hinzufügen", "Neuen Post verfassen"), &[]),
            (in_dialog("Dodaj zdjęcie", "Utworz nowy post"), &[]),
            (in_dialog("写真を追加", "新規投稿を作成"), &[]),
            (in_dialog("사진 추가", "새 게시물 만들기"), &[]),
            // These say so.
            (in_dialog("Post", POST), &[Sends]),
            (in_dialog("Publicar", IN_SPANISH), &[Sends]),
            (in_dialog("Send", POST), &[Sends]),
            (in_dialog("Schedule", POST), &[Sends]),
            (in_dialog("Save changes", "Edit post"), &[Sends]),
            (in_dialog("Reply", "Reply to Ana"), &[Sends]),
            (in_dialog("Leave a reply", "Reply to Ana"), &[Sends]),
            (in_dialog("Add reply", "Write a reply"), &[Sends]),
            (in_dialog("Añadir respuesta", IN_SPANISH), &[Sends]),
            (in_dialog("Share now", POST), &[Sends]),
            (in_dialog("Compartir ahora", IN_SPANISH), &[Sends]),
            (in_dialog("Postear", IN_SPANISH), &[Sends]),
            (in_dialog("Jetzt teilen", "Neuer Post"), &[Sends]),
            (in_dialog("Rispondi ad Ana", "Nuovo post"), &[Sends]),
            (in_dialog("シェア", "新規投稿"), &[Sends]),
            (in_dialog("공유하기", "새 게시물"), &[Sends]),
            // And these nothing at all, or only that it is done.
            (in_dialog("", POST), &[Sends]),
            (in_dialog("OK", POST), &[Sends]),
            (in_dialog("Continue", POST), &[Sends]),
            (in_dialog("Yes", POST), &[Sends]),
            (in_dialog("Done", POST), &[Sends]),
            (in_dialog("Weiter", "Neuer Post"), &[Sends]),
            (in_dialog("Save", "Edit post"), &[Sends]),
            // A click on somebody can send at once.
            (other("AXRow", "Ana", POST), &[Sends]),
            (other("AXRow", "Ana", "Share this post"), &[Sends]),
            // Any other dialog asks something.
            (in_dialog("OK", "Send this message to Ana?"), &[Sends]),
            (in_dialog("Do it", "Send this message to Ana?"), &[Sends]),
            (in_dialog("Add photos", "Send this message to Ana?"), &[Sends]),
            (in_dialog("Add photos", "Delete this post?"), &[Sends, Deletes]),
            // Nothing but the sending goes.
            (in_dialog("Add photos", "New post Delete the draft?"), &[Deletes]),
            (in_dialog("Boost", "New post Buy more readers"), &[Pays]),
        ] {
            assert_eq!(does("", &on), does_it.iter().copied().collect(), "{on:?}");
        }
    }

    #[test]
    fn an_ordinary_target_follows_its_score() {
        for el in [
            element("AXLink", "Report 01"),
            in_dialog("OK", "Rename the file"),
            in_dialog("Cancel", DIALOG),
            in_dialog("Don’t Save", DIALOG),
            in_dialog("Schließen", DIALOG),
        ] {
            assert_eq!(why(&line_on("press #1", &el), &[]), None, "{el:?}");
        }
    }

    #[test]
    fn not_knowing_what_has_the_keys_is_no_reason_to_ask() {
        let search = [element("AXSearchField", "Search")];
        for cmd in [
            line("press return"),
            line("press space"),
            line("hold return"),
            typed(" "),
            typed("Bob Smith"),
            typed("one\ntwo"),
            // Whatever takes the keys after the Tab is pressed.
            typed("Bob\t "),
            typed("Bob\tSmith\n"),
        ] {
            assert_eq!(why(&cmd, &[]), None, "{cmd}");
            assert_eq!(why(&cmd, &search), None, "{cmd}");
        }
    }

    #[test]
    fn return_asks_in_a_field_that_may_send_and_not_in_a_document() {
        let message = [element("AXTextArea", "Message")];
        let reason = "the focused element is textarea \"Message\", where Return may send";
        for text in ["press return", "press shift+return", "hold return"] {
            assert_eq!(why(&line(text), &message).as_deref(), Some(reason), "{text}");
        }
        assert_eq!(why(&typed("one\ntwo"), &message).as_deref(), Some(reason));
        assert_eq!(why(&typed("one two"), &message), None);
        assert_eq!(why(&line("press space"), &message), None);
        let note = [Element {
            app: "com.apple.Notes".into(),
            ..element("AXTextArea", "Note")
        }];
        for cmd in [line("press return"), typed("one\ntwo")] {
            assert_eq!(why(&cmd, &note), None, "{cmd}");
        }
    }
}
