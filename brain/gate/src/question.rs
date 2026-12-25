//! What the user is asked or told about a line before it runs, in the language
//! they talk in: "Close this tab", «Pago 41,20 €».
//!
//! It says what will be different then, and never how: no key and no place on
//! the screen. Names come from the app on screen, so they always stand in
//! quotes.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use dardo_kernel::Platform;
use dardo_lines::apps::is_browser;
use dardo_lines::keys::has_line_break;
use dardo_lines::way::titles;
use dardo_lines::{Button, Command, Deed, Element, Hold, Verb, clean};
use dardo_protocol::Payment;
use dardo_text::text::prefix;
use dardo_text::tongue::Tongue;
use regex::Regex;

use crate::combos::Combos;
use crate::effect::{Effect, Effects};
use crate::fields::{is_mail, is_password, is_row, is_terminal, keeps_return, reader, takes_text};
use crate::keys::{Held, is_delete_key, is_focus_key, keys_of};
use crate::linear::build;
use crate::payment::{costs_more_than_a_sum, paid_by};
use crate::phrases::{self as says, BUTTONS, Named, Phrase};
use crate::sum::Money;
use crate::words::{amount, effects, is_for_a_message, only_words, what_goes};

pub(crate) const NAME_CHARS: usize = 40;
/// Of a name that is about money. They say yes to all of that.
const MONEY_CHARS: usize = 80;
const TEXT_CHARS: usize = 70;

/// The gravest first.
const GRAVE: [Effect; 5] = [
    Effect::Pays,
    Effect::Deletes,
    Effect::Leaves,
    Effect::SignsIn,
    Effect::Sends,
];

/// For whoever has not said yet that the money may go: what to say.
pub fn to_pay(tongue: Tongue) -> String {
    with_what_pays(says::TO_PAY, tongue)
}

/// The words that money goes by, for whoever reads the phrase.
pub(crate) fn with_what_pays(phrase: Phrase, tongue: Tongue) -> String {
    tongue.pick(phrase).replace("{pays}", tongue.to_say().pays)
}

/// For whoever comes back to a payment that is gone ([`Reply::Gone`]).
///
/// [`Reply::Gone`]: crate::Reply::Gone
pub fn nothing_paid(tongue: Tongue) -> &'static str {
    tongue.pick(says::NOTHING_PAID)
}

/// Before the question about a payment that can be the second one. `pressed`: see
/// [`AskedFor::with_a_payment`].
///
/// [`AskedFor::with_a_payment`]: crate::AskedFor::with_a_payment
pub(crate) fn may_be_paid(pressed: &str, tongue: Tongue) -> String {
    let pressed = match pressed {
        "" => tongue.pick(says::SOMETHING).to_owned(),
        name => tongue.quote(&short(name, NAME_CHARS)),
    };
    tongue.pick(says::MAY_BE_PAID).replace("{}", &pressed)
}

/// What stands beside the sum on the card of a payment. `before`: the one that they said yes to. Where
/// there is none the whole question stands there, and that begins with the name of the `program`.
pub(crate) fn beside_the_sum(
    sum: Option<&str>,
    before: Option<&str>,
    program: Option<&str>,
    tongue: Tongue,
) -> Option<String> {
    let before = before.filter(|before| sum != Some(before)).map(|it| (says::BEFORE, it));
    let program = program.filter(|_| sum.is_some()).map(|it| (says::ASKED_BY, it));
    let words = |(phrase, it): (Phrase, &str)| tongue.pick(phrase).replace("{}", it);
    let words: Vec<String> = before.into_iter().chain(program).map(words).collect();
    (!words.is_empty()).then(|| words.join(". "))
}

/// A line in its turn, and what is known about it.
pub(crate) struct Line<'a> {
    pub cmd: &'a Command,
    /// What it acts on, if anybody knows.
    pub on: Option<&'a Element>,
    /// What it may do, if anybody knows.
    pub does: Option<&'a Effects>,
    /// Money may go out by it.
    pub costs: bool,
    /// The command that it runs, if it is one.
    pub runs: Option<&'a str>,
    /// Before it runs.
    pub held: &'a Held,
    pub platform: Platform,
    /// The one it goes to, by the name that it shows.
    pub app: Option<&'a str>,
    /// What the window in front shows, once somebody has asked for that.
    pub listed: &'a [Element],
    pub tongue: Tongue,
}

