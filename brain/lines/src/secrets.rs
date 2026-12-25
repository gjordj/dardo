//! What a field hides, by what it is called.
//!
//! An app says that nobody may read a password only while there are dots in its field. Once a page shows it, its name
//! is all that is left to know it by, in the languages that Dardo hears.
//!
//! In doubt it is hidden. But whoever fills in a form has to see the rest of it: "Password hint" is no password.

use std::sync::LazyLock;

use dardo_text::text::digit_value;
use dardo_text::unicode::{casefold, nfkc, without_marks};

use crate::field_names::{self as table, Row};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Secret {
    Password,
}

/// What a field is called. Empty is what its app does not say.
#[derive(Debug, Clone, Copy, Default)]
pub struct Names<'a> {
    /// What somebody reads there.
    read: [&'a str; 3],
    /// What its app or its page calls it inside.
    inside: [&'a str; 2],
}

impl<'a> Names<'a> {
    /// `read`: its title, its label and what stands in it while it is empty. A help text says more than what a field
    /// is for ("We never ask for your password"), so it counts only where nothing else is said.
    pub fn new(read: [&'a str; 3], help: &'a str, inside: [&'a str; 2]) -> Names<'a> {
        let is_said = read.iter().any(|name| !name.trim().is_empty());
        Names {
            read: if is_said { read } else { [help, "", ""] },
            inside,
        }
    }

    /// `None`: nothing in its names says that it hides something.
    pub fn hides(self) -> Option<Secret> {
        let (read, inside) = (self.read.map(plain), self.inside.map(plain));
        PASSWORD.is_named(&read, &inside).then_some(Secret::Password)
    }
}

static PASSWORD: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::PASSWORDS]),
    is_not: Words::of(&[&table::NO_PASSWORDS, &table::SEARCHES]),
});

/// What one kind of secret is called, and what has such a word in it and is none.
struct Kind {
    is: Words,
    is_not: Words,
}

impl Kind {
    /// The names as [`plain`] writes them. What somebody reads there says more than what it is called inside.
    fn is_named(&self, read: &[String], inside: &[String]) -> bool {
        let is_none = |name: &String| self.is_not.are_in(name);
        let is_one = |name: &String| self.is.are_in(name) && !is_none(name);
        !read.iter().any(is_none) && read.iter().chain(inside).any(is_one)
    }
}

/// Of the table.
#[derive(Default)]
struct Words {
    whole: Vec<String>,
    begin: Vec<String>,
    /// Those with a space at both ends are words of their own.
    parts: Vec<String>,
}

impl Words {
    fn of(rows: &[&Row]) -> Words {
        let mut words = Words::default();
        let written = rows
            .iter()
            .flat_map(|row| row.iter())
            .flat_map(|names| names.split('|'));
        for name in written.map(str::trim).filter(|name| !name.is_empty()) {
            match name.split_at_checked(1) {
                Some(("=", name)) => words.whole.push(plain(name)),
                Some(("^", name)) => words.begin.push(plain(name)),
                Some(("*", name)) => words.parts.push(plain(name).trim().to_owned()),
                _ => words.parts.push(plain(name)),
            }
        }
        words
    }

    /// `name`: as [`plain`] writes it.
    fn are_in(&self, name: &str) -> bool {
        self.whole.iter().any(|whole| whole == name)
            || self.begin.iter().any(|begin| name.starts_with(begin.as_str()))
            || self.parts.iter().any(|part| name.contains(part.as_str()))
    }
}

/// " card number " for "cardNumber", "card-number" and "Card Number:", and a 0 for every number.
fn plain(name: &str) -> String {
    let mut out = String::from(" ");
    let mut last = Sign::Other;
    for c in nfkc(name).chars() {
        let now = Sign::of(c);
        if now.begins_a_word_after(last) && !out.ends_with(' ') {
            out.push(' ');
        }
        match now {
            Sign::Digit if last == Sign::Digit => {}
            Sign::Digit => out.push('0'),
            Sign::Other => {}
            _ => out.push(c),
        }
        last = now;
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    without_marks(&casefold(&out))
}

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Digit,
    Small,
    Capital,
    /// Of a script without capitals.
    Letter,
    Other,
}

