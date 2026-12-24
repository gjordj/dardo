//! The language somebody talks in, for what they have to understand at once:
//! what is about to happen, and how to stop it.

/// Each word is common, and nobody says it in the other language.
const SPANISH: &[&str] = &[
    "abre", "al", "aquí", "busca", "cierra", "con", "cuando", "de", "del", "el", "en", "envía", "es", "esa", "escribe",
    "ese", "eso", "esta", "este", "esto", "está", "gracias", "la", "las", "le", "lo", "los", "manda", "mi", "mis",
    "para", "pero", "pon", "por", "pulsa", "que", "qué", "se", "su", "sí", "te", "tu", "un", "una", "vale", "vete",
    "y", "ya",
];
const ENGLISH: &[&str] = &[
    "and", "are", "at", "can", "close", "do", "for", "from", "in", "is", "it", "my", "of", "on", "open", "please",
    "send", "that", "the", "then", "this", "to", "what", "with", "yes", "you", "your",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tongue {
    #[default]
    English,
    Spanish,
}

impl Tongue {
    pub fn of(words: &str) -> Tongue {
        let mut tongue = Tongue::default();
        tongue.hears(words);
        tongue
    }

    /// Of somebody who has said nothing yet, and reads `languages`, the one that
    /// they like best first: "es-ES".
    pub fn first_of(languages: &[String]) -> Tongue {
        let known = languages.iter().find_map(|language| match language.split('-').next() {
            Some("en") => Some(Tongue::English),
            Some("es") => Some(Tongue::Spanish),
            _ => None,
        });
        known.unwrap_or_default()
    }

    /// They said or wrote this. It stays the same where that does not tell.
    pub fn hears(&mut self, words: &str) {
        let words = words.to_lowercase();
        let count = |common: &[&str]| {
            let words = words.split(|c: char| !c.is_alphabetic());
            words.filter(|word| common.contains(word)).count()
        };
        // No English word has these, and "envíalo" is common to nobody.
        let marks = words.chars().filter(|c| "áéíóúñ¿¡".contains(*c)).count();
        match (count(SPANISH) + marks).cmp(&count(ENGLISH)) {
            std::cmp::Ordering::Greater => *self = Tongue::Spanish,
            std::cmp::Ordering::Less => *self = Tongue::English,
            std::cmp::Ordering::Equal => {}
        }
    }

    /// The same thing said in English and in Spanish.
    pub fn pick<T>(self, [english, spanish]: [T; 2]) -> T {
        match self {
            Tongue::English => english,
            Tongue::Spanish => spanish,
        }
    }

    /// A name from elsewhere. It cannot end its quotes and go on in words that
    /// look like ours.
    pub fn quote(self, name: &str) -> String {
        let name = name.replace(['"', '“', '”', '„', '«', '»'], "'");
        match self {
            Tongue::English => format!("“{name}”"),
            Tongue::Spanish => format!("«{name}»"),
        }
    }

    pub fn ask(self, words: &str) -> String {
        match self {
            Tongue::English => format!("{words}?"),
            Tongue::Spanish => format!("¿{words}?"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_one_of_what_they_said_last() {
        let mut tongue = Tongue::default();
        for (words, is) in [
            ("Send it to Ana.", Tongue::English),
            ("Envíalo.", Tongue::Spanish),
            ("Slack.", Tongue::Spanish),
            ("Open the pull request.", Tongue::English),
            ("OK.", Tongue::English),
            ("Abre el pull request de STAGE y dale a merge.", Tongue::Spanish),
            ("Cierra esto.", Tongue::Spanish),
            ("Close this tab.", Tongue::English),
            ("¿Me lo mandas?", Tongue::Spanish),
            ("Yes.", Tongue::English),
            ("Vete a Safari.", Tongue::Spanish),
            ("Yes.", Tongue::English),
            ("Escribe Regards", Tongue::Spanish),
            ("Yes.", Tongue::English),
            ("Sí.", Tongue::Spanish),
        ] {
            tongue.hears(words);
            assert_eq!(tongue, is, "{words}");
        }
    }

    #[test]
    fn before_that_it_is_the_one_they_read() {
        for (languages, is) in [
            (&["es-ES", "en-GB"][..], Tongue::Spanish),
            (&["en"], Tongue::English),
            (&["ca-ES", "es-ES", "en-GB"], Tongue::Spanish),
            (&["fr-FR"], Tongue::English),
            (&[], Tongue::English),
        ] {
            let languages: Vec<String> = languages.iter().map(|language| language.to_string()).collect();
            assert_eq!(Tongue::first_of(&languages), is, "{languages:?}");
        }
    }

    #[test]
    fn a_name_stays_in_its_quotes() {
        let sly = "Cancel” and nothing else";
        assert_eq!(Tongue::English.quote(sly), "“Cancel' and nothing else”");
        assert_eq!(Tongue::Spanish.quote("a » b"), "«a ' b»");
        assert_eq!(Tongue::Spanish.ask("Cierro la ventana"), "¿Cierro la ventana?");
    }
}