impl Line<'_> {
    pub(crate) fn in_words(&self) -> String {
        if let Some(words) = self.shortcut() {
            return words;
        }
        if self.may(Effect::Itself) {
            return self.changes_itself() + &self.say(says::IN_DARDO);
        }
        if let Some(line) = self.runs.map(clean).filter(|line| !line.trim().is_empty()) {
            return self.text(says::RUN, line.trim());
        }
        match &self.cmd.verb {
            Verb::Type(text) | Verb::Use(_, Deed::Type(text)) => self.types(text),
            Verb::Press(_) | Verb::Hold(Hold::Key(_)) => self.presses_a_key(),
            Verb::Open { name, .. } => self.name(says::OPEN, name),
            Verb::Drag { .. } => self.to_it(says::DROP),
            Verb::Click {
                button: Button::Right, ..
            } => self.to_it(says::OPEN_MENU),
            Verb::Click { .. } | Verb::Double(_) | Verb::Use(_, Deed::Press) => self.presses(),
            // Its app may not say what is there, and the line does.
            Verb::Choose(way) => match self.on {
                Some(_) => self.presses(),
                None => self.name(says::PRESS, titles(way).last().copied().unwrap_or(way)),
            },
            Verb::Hold(Hold::Mouse(_)) | Verb::Release(_) => self.presses(),
            _ => self.say(says::GO_ON),
        }
    }

    /// The ones that ask mean the same in nearly every app. A command of a menu does what its keys do.
    fn shortcut(&self) -> Option<String> {
        let means = |keys: BTreeSet<String>| {
            let asks = Combos::of(self.platform).asks(&keys)?;
            Some((keys, asks.does.unwrap_or_default()))
        };
        let of_command = self.on.and_then(|on| keys_of(self.cmd, on));
        let (keys, does) = self.held.chords(self.cmd).chain(of_command).find_map(means)?;
        Some(match () {
            () if does.contains(&Effect::Closes) => self.closes(&keys),
            () if does.contains(&Effect::Deletes) => self.deletes(&keys),
            () if does.contains(&Effect::Sends) => self.sends(),
            () => self.say(says::OPEN_RUN),
        })
    }

    fn closes(&self, keys: &BTreeSet<String>) -> String {
        let (has, is_mac) = (|key: &str| keys.contains(key), self.platform == Platform::Macos);
        let is_tab = (has("w") || has("control")) && !has("shift");
        match self.app {
            Some(app) if has("q") => self.fill(says::QUIT, &short(app, NAME_CHARS)),
            None if has("q") => self.say(says::QUIT_THIS),
            _ if is_mac && has("option") => self.say(says::CLOSE_WINDOWS),
            Some(app) if is_tab && is_browser(app) => self.say(says::CLOSE_TAB),
            _ => self.say(says::CLOSE_WINDOW),
        }
    }

    fn deletes(&self, keys: &BTreeSet<String>) -> String {
        match self.on {
            _ if self.app == Some("Finder") && keys.contains("shift") => self.say(says::EMPTY_TRASH),
            Some(field) if takes_text(field) => self.say(says::DELETE_TEXT),
            // A list has a name of its own, and what is selected in it another.
            Some(row) if is_row(row) && !row.name().is_empty() => self.name(says::DELETE, row.name()),
            _ => self.say(says::DELETE_SELECTED),
        }
    }

    /// What is written goes out.
    fn sends(&self) -> String {
        let Some(field) = self.on.filter(|on| is_written_in(on)) else {
            return self.say(says::SEND_IT);
        };
        if let Some(who) = reader(field) {
            return self.name(says::SEND_MESSAGE_TO, who);
        }
        match field.name() {
            _ if is_password(field) => self.say(says::SIGN_IN),
            _ if is_terminal(field) => self.say(says::RUN_WRITTEN),
            _ if is_mail(field) => self.say(says::SEND_MAIL),
            name if keeps_return(field) || is_for_a_message(name) => self.say(says::SEND_MESSAGE),
            "" => self.say(says::SEND_IT),
            name => self.name(says::SEND_WRITTEN, name),
        }
    }

    fn types(&self, text: &str) -> String {
        // Whoever looks over their shoulder reads it, too.
        if self.on.is_some_and(is_password) {
            return self.say(says::TYPE_PASSWORD);
        }
        let sends = has_line_break(text) && self.may(Effect::Sends);
        let text = clean(text);
        match text.trim() {
            // As the key for it.
            "" if sends => return self.sends(),
            "" => return self.presses(),
            _ => {}
        }
        let mut words = self.text(says::TYPE, &text);
        if let Some(name) = self.on.map(Element::name).filter(|name| !name.is_empty()) {
            words += &self.name(says::IN, name);
        }
        if sends {
            words += &self.say(says::AND_SEND);
        }
        words
    }

    /// A switch says how it is now.
    fn changes_itself(&self) -> String {
        if let Verb::Type(text) = &self.cmd.verb {
            return self.types(text);
        }
        let Some(on) = self.on.filter(|on| !on.name().is_empty()) else {
            return self.say(says::PRESS_UNNAMED);
        };
        let phrase = match on.is_on() {
            Some(true) => says::TURN_OFF,
            Some(false) => says::TURN_ON,
            None => says::PRESS,
        };
        self.name(phrase, on.name())
    }

    /// It is for whatever has the keys.
    fn presses_a_key(&self) -> String {
        match self.on {
            _ if is_delete_key(self.cmd) => self.deletes(&self.held.with_line(self.cmd)),
            Some(field) if self.cmd.presses_return() && is_written_in(field) => self.sends(),
            _ if is_focus_key(self.cmd) => self.presses(),
            _ => self.say(says::SHORTCUT),
        }
    }

    fn presses(&self) -> String {
        let Some(on) = self.on else { return self.unnamed() };
        if let Some(words) = self.does_by_name(on) {
            return words;
        }
        let mut words = match on.name() {
            "" if on.ancestor.is_empty() => self.unnamed(),
            "" => self.name(says::PRESS_NEAR, &on.ancestor),
            name => self.name(says::PRESS, name),
        };
        if !on.dialog.is_empty() {
            words += &self.name(says::IN, &on.dialog);
        }
        // What only the window shows is on their card, and whoever cannot see that hears it.
        let is_new = |sum: &String| !self.listed.is_empty() && !words.contains(sum);
        if let Some(sum) = paid_by(on, self.listed).amount.filter(is_new) {
            words += &self.fill(says::FOR, &sum);
        }
        words
    }

    /// What a button does whose name says only that. `None`: it says more, or
    /// nobody knows it.
    fn does_by_name(&self, on: &Element) -> Option<String> {
        let grave = |does: Effect| GRAVE.iter().position(|it| *it == does);
        let by_dialog = effects(&on.dialog);
        let by_dialog = GRAVE.into_iter().find(|does| by_dialog.contains(does));

        let payment = paid_by(on, self.listed);
        if Money::of(on.name()).who().is_some() {
            return self.pays_them(&payment);
        }
        let name = only_words(on.name())?;
        let button: &Named = match named(&name) {
            // "Transfer" moves files, too.
            Some(own) if own.does == Effect::Pays && self.may(Effect::Sends) && !self.may(Effect::Pays) => return None,
            // "Send" in a dialog about a payment says too little.
            Some(own) if by_dialog.is_some_and(|other| grave(other) < grave(own.does)) => return None,
            Some(own) => own,
            // "OK" does what the dialog says.
            None if is_a_yes(&name) => BUTTONS.iter().find(|it| Some(it.does) == by_dialog)?,
            None => return None,
        };
        if button.does == Effect::Pays {
            if let Some(words) = self.pays_them(&payment) {
                return Some(words);
            }
            if payment.amount.is_none() && costs_more_than_a_sum(on) {
                return None;
            }
        }
        let about = match button.does {
            Effect::Deletes => what_goes(&on.dialog).map(|name| self.tongue.quote(&short(name, NAME_CHARS))),
            Effect::Pays => payment.amount,
            _ => amount(on.name()).map(str::to_owned),
        };
        Some(match about {
            Some(about) => self.fill(button.about, &about),
            None if button.says == says::SEND_IT && is_mail(on) => self.say(says::SEND_MAIL),
            None => self.say(button.says),
        })
    }

    /// What it costs and who gets it, when both are known.
    fn pays_them(&self, Payment { amount, to, .. }: &Payment) -> Option<String> {
        let who = self.tongue.quote(to.as_deref()?);
        Some(self.fill(says::PAY_TO, amount.as_deref()?).replace("{who}", &who))
    }

    /// Nobody knows what is there, only what they asked for.
    fn unnamed(&self) -> String {
        self.say(match () {
            () if self.may(Effect::Pays) => says::MAY_PAY,
            () if self.may(Effect::Deletes) => says::MAY_DELETE,
            () if self.may(Effect::Sends) && self.cmd.presses_return() => says::SEND_IT,
            () if self.may(Effect::Sends) => says::MAY_SEND,
            () if self.cmd.presses_return() => says::CONFIRM,
            () => says::PRESS_UNNAMED,
        })
    }

    fn may(&self, effect: Effect) -> bool {
        self.does.is_some_and(|does| does.contains(&effect))
    }

    fn to_it(&self, phrase: Phrase) -> String {
        match self.on.map(Element::name) {
            Some(name) if !name.is_empty() => self.name(phrase, name),
            _ => self.unnamed(),
        }
    }

    fn name(&self, phrase: Phrase, name: &str) -> String {
        let most = if self.costs { MONEY_CHARS } else { NAME_CHARS };
        self.fill(phrase, &self.tongue.quote(&short(name, most)))
    }

    fn text(&self, phrase: Phrase, text: &str) -> String {
        self.fill(phrase, &self.tongue.quote(&short(text, TEXT_CHARS)))
    }

    fn fill(&self, phrase: Phrase, what: &str) -> String {
        self.say(phrase).replace("{}", what)
    }

    fn say(&self, phrase: Phrase) -> String {
        self.tongue.pick(phrase).to_owned()
    }
}