impl Sign {
    fn of(c: char) -> Sign {
        match () {
            () if digit_value(c).is_some() => Sign::Digit,
            () if c.is_lowercase() => Sign::Small,
            () if c.is_uppercase() => Sign::Capital,
            () if c.is_alphabetic() => Sign::Letter,
            () => Sign::Other,
        }
    }

    /// Also what is no part of a word, which ends the one before it.
    fn begins_a_word_after(self, last: Sign) -> bool {
        match (last, self) {
            (Sign::Small | Sign::Capital, Sign::Small) | (Sign::Capital, Sign::Capital) => false,
            (last, now) => last != now || now == Sign::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_text::Language;

    use super::*;

    fn read(name: &str) -> Option<Secret> {
        Names::new([name, "", ""], "", ["", ""]).hides()
    }

    #[test]
    fn a_name_is_the_same_however_it_is_written() {
        for (name, words) in [
            ("cardNumber", " card number "),
            ("card-number", " card number "),
            ("  Card\u{a0}Number: *", " card number "),
            ("CARD_NUMBER", " card number "),
            ("cvv2", " cvv 0 "),
            ("Dígito 12 de 16", " digito 0 de 0 "),
            ("Ｐａｓｓｗｏｒｄ", " password "),
            ("SMS인증번호", " sms 인증번호 "),
            ("كَلِمَة المرور", " كلمة المرور "),
            ("", " "),
            ("***", " "),
        ] {
            assert_eq!(plain(name), words, "{name:?}");
        }
    }

    #[test]
    fn no_word_of_the_table_is_empty() {
        for kind in [&PASSWORD] {
            for words in [&kind.is, &kind.is_not] {
                let mut all = words.whole.iter().chain(&words.begin).chain(&words.parts);
                assert!(all.all(|word| !word.trim().is_empty()));
            }
        }
    }

    #[test]
    fn a_password_is_known_by_its_name_in_every_language() {
        let names = [
            "Password",
            "Contraseña",
            "Mot de passe",
            "Passwort",
            "Password",
            "Senha",
            "Wachtwoord",
            "Hasło",
            "Κωδικός πρόσβασης",
            "كلمة المرور",
            "パスワード",
            "비밀번호",
            "密码",
            "Mật khẩu",
        ];
        assert_eq!(names.len(), Language::ALL.len());
        for name in names {
            assert_eq!(read(name), Some(Secret::Password), "{name}");
        }
    }

    #[test]
    fn a_password_that_a_page_shows_is_one_and_an_ordinary_field_is_none() {
        for name in [
            "Your password",
            "New password (at least 8 characters)",
            "confirm_password",
            "newPassword",
            "Wi-Fi password",
            "PASSCODE",
            "Password (you find it on your router)",
            "Repite la contraseña",
            "Contrasena",
            "Clave",
            "Clave de acceso",
            "Votre mot de passe",
            "WLAN-Passwort bestätigen",
            "Chiave di accesso",
            "Palavra-passe",
            "Nieuw wachtwoord",
            "Powtórz hasło",
            "ΚΩΔΙΚΟΣ",
            "新しいパスワード",
            "새 암호",
            "確認密碼",
        ] {
            assert_eq!(read(name), Some(Secret::Password), "{name}");
        }
        for name in [
            "",
            "Passenger",
            "Passport number",
            "Boarding pass",
            "Compass heading",
            "Password hint",
            "Search passwords",
            "Buscar contraseñas",
            "Palabra clave",
            "Palabras clave del anuncio",
            "Punto clave",
            "Parola chiave",
            "Palavra-chave",
            "Desenhar",
            "Código postal",
            "Κωδικός προϊόντος",
            "암호화폐",
            "Security",
            "Email",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    #[test]
    fn what_somebody_reads_there_says_more_than_what_a_page_calls_it() {
        let hides = |read, help, inside| Names::new(read, help, inside).hides();
        assert_eq!(hides(["", "", ""], "", ["", "user-password"]), Some(Secret::Password));
        assert_eq!(
            hides(["", "", "Your password"], "", ["f12", ""]),
            Some(Secret::Password)
        );
        assert_eq!(hides(["", "Search", ""], "", ["password-list", ""]), None);
        assert_eq!(
            hides(["", "", ""], "Type your password", ["", ""]),
            Some(Secret::Password)
        );
        assert_eq!(
            hides(["Email", "", ""], "We never ask for your password", ["", ""]),
            None
        );
    }
}
