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

/// What somebody is told things in: Dardo has words in two languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tongue {
    /// Nobody knows it yet. They are told in English.
    #[default]
    Unknown,
    English,
    Spanish,
    /// Spanish is none of the languages of their computer. What they said was written
    /// down wrong when it looks like it, or has a name in it: "Search Las Vegas hotels."
    OnlyEnglish,
    OnlySpanish,
    /// Another one comes first on their computer, and Spanish is not there. They are
    /// told in English, and nobody knows what they speak.
    Neither,
}

impl Tongue {
    /// Of these words, when they tell it.
    pub fn of(words: &str) -> Tongue {
        let words = words.to_lowercase();
        let said: Vec<&str> = words
            .split(|c: char| !c.is_alphabetic())
            .filter(|word| !word.is_empty())
            .collect();
        // A cough is written down as "Sí." or as "Yes."
        if let [alone] = said[..]
            && alone.chars().count() < 5
        {
            return Tongue::Unknown;
        }
        let count = |common: &[&str]| said.iter().filter(|word| common.contains(word)).count();
        // No English word has these, and "envíalo" is common to nobody.
        let marks = words.chars().filter(|c| "áéíóúñ¿¡".contains(*c)).count();
        match (count(SPANISH) + marks).cmp(&count(ENGLISH)) {
            std::cmp::Ordering::Greater => Tongue::Spanish,
            std::cmp::Ordering::Less => Tongue::English,
            std::cmp::Ordering::Equal => Tongue::Unknown,
        }
    }

    /// Of somebody who has said nothing yet, and whose computer is in `languages`,
    /// the one that they like best first: "es-ES", "en_US.UTF-8". What they say can
    /// change it only when both are there. Empty: nobody knows.
    pub fn first_of(languages: &[String]) -> Tongue {
        let at = |code: &str| {
            let is_it = |language: &String| language.split(['-', '_', '.']).next() == Some(code);
            languages.iter().position(is_it)
        };
        match (at("en"), at("es")) {
            (Some(english), Some(spanish)) if spanish < english => Tongue::Spanish,
            (Some(_), Some(_)) => Tongue::English,
            (None, Some(_)) => Tongue::OnlySpanish,
            (Some(0), None) => Tongue::OnlyEnglish,
            (_, None) if languages.is_empty() => Tongue::Unknown,
            (_, None) => Tongue::Neither,
        }
    }

    /// They said or wrote this. It stays the same where that does not tell.
    pub fn hears(&mut self, words: &str) {
        *self = self.then(Tongue::of(words));
    }

    /// `last`: what their last words told.
    pub fn then(self, last: Tongue) -> Tongue {
        match (self, last) {
            (Tongue::OnlyEnglish | Tongue::OnlySpanish | Tongue::Neither, _) => self,
            (_, Tongue::Unknown | Tongue::Neither) => self,
            (_, Tongue::English | Tongue::OnlyEnglish) => Tongue::English,
            (_, Tongue::Spanish | Tongue::OnlySpanish) => Tongue::Spanish,
        }
    }