/// On a PC a chat may be written in a document.
fn is_written_in(element: &Element) -> bool {
    takes_text(element) || keeps_return(element)
}

/// What a button does that is called just so, as [`only_words`] writes it.
pub(crate) fn named(name: &str) -> Option<&'static Named> {
    static NAMED: LazyLock<Vec<Regex>> = LazyLock::new(|| BUTTONS.iter().map(|it| whole(it.names)).collect());
    let at = NAMED.iter().position(|names| names.is_match(name))?;
    Some(&BUTTONS[at])
}

/// It says yes to what stands beside it, and nothing else.
pub(crate) fn is_a_yes(name: &str) -> bool {
    static AGREES: LazyLock<Regex> = LazyLock::new(|| whole(says::AGREES));
    AGREES.is_match(name)
}

/// The whole name is one of these, with a yes before it or a "now" behind it.
fn whole(names: &str) -> Regex {
    let (yes, now) = (says::BEFORE_IT, says::AFTER_IT);
    build(&format!("^(?:(?:{yes}) )?(?:{names})(?: (?:{now}))*$"))
}

pub(crate) fn short(text: &str, most: usize) -> String {
    let cut = prefix(text, most);
    let more = if cut.len() < text.len() { "…" } else { "" };
    format!("{cut}{more}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{element, line, line_on};

    static NOTHING: Effects = Effects::new();

    /// In English and in Spanish.
    fn said(line: Line) -> [String; 2] {
        [Tongue::English, Tongue::Spanish].map(|tongue| Line { tongue, ..line }.in_words())
    }

    fn on<'a>(cmd: &'a Command, on: Option<&'a Element>, does: &'a Effects, held: &'a Held) -> Line<'a> {
        Line {
            cmd,
            on,
            does: Some(does),
            costs: false,
            runs: None,
            held,
            platform: Platform::Macos,
            app: None,
            listed: &[],
            tongue: Tongue::default(),
        }
    }

    #[test]
    fn a_change_in_dardo_is_told_as_one() {
        let own = |role: &str, name: &str, value: &str| Element {
            value: value.into(),
            ..element(role, name)
        };
        let does = [Effect::Itself].into();
        for (text, at, english, spanish) in [
            (
                "click 5 5",
                own("AXCheckBox", "Ask me before it sends, deletes or closes", "1"),
                "Turn off “Ask me before it sends, deletes or close…” in Dardo",
                "Desactivo «Ask me before it sends, deletes or close…» en Dardo",
            ),
            (
                "press space",
                own("AXCheckBox", "Record my voice", "0"),
                "Turn on “Record my voice” in Dardo",
                "Activo «Record my voice» en Dardo",
            ),
            (
                "click 5 5",
                own("AXButton", "Delete", ""),
                "Press “Delete” in Dardo",
                "Pulso «Delete» en Dardo",
            ),
            (
                "press return",
                own("AXTextField", "Add a word", "Zalando"),
                "Press “Add a word” in Dardo",
                "Pulso «Add a word» en Dardo",
            ),
            (
                "type \"Zalando\\n\"",
                own("AXTextField", "Add a word", ""),
                "Type “Zalando” in “Add a word” in Dardo",
                "Escribo «Zalando» en «Add a word» en Dardo",
            ),
            (
                "click 5 5",
                own("AXUnknown", "", ""),
                "Press something without a name in Dardo",
                "Pulso algo que no tiene nombre en Dardo",
            ),
        ] {
            let (cmd, held) = (line(text), Held::default());
            assert_eq!(said(on(&cmd, Some(&at), &does, &held)), [english, spanish], "{text}");
        }
    }

    #[test]
    fn a_shortcut_is_told_by_what_it_does() {
        let (row, list) = (element("AXRow", "Factura luz.pdf"), element("AXOutline", "list view"));
        let field = element("AXTextArea", "Note");
        let mac = Platform::Macos;
        for (keys, platform, app, at, english, spanish) in [
            ("cmd+w", mac, "Safari", None, "Close this tab", "Cierro esta pestaña"),
            ("cmd+w", mac, "Finder", None, "Close the window", "Cierro la ventana"),
            ("cmd+w", mac, "", None, "Close the window", "Cierro la ventana"),
            (
                "cmd+shift+w",
                mac,
                "Google Chrome",
                None,
                "Close the window",
                "Cierro la ventana",
            ),
            (
                "cmd+option+w",
                mac,
                "Finder",
                None,
                "Close all windows",
                "Cierro todas las ventanas",
            ),
            ("cmd+q", mac, "Safari", None, "Quit Safari", "Cierro Safari"),
            ("cmd+q", mac, "", None, "Quit this app", "Cierro esta app"),
            (
                "cmd+delete",
                mac,
                "Finder",
                None,
                "Delete what is selected",
                "Borro lo seleccionado",
            ),
            (
                "cmd+delete",
                mac,
                "Finder",
                Some(&list),
                "Delete what is selected",
                "Borro lo seleccionado",
            ),
            (
                "cmd+delete",
                mac,
                "Finder",
                Some(&row),
                "Delete “Factura luz.pdf”",
                "Borro «Factura luz.pdf»",
            ),
            (
                "delete",
                mac,
                "Mail",
                Some(&row),
                "Delete “Factura luz.pdf”",
                "Borro «Factura luz.pdf»",
            ),
            (
                "cmd+delete",
                mac,
                "Notes",
                Some(&field),
                "Delete the text",
                "Borro el texto",
            ),
            (
                "cmd+shift+delete",
                mac,
                "Finder",
                Some(&row),
                "Empty the trash",
                "Vacío la papelera",
            ),
            ("cmd+shift+d", mac, "Mail", None, "Send it", "Lo envío"),
            (
                "cmd+k",
                mac,
                "Slack",
                None,
                "Use a keyboard shortcut",
                "Uso un atajo de teclado",
            ),
            (
                "ctrl+w",
                Platform::Windows,
                "Firefox",
                None,
                "Close this tab",
                "Cierro esta pestaña",
            ),
            (
                "alt+f4",
                Platform::Windows,
                "Firefox",
                None,
                "Close the window",
                "Cierro la ventana",
            ),
            (
                "win+r",
                Platform::Windows,
                "",
                None,
                "Open the Run box",
                "Abro la ventana Ejecutar",
            ),
        ] {
            let (cmd, held) = (line(&format!("press {keys}")), Held::default());
            let line = Line {
                platform,
                app: Some(app).filter(|app| !app.is_empty()),
                ..on(&cmd, at, &NOTHING, &held)
            };
            assert_eq!(said(line), [english, spanish], "{keys} in {app:?}");
        }
    }

    #[test]
    fn a_sum_that_only_the_window_shows_is_told_too() {
        let total = Element {
            value: "Total: 18,40 €".into(),
            ..element("AXStaticText", "")
        };
        for (name, english, spanish) in [
            ("Pay now", "Pay 18,40 €", "Pago 18,40 €"),
            ("Place order", "Pay 18,40 €", "Pago 18,40 €"),
            (
                "Zahlungspflichtig bestellen",
                "Press “Zahlungspflichtig bestellen” for 18,40 €",
                "Pulso «Zahlungspflichtig bestellen» por 18,40 €",
            ),
        ] {
            let button = element("AXButton", name);
            let listed = [total.clone(), button.clone()];
            let (cmd, held) = (line("click 5 5"), Held::default());
            let line = Line {
                listed: &listed,
                ..on(&cmd, Some(&button), &NOTHING, &held)
            };
            assert_eq!(said(line), [english, spanish], "{name}");
        }
    }

    #[test]
    fn a_command_of_a_menu_is_told_by_its_keys_or_by_its_name() {
        let command = |title: &str, keys: &str| Element {
            keys: keys.into(),
            ..element("AXMenuItem", title)
        };
        let quit = command("Safari beenden", "cmd+q");
        let bin = command("In den Papierkorb legen", "cmd+backspace");
        let empty = command("Papierkorb leeren…", "cmd+shift+backspace");
        for (way, app, at, english, spanish) in [
            (
                "Safari > Safari beenden",
                "Safari",
                Some(quit),
                "Quit Safari",
                "Cierro Safari",
            ),
            (
                "Ablage > In den Papierkorb legen",
                "Finder",
                Some(bin),
                "Delete what is selected",
                "Borro lo seleccionado",
            ),
            (
                "Finder > Papierkorb leeren…",
                "Finder",
                Some(empty),
                "Empty the trash",
                "Vacío la papelera",
            ),
            (
                "Ablage > Löschen",
                "Mail",
                Some(command("Löschen", "")),
                "Press “Löschen”",
                "Pulso «Löschen»",
            ),
            ("File > Print…", "Mail", None, "Press “Print…”", "Pulso «Print…»"),
        ] {
            let (cmd, held) = (line(&format!("choose \"{way}\"")), Held::default());
            let line = Line {
                app: Some(app),
                ..on(&cmd, at.as_ref(), &NOTHING, &held)
            };
            assert_eq!(said(line), [english, spanish], "{way}");
        }
    }

    #[test]
    fn a_shortcut_of_a_key_already_down_is_one_too() {
        let held: Held = ["cmd"].iter().collect();
        for (text, english) in [("press w", "Close the window"), ("type \"w\"", "Close the window")] {
            assert_eq!(said(on(&line(text), None, &NOTHING, &held))[0], english, "{text}");
        }
    }

    #[test]
    fn what_is_written_is_told_by_where_it_goes() {
        let sends = Effects::from([Effect::Sends]);
        let of = |app: &str, element: Element| Element {
            app: app.into(),
            ..element
        };
        let new_mail = Element {
            dialog: "New Message".into(),
            ..element("AXTextField", "To")
        };
        for (field, english, spanish) in [
            (
                element("AXTextArea", "iMessage"),
                "Send the message",
                "Envío el mensaje",
            ),
            (
                element("AXTextField", "Mensaje"),
                "Send the message",
                "Envío el mensaje",
            ),
            (
                element("AXTextArea", "Ask anything"),
                "Send the message",
                "Envío el mensaje",
            ),
            (
                element("AXTextArea", "Message to Ana"),
                "Send the message to “Ana”",
                "Envío el mensaje a «Ana»",
            ),
            (
                element("AXTextArea", "Enviar mensaje a @Ana"),
                "Send the message to “@Ana”",
                "Envío el mensaje a «@Ana»",
            ),
            (
                element("AXTextArea", "Message #general"),
                "Send the message to “#general”",
                "Envío el mensaje a «#general»",
            ),
            (
                element("AXTextArea", "Message Body"),
                "Send the mail",
                "Envío el correo",
            ),
            (new_mail, "Send the mail", "Envío el correo"),
            (
                of("com.apple.Terminal", element("AXTextArea", "")),
                "Run the command",
                "Ejecuto el comando",
            ),
            (
                element("AXTextArea", "Terminal 1, zsh"),
                "Run the command",
                "Ejecuto el comando",
            ),
            (
                element("AXTextField", "Project name"),
                "Send what is in “Project name”",
                "Envío lo escrito en «Project name»",
            ),
            (element("AXTextField", ""), "Send it", "Lo envío"),
            (element("AXSecureTextField", "Password"), "Sign in", "Inicio sesión"),
        ] {
            for keys in ["press return", "press cmd+return"] {
                let (cmd, held) = (line(keys), Held::default());
                assert_eq!(
                    said(on(&cmd, Some(&field), &sends, &held)),
                    [english, spanish],
                    "{field:?}"
                );
            }
        }
        let (cmd, held) = (line("press return"), Held::default());
        assert_eq!(said(on(&cmd, None, &sends, &held)), ["Send it", "Lo envío"]);
    }

    #[test]
    fn a_text_is_told_as_it_is_and_a_password_is_not() {
        let sends = Effects::from([Effect::Sends]);
        let message = element("AXTextArea", "Message");
        let secret = element("AXSecureTextField", "Code");
        for (text, field, english, spanish) in [
            ("type \"hola\"", None, "Type “hola”", "Escribo «hola»"),
            (
                "type \"On my way\"",
                Some(&message),
                "Type “On my way” in “Message”",
                "Escribo «On my way» en «Message»",
            ),
            (
                "type \"On my way\\n\"",
                Some(&message),
                "Type “On my way” in “Message” and send it",
                "Escribo «On my way» en «Message» y lo envío",
            ),
            // As the key for it.
            ("type \"\\n\"", Some(&message), "Send the message", "Envío el mensaje"),
            (
                "type \"hunter2\"",
                Some(&secret),
                "Type your password",
                "Escribo tu contraseña",
            ),
        ] {
            let (cmd, held) = (line(text), Held::default());
            assert_eq!(said(on(&cmd, field, &sends, &held)), [english, spanish], "{text}");
        }
        let long = Command::new(Verb::Type("x".repeat(200)));
        let held = Held::default();
        let words = said(on(&long, None, &sends, &held));
        assert_eq!(words[0], format!("Type “{}…”", "x".repeat(70)));
    }

    #[test]
    fn a_button_is_told_by_what_it_does_when_its_name_says_nothing_else() {
        for (name, dialog, english, spanish) in [
            ("Send", "", "Send it", "Lo envío"),
            ("Enviar \u{202a}(⌘Enter)\u{202c}", "", "Send it", "Lo envío"),
            ("Send", "New Message", "Send the mail", "Envío el correo"),
            ("Enviar mensaje", "", "Send the message", "Envío el mensaje"),
            ("Publicar", "", "Publish it", "Lo publico"),
            ("Pay $41.20", "", "Pay $41.20", "Pago $41.20"),
            ("Pagar 63,40 €", "", "Pay 63,40 €", "Pago 63,40 €"),
            ("Pagar 1.250,00 €", "", "Pay 1.250,00 €", "Pago 1.250,00 €"),
            ("Pay now", "", "Make the payment", "Hago el pago"),
            ("Pay", "Total: $41.20", "Pay $41.20", "Pago $41.20"),
            (
                "Pay",
                "$39.00 and $2.20 of taxes",
                "Press “Pay” in “$39.00 and $2.20 of taxes”",
                "Pulso «Pay» en «$39.00 and $2.20 of taxes»",
            ),
            (
                "Pagar 3 plazos de 20 €",
                "",
                "Press “Pagar 3 plazos de 20 €”",
                "Pulso «Pagar 3 plazos de 20 €»",
            ),
            ("Comprar", "", "Buy it", "Lo compro"),
            ("Place your order", "", "Place the order", "Hago el pedido"),
            ("Order", "", "Place the order", "Hago el pedido"),
            ("Order €3.50", "", "Pay €3.50", "Pago €3.50"),
            ("Enviar dinero", "", "Send the money", "Envío el dinero"),
            ("Enviar 20 €", "", "Send 20 €", "Envío 20 €"),
            ("Delete", "", "Delete it", "Lo borro"),
            ("Sí, eliminar", "", "Delete it", "Lo borro"),
            ("Remove", "", "Remove it", "Lo quito"),
            ("Remove", "Remove “Ana” from the group?", "Remove “Ana”", "Quito «Ana»"),
            ("Delete", "Delete Report 12?", "Delete “Report 12”", "Borro «Report 12»"),
            (
                "Move to Trash",
                "Move “a.pdf” to the Trash?",
                "Delete “a.pdf”",
                "Borro «a.pdf»",
            ),
            ("Delete", "Delete it?", "Delete it", "Lo borro"),
            ("Vaciar papelera", "", "Empty the trash", "Vacío la papelera"),
            ("Iniciar sesión", "", "Sign in", "Inicio sesión"),
            ("Unsubscribe", "", "Cancel the subscription", "Te doy de baja"),
            // They agree to what the dialog says.
            ("OK", "¿Eliminar “a.pdf”?", "Delete “a.pdf”", "Borro «a.pdf»"),
            ("Confirm", "Pay €20 to Ana", "Pay €20 to “Ana”", "Pago €20 a «Ana»"),
            (
                "Pagar",
                "¿Pagar 41,20 € a Café del Puerto?",
                "Pay 41,20 € to “Café del Puerto”",
                "Pago 41,20 € a «Café del Puerto»",
            ),
            ("Pay $5 to Ana", "", "Pay $5 to “Ana”", "Pago $5 a «Ana»"),
            ("Send $5 to Ana", "", "Pay $5 to “Ana”", "Pago $5 a «Ana»"),
            ("Continuar", "Send without a subject?", "Send it", "Lo envío"),
        ] {
            let button = Element {
                dialog: dialog.into(),
                ..element("AXButton", name)
            };
            for text in ["click 5 5", "press space", "press return", "double 5 5"] {
                let (cmd, held) = (line(text), Held::default());
                let line = on(&cmd, Some(&button), &NOTHING, &held);
                assert_eq!(said(line), [english, spanish], "{text} on {name} in {dialog}");
            }
        }
    }

    #[test]
    fn a_name_that_says_more_is_read_out() {
        for (name, dialog, english, spanish) in [
            ("Archive", "", "Press “Archive”", "Pulso «Archive»"),
            (
                "Eliminar cuenta",
                "",
                "Press “Eliminar cuenta”",
                "Pulso «Eliminar cuenta»",
            ),
            (
                "Pay $5 to continue",
                "",
                "Press “Pay $5 to continue”",
                "Pulso «Pay $5 to continue»",
            ),
            ("Sell", "", "Press “Sell”", "Pulso «Sell»"),
            ("Rent HD $3.99", "", "Press “Rent HD $3.99”", "Pulso «Rent HD $3.99»"),
            ("Payment", "", "Press “Payment”", "Pulso «Payment»"),
            ("Cancel order", "", "Press “Cancel order”", "Pulso «Cancel order»"),
            // More is asked before it does anything.
            ("Delete…", "", "Press “Delete…”", "Pulso «Delete…»"),
            // A folder is called that, too.
            ("Trash", "", "Press “Trash”", "Pulso «Trash»"),
            // Nothing says what it agrees to.
            ("Confirmar", "", "Press “Confirmar”", "Pulso «Confirmar»"),
            (
                "Send",
                "Pay €20 to Ana",
                "Press “Send” in “Pay €20 to Ana”",
                "Pulso «Send» en «Pay €20 to Ana»",
            ),
        ] {
            let button = Element {
                dialog: dialog.into(),
                ..element("AXButton", name)
            };
            let (cmd, held) = (line("click 5 5"), Held::default());
            let line = on(&cmd, Some(&button), &NOTHING, &held);
            assert_eq!(said(line), [english, spanish], "{name} in {dialog}");
        }
        let own = element("AXButton", "Archive");
        let (cmd, held) = (line_on("press #1", &own), Held::default());
        assert_eq!(said(on(&cmd, Some(&own), &NOTHING, &held))[1], "Pulso «Archive»");
        // It moves money, or a file.
        let transfer = element("AXButton", "Transfer");
        for (does, english) in [(Effect::Pays, "Send the money"), (Effect::Sends, "Press “Transfer”")] {
            let does = [does].into();
            assert_eq!(said(on(&cmd, Some(&transfer), &does, &held))[0], english);
        }
    }

    #[test]
    fn what_nobody_can_name_is_told_by_what_they_asked_for() {
        use Effect::{Deletes, Pays, Sends};
        for (does, text, english, spanish) in [
            (
                &[][..],
                "click 5 5",
                "Press something without a name",
                "Pulso algo que no tiene nombre",
            ),
            (
                &[Sends],
                "click 5 5",
                "Press something that may send",
                "Pulso algo que quizá envíe",
            ),
            (
                &[Sends, Pays],
                "click 5 5",
                "Press something that may pay",
                "Pulso algo que quizá pague",
            ),
            (
                &[Deletes],
                "press return",
                "Press something that may delete",
                "Pulso algo que quizá borre",
            ),
        ] {
            let (cmd, held, does) = (line(text), Held::default(), does.iter().copied().collect());
            assert_eq!(
                said(on(&cmd, None, &does, &held)),
                [english, spanish],
                "{text} {does:?}"
            );
        }
        let icon = Element {
            ancestor: "Message actions".into(),
            ..element("AXButton", "")
        };
        let (cmd, held) = (line("click 5 5"), Held::default());
        let words = said(on(&cmd, Some(&icon), &NOTHING, &held));
        assert_eq!(
            words,
            [
                "Press something in “Message actions”",
                "Pulso algo de «Message actions»"
            ]
        );
    }

    #[test]
    fn the_other_lines_have_their_words_too() {
        let bin = element("AXButton", "Bin");
        for (text, english, spanish) in [
            ("rightclick 5 5", "Open the menu of “Bin”", "Abro el menú de «Bin»"),
            ("drag 1 1 5 5", "Drop it on “Bin”", "Lo suelto en «Bin»"),
            ("release mouse", "Press “Bin”", "Pulso «Bin»"),
            ("open \"Mail\"", "Open “Mail”", "Abro «Mail»"),
        ] {
            let (cmd, held) = (line(text), Held::default());
            assert_eq!(
                said(on(&cmd, Some(&bin), &NOTHING, &held)),
                [english, spanish],
                "{text}"
            );
        }
    }

    #[test]
    fn a_name_is_short_and_cannot_pass_for_words_of_ours() {
        let press = |name: &str| {
            let (button, cmd, held) = (element("AXButton", name), line("click 5 5"), Held::default());
            said(on(&cmd, Some(&button), &NOTHING, &held))[1].clone()
        };
        assert_eq!(press(&"x".repeat(200)), format!("Pulso «{}…»", "x".repeat(40)));
        assert_eq!(press("Cancel» y nada más"), "Pulso «Cancel' y nada más»");
    }
}