    /// What they speak, for a model that reads only "Safari.": a name alone is of
    /// any language. `None`: these words tell it, or nobody knows it.
    pub fn of_a_name(self, words: &str) -> Option<&'static str> {
        let mut all = words.split_whitespace();
        let is_a_name = all.clone().nth(1).is_none() || all.all(|word| !word.starts_with(char::is_lowercase));
        let is_known = !matches!(self, Tongue::Unknown | Tongue::Neither);
        let tells = Tongue::of(words) != Tongue::Unknown;
        (is_a_name && is_known && !tells).then(|| self.pick(["English", "Spanish"]))
    }

    /// The same thing said in English and in Spanish.
    pub fn pick<T>(self, [english, spanish]: [T; 2]) -> T {
        match self {
            Tongue::Spanish | Tongue::OnlySpanish => spanish,
            _ => english,
        }
    }

    /// A name from elsewhere. It cannot end its quotes and go on in words that
    /// look like ours.
    pub fn quote(self, name: &str) -> String {
        let name = name.replace(['"', '“', '”', '„', '«', '»'], "'");
        self.pick([format!("“{name}”"), format!("«{name}»")])
    }

    pub fn ask(self, words: &str) -> String {
        self.pick([format!("{words}?"), format!("¿{words}?")])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of somebody whose computer is in these languages, the one they like best first.
    fn of_a_computer_in(languages: &[&str]) -> Tongue {
        let languages: Vec<String> = languages.iter().map(|language| language.to_string()).collect();
        Tongue::first_of(&languages)
    }

    /// Who reads `languages`, and what they are told in after each of these.
    fn hears_one_by_one(languages: &[&str], said: &[(&str, &str)]) {
        let mut tongue = of_a_computer_in(languages);
        for (words, told) in said {
            tongue.hears(words);
            assert_eq!(
                tongue.pick(["in English", "en español"]),
                *told,
                "{languages:?}: {words}"
            );
        }
    }

    const ENGLISH: &str = "in English";
    const SPANISH: &str = "en español";

    #[test]
    fn it_is_the_one_of_what_they_said_last() {
        let said = [
            ("Send it to Ana.", ENGLISH),
            ("Envíalo.", SPANISH),
            ("Slack.", SPANISH),
            ("Open the pull request.", ENGLISH),
            ("OK.", ENGLISH),
            ("Abre el pull request de STAGE y dale a merge.", SPANISH),
            ("Cierra esto.", SPANISH),
            ("Close this tab.", ENGLISH),
            ("¿Me lo mandas?", SPANISH),
            ("Yes, please.", ENGLISH),
            ("Vete a Safari.", SPANISH),
            ("Escribe Regards", SPANISH),
        ];
        for languages in [&["en-US", "es-US"][..], &["es-ES", "en-GB"], &[]] {
            hears_one_by_one(languages, &said);
        }
    }

    /// A cough comes out as one.
    #[test]
    fn a_short_word_alone_does_not_change_it() {
        for noise in ["Sí.", "¿Qué?", "Y.", "Ya.", "Yes.", "It.", "...", ""] {
            hears_one_by_one(&["en", "es"], &[("Open the mail.", ENGLISH), (noise, ENGLISH)]);
            hears_one_by_one(&["en", "es"], &[("Abre el correo.", SPANISH), (noise, SPANISH)]);
        }
    }

    /// What they said was written down wrong, or has a name in it.
    #[test]
    fn who_has_no_spanish_is_never_told_anything_in_it() {
        for languages in [
            &["en-US"][..],
            &["en-GB", "fr-FR"],
            &["en_US.UTF-8"],
            &["fr-FR"],
            &["pt-BR", "en-US"],
        ] {
            assert_eq!(of_a_computer_in(languages).pick([ENGLISH, SPANISH]), ENGLISH);
            hears_one_by_one(
                languages,
                &[
                    ("Sí.", ENGLISH),
                    ("Abre Safari.", ENGLISH),
                    ("Search Las Vegas hotels", ENGLISH),
                    ("Play La Casa de Papel", ENGLISH),
                    ("Ouvre la fenêtre de Safari", ENGLISH),
                ],
            );
        }
    }

    #[test]
    fn who_has_no_english_is_always_told_it_in_spanish() {
        hears_one_by_one(
            &["es-MX"],
            &[("", SPANISH), ("Open Notes.", SPANISH), ("Send it.", SPANISH)],
        );
    }

    #[test]
    fn before_they_say_anything_it_is_the_one_they_like_best() {
        for (languages, told) in [
            (&["es-ES", "en-GB"][..], SPANISH),
            (&["en-US", "es-US"], ENGLISH),
            (&["ca-ES", "es-ES", "en-GB"], SPANISH),
            (&[], ENGLISH),
        ] {
            assert_eq!(
                of_a_computer_in(languages).pick([ENGLISH, SPANISH]),
                told,
                "{languages:?}"
            );
        }
    }

    #[test]
    fn a_model_is_told_what_they_speak_only_with_a_name_alone() {
        let (english, spanish) = (of_a_computer_in(&["en-US"]), of_a_computer_in(&["es-ES"]));
        for name in ["Safari.", "Hacker News.", "Visual Studio Code", "scroll", "Sí."] {
            assert_eq!(english.of_a_name(name), Some("English"), "{name}");
            assert_eq!(spanish.of_a_name(name), Some("Spanish"), "{name}");
        }
        for clear in [
            "Open Safari.",
            "Click the first link.",
            "Abre Safari.",
            "Envíalo.",
            "Scroll down a bit.",
        ] {
            assert_eq!(
                (english.of_a_name(clear), spanish.of_a_name(clear)),
                (None, None),
                "{clear}"
            );
        }
        let mut both = of_a_computer_in(&["en-US", "es-US"]);
        both.hears("Abre el correo.");
        assert_eq!(both.of_a_name("Slack."), Some("Spanish"));
        for nobody_knows in [&["fr-FR", "en-US"][..], &["pt-BR"], &[]] {
            assert_eq!(of_a_computer_in(nobody_knows).of_a_name("Safari."), None);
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
