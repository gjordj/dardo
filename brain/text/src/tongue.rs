//! The language somebody talks in, for what they have to understand at once:
//! what is about to happen, and how to stop it.

use dardo_language::{Texts, Written, texts};

use crate::Language;
use crate::answers::{IN_TRADITIONAL_CHINESE, ToSay, to_say};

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

/// As it is written in Taiwan and in Hong Kong.
const TRADITIONAL_CHINESE: &str = "zh-Hant";

/// What they speak, as far as their computer and their words tell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Speaks {
    /// Nobody knows it yet. They are told in English.
    #[default]
    Unknown,
    English,
    Spanish,
    /// Spanish is none of the languages of their computer. What they said was written
    /// down wrong when it looks like it, or has a name in it: "Search Las Vegas hotels."
    OnlyEnglish,
    OnlySpanish,
    /// Of theirs that Dardo hears another one comes first. What they can say to it they are
    /// told in this one.
    Other(Language),
    /// The same, and Dardo hears none of theirs.
    Neither,
}

/// What somebody is told things in. Their words change it only between English and Spanish:
/// Dardo tells no others apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tongue {
    speaks: Speaks,
    /// How their computer has these two, where that is another way: "en-GB", "es-MX".
    english: Option<Written>,
    spanish: Option<Written>,
    /// They like another language best, and are told all in it, whatever they say.
    own: Option<Written>,
    /// They chose to read this English, and speak what comes first on their computer: only what
    /// they can say is in that.
    read: Option<Written>,
}

impl Tongue {
    pub const UNKNOWN: Tongue = Tongue::plain(Speaks::Unknown);
    pub const ENGLISH: Tongue = Tongue::plain(Speaks::English);
    pub const SPANISH: Tongue = Tongue::plain(Speaks::Spanish);
    pub const ONLY_ENGLISH: Tongue = Tongue::plain(Speaks::OnlyEnglish);
    pub const ONLY_SPANISH: Tongue = Tongue::plain(Speaks::OnlySpanish);
    pub const NEITHER: Tongue = Tongue::plain(Speaks::Neither);

    const fn plain(speaks: Speaks) -> Tongue {
        Tongue {
            speaks,
            english: None,
            spanish: None,
            own: None,
            read: None,
        }
    }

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
            return Tongue::UNKNOWN;
        }
        let count = |common: &[&str]| said.iter().filter(|word| common.contains(word)).count();
        // No English word has these, and "envíalo" is common to nobody.
        let marks = words.chars().filter(|c| "áéíóúñ¿¡".contains(*c)).count();
        match (count(SPANISH) + marks).cmp(&count(ENGLISH)) {
            std::cmp::Ordering::Greater => Tongue::SPANISH,
            std::cmp::Ordering::Less => Tongue::ENGLISH,
            std::cmp::Ordering::Equal => Tongue::UNKNOWN,
        }
    }

    /// Of somebody who has said nothing yet, and whose computer is in `languages`, the one
    /// that they like best first: "es-ES", "en_US.UTF-8". What they say can change it only when
    /// English and Spanish are both there. Empty: nobody knows.
    pub fn first_of(languages: &[String]) -> Tongue {
        let at = |one: Language| languages.iter().position(|code| Language::of(code) == Some(one));
        let is_ours = |language: &Language| matches!(language, Language::English | Language::Spanish);
        let other = Language::first_of(languages, &Language::ALL).filter(|first| !is_ours(first));
        let speaks = match (other, at(Language::English), at(Language::Spanish)) {
            _ if languages.is_empty() => Speaks::Unknown,
            (Some(other), ..) => Speaks::Other(other),
            (None, Some(english), Some(spanish)) if spanish < english => Speaks::Spanish,
            (None, Some(_), Some(_)) => Speaks::English,
            (None, None, Some(_)) => Speaks::OnlySpanish,
            (None, Some(0), None) => Speaks::OnlyEnglish,
            (None, _, None) => Speaks::Neither,
        };
        let theirs = |one: Language| {
            let written = Written::of(&languages[at(one)?])?;
            (written.code() != one.code()).then_some(written)
        };
        let first = languages.iter().find_map(|code| Written::of(code));
        let own = match speaks {
            Speaks::Other(_) | Speaks::Neither => first,
            // Their words tell which of the two it is.
            _ => first.filter(|first| !Language::of(first.code()).as_ref().is_some_and(is_ours)),
        };
        Tongue {
            speaks,
            english: theirs(Language::English),
            spanish: theirs(Language::Spanish),
            own,
            read: None,
        }
    }

    /// Of somebody who has said nothing yet. `read`: the language that they chose for all that
    /// Dardo shows, if they did. `languages`: those of their computer, the one that they like best
    /// first.
    pub fn reading(read: Option<&str>, languages: &[String]) -> Tongue {
        let theirs = Tongue::first_of(languages);
        let Some(read) = read else {
            return theirs;
        };
        match theirs.speaks {
            // Many read English windows, and that does not say that they speak it. Of any other
            // one it does: who chooses Spanish on a German computer says "sí".
            Speaks::Other(_) | Speaks::Neither if Language::of(read) == Some(Language::English) => Tongue {
                read: Written::of(read),
                ..theirs
            },
            _ => Tongue::first_of(&[&[read.to_owned()][..], languages].concat()),
        }
    }

    /// The same of whoever chose the language that they speak, such as "pt". Their computer may
    /// know how it is written where they live: "pt-PT".
    pub fn chosen(language: &str, languages: &[String]) -> Tongue {
        let theirs = languages.iter().find(|code| {
            let rest = code.strip_prefix(language);
            rest.is_some_and(|rest| rest.starts_with(['-', '_']))
        });
        Tongue::first_of(&[theirs.cloned().unwrap_or_else(|| language.to_owned())])
    }

    /// The same for whoever types. Nobody wrote their words down wrong, so these can still
    /// change it between the two that Dardo tells apart.
    pub fn typed(self) -> Tongue {
        let speaks = match self.speaks {
            Speaks::OnlyEnglish => Speaks::English,
            Speaks::OnlySpanish => Speaks::Spanish,
            speaks => speaks,
        };
        Tongue { speaks, ..self }
    }

    /// The same where nobody can write down their own language, so they have to say words of
    /// another one.
    pub fn unheard(self) -> Tongue {
        let speaks = match self.speaks {
            Speaks::Other(_) => Speaks::Neither,
            speaks => speaks,
        };
        Tongue { speaks, ..self }
    }

    /// The same for one question: what they had said before they chose this does not change it.
    /// Whether they may speak the other one it does not tell any more.
    pub fn whatever_they_said(self) -> Tongue {
        let speaks = match self.speaks {
            Speaks::Unknown | Speaks::English => Speaks::OnlyEnglish,
            Speaks::Spanish => Speaks::OnlySpanish,
            speaks => speaks,
        };
        Tongue { speaks, ..self }
    }

    /// For what stands beside a text that somebody else has written, in this language: all in
    /// that one. `None`: nobody says.
    pub fn beside(self, language: Option<&str>) -> Tongue {
        match language {
            Some(code) if code != self.texts().writing.code => Tongue::first_of(&[code.to_owned()]),
            // They read that one, and may speak another: what they can say stays in theirs.
            _ => self,
        }
    }

    /// They said or wrote this. It stays the same where that does not tell.
    pub fn hears(&mut self, words: &str) {
        *self = self.then(Tongue::of(words));
    }

    /// `last`: what their last words told.
    pub fn then(self, last: Tongue) -> Tongue {
        let speaks = match (self.speaks, last.speaks) {
            (speaks @ (Speaks::OnlyEnglish | Speaks::OnlySpanish | Speaks::Other(_) | Speaks::Neither), _) => speaks,
            (speaks, Speaks::Unknown | Speaks::Other(_) | Speaks::Neither) => speaks,
            (_, Speaks::English | Speaks::OnlyEnglish) => Speaks::English,
            (_, Speaks::Spanish | Speaks::OnlySpanish) => Speaks::Spanish,
        };
        Tongue { speaks, ..self }
    }

    /// Who speaks Spanish laughs with "ja", and that is a yes in other languages.
    pub fn may_be_spanish(self) -> bool {
        !matches!(self.speaks, Speaks::OnlyEnglish | Speaks::Other(_) | Speaks::Neither)
    }

    /// Another one than English and Spanish, and Dardo hears it.
    pub fn other(self) -> Option<Language> {
        match self.speaks {
            Speaks::Other(language) => Some(language),
            _ => None,
        }
    }

    /// What they speak, for a model that has read nothing of theirs yet. `None`:
    /// these words may be in another language, or nobody knows it.
    pub fn of_the_first(self, words: &str) -> Option<&'static str> {
        let named = |tongue: Tongue| match tongue.speaks {
            Speaks::Unknown | Speaks::Other(_) | Speaks::Neither => None,
            Speaks::English | Speaks::OnlyEnglish => Some("English"),
            Speaks::Spanish | Speaks::OnlySpanish => Some("Spanish"),
        };
        let said = named(Tongue::of(words));
        named(self).filter(|known| said.is_none_or(|said| said == *known))
    }

    /// All that Dardo tells them.
    pub fn texts(self) -> &'static Texts {
        let written = || match self.speaks {
            Speaks::Spanish | Speaks::OnlySpanish => self.spanish.or_else(|| Written::of(Language::Spanish.code())),
            _ => self.english,
        };
        texts(self.read.or(self.own).or_else(written))
    }

    /// What they are told to say is in this one. `None`: nobody knows theirs, or Dardo hears none
    /// of them.
    pub fn speaks(self) -> Option<Language> {
        match self.speaks {
            Speaks::Other(language) => Some(language),
            Speaks::Spanish | Speaks::OnlySpanish => Some(Language::Spanish),
            Speaks::English | Speaks::OnlyEnglish => Some(Language::English),
            Speaks::Neither | Speaks::Unknown => None,
        }
    }

    /// What they can say to it, in words of theirs.
    pub fn to_say(self) -> &'static ToSay {
        let is_traditional = self.own.is_some_and(|own| own.code() == TRADITIONAL_CHINESE);
        match self.speaks() {
            Some(Language::Chinese) if is_traditional => &IN_TRADITIONAL_CHINESE,
            // Who speaks none of those has to say words of another one than theirs.
            language => to_say(language.unwrap_or(Language::English)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(languages: &[&str]) -> Vec<String> {
        languages.iter().map(|language| language.to_string()).collect()
    }

    /// Of somebody whose computer is in these languages, the one they like best first.
    fn of_a_computer_in(languages: &[&str]) -> Tongue {
        Tongue::first_of(&codes(languages))
    }

    /// The code of the texts that they read.
    fn told(tongue: Tongue) -> &'static str {
        tongue.texts().writing.code
    }

    /// Who reads `languages`, and what they are told in after each of these.
    fn hears_one_by_one(languages: &[&str], said: &[(&str, &str)]) {
        let mut tongue = of_a_computer_in(languages);
        for (words, code) in said {
            tongue.hears(words);
            assert_eq!(told(tongue), *code, "{languages:?}: {words}");
        }
    }

    const ENGLISH: &str = "en";
    const SPANISH: &str = "es";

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
        for languages in [&["en-US", "es-ES"][..], &["es-ES", "en-US"], &[]] {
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

    /// Whatever they say, for nobody tells any other from English and Spanish by their words.
    #[test]
    fn who_likes_one_of_all_the_others_best_is_told_all_in_it() {
        for language in Written::all() {
            let code = language.code();
            assert_eq!(told(of_a_computer_in(&[code])), code);
            if matches!(Language::of(code), Some(Language::English | Language::Spanish)) {
                continue;
            }
            let said = [("Open the mail.", code), ("Abre el correo.", code), ("Sí.", code)];
            for others in [
                &[][..],
                &["en-US"],
                &["es-ES"],
                &["en-US", "es-ES"],
                &["es-ES", "en-US"],
            ] {
                hears_one_by_one(&[&[code][..], others].concat(), &said);
            }
        }
    }

    /// As it is written where they live.
    #[test]
    fn both_are_those_of_their_computer() {
        let mut tongue = of_a_computer_in(&["en-GB", "es-MX"]);
        for (words, code) in [("", "en-GB"), ("Abre el correo.", "es-MX"), ("Open the mail.", "en-GB")] {
            tongue.hears(words);
            assert_eq!(told(tongue), Written::of(code).unwrap().code(), "{words}");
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
            let first = told(of_a_computer_in(languages));
            assert!(!first.starts_with(SPANISH));
            hears_one_by_one(
                languages,
                &[
                    ("Sí.", first),
                    ("Abre Safari.", first),
                    ("Search Las Vegas hotels", first),
                    ("Play La Casa de Papel", first),
                    ("Ouvre la fenêtre de Safari", first),
                ],
            );
        }
    }

    #[test]
    fn who_has_no_english_is_always_told_it_in_spanish() {
        hears_one_by_one(
            &["es-ES"],
            &[("", SPANISH), ("Open Notes.", SPANISH), ("Send it.", SPANISH)],
        );
    }

    /// What they can say to it, they read in words of theirs.
    #[test]
    fn who_speaks_another_that_it_hears_is_told_the_words_of_that_one() {
        for (languages, pays) in [
            (&["fr-FR"][..], "oui, effectue le paiement"),
            (&["pt-BR", "en-US"], "sim, confirma o pagamento"),
            (&["sv-SE", "de-DE"], "ja, bezahlen"),
            // Dardo does not hear the first one, and hears English.
            (&["sv-SE", "en-US"], "yes, pay"),
            (&["en-US", "fr-FR"], "yes, pay"),
            (&["sv-SE"], "yes, pay"),
            // They have learned the others. What they say has words of ours in it all the same.
            (&["fr-FR", "en-US", "es-ES"], "oui, effectue le paiement"),
            (&["sv-SE", "fr-FR", "en-US", "es-ES"], "oui, effectue le paiement"),
            (&["fr-FR", "es-ES", "en-US"], "oui, effectue le paiement"),
            (&["fr-FR", "es-ES"], "oui, effectue le paiement"),
            (&["sv-SE", "es-ES"], "sí, paga"),
            (&[], "yes, pay"),
        ] {
            let mut tongue = of_a_computer_in(languages);
            tongue.hears("Ouvre la fenêtre de Safari");
            if !languages.is_empty() {
                assert_eq!(tongue.to_say().pays, pays, "{languages:?}");
            }
        }
    }

    #[test]
    fn who_reads_the_other_signs_of_chinese_is_told_the_words_in_them() {
        let pays = |code: &str| of_a_computer_in(&[code]).to_say().pays;
        assert_eq!(pays("zh-Hans-CN"), "好的，确认付款");
        // Without texts in it they read those of another language, and these words as before.
        if Written::of("zh-Hant-TW").is_some() {
            assert_eq!([pays("zh-Hant-TW"), pays("zh-HK")], ["好的，確認付款"; 2]);
        }
    }

    /// Their speech model has never learned it.
    #[test]
    fn who_cannot_be_heard_says_words_of_ours_and_reads_the_same() {
        let french = of_a_computer_in(&["fr-FR", "en-US"]);
        assert_eq!(french.other(), Some(Language::French));
        let unheard = french.unheard();
        assert_eq!((unheard.to_say().pays, unheard.other()), ("yes, pay", None));
        assert_eq!(told(unheard), told(french));
        assert_eq!(Tongue::SPANISH.unheard(), Tongue::SPANISH);
    }

    #[test]
    fn what_they_type_is_what_they_mean() {
        let of = |languages, typed: &str| {
            let mut tongue = of_a_computer_in(languages).typed();
            tongue.hears(typed);
            tongue
        };
        assert_eq!(of(&["en-US"], "abre la carpeta de fotos"), Tongue::SPANISH);
        assert_eq!(of(&["es-ES"], "open the folder"), Tongue::ENGLISH);
        assert_eq!(of(&["es-ES"], "Safari"), Tongue::SPANISH);
        // Half of the words of a Frenchman are Spanish ones.
        let french = of(&["fr-FR"], "ouvre la fenêtre de Safari");
        assert_eq!(french, of_a_computer_in(&["fr-FR"]));
        assert_eq!(of(&["sv-SE"], "la de el"), of_a_computer_in(&["sv-SE"]));
        // Nobody has set more than that on many a computer in Barcelona.
        let catalan = |typed| told(of(&["ca_ES.UTF-8"], typed));
        assert_eq!(
            catalan("abre la carpeta de fotos"),
            Written::of("ca-ES").unwrap().code()
        );
        assert_eq!(catalan("open the folder"), ENGLISH);
    }

    #[test]
    fn before_they_say_anything_it_is_the_one_they_like_best() {
        for (languages, code) in [
            (&["es-ES", "en-GB"][..], SPANISH),
            (&["en-US", "es-US"], ENGLISH),
            (&["es-ES", "ca-ES", "en-GB"], SPANISH),
            (&["gl_ES.UTF-8", "en_US.UTF-8", "es_ES.UTF-8"], SPANISH),
            (&["en-US", "eu-ES"], ENGLISH),
            // Nobody has written the first of theirs.
            (&["tlh-US", "es-ES", "en-GB"], SPANISH),
            (&[], ENGLISH),
        ] {
            assert_eq!(told(of_a_computer_in(languages)), code, "{languages:?}");
        }
    }

    #[test]
    fn who_chose_the_language_that_they_speak_is_told_all_in_it() {
        let chosen = |one, languages: &[&str]| Tongue::chosen(one, &codes(languages));
        assert_eq!(chosen("es", &["en-US"]), Tongue::ONLY_SPANISH);
        assert_eq!(chosen("en", &["fr-FR", "es-ES"]), Tongue::ONLY_ENGLISH);
        // It says no more than the computer does.
        for (one, code) in [("pt", "pt-PT"), ("en", "en-GB"), ("zh", "zh-Hant-TW"), ("es", "es-MX")] {
            assert_eq!(chosen(one, &["fr-FR", code]), of_a_computer_in(&[code]), "{code}");
        }
        assert_eq!(chosen("fr", &["en-US"]), of_a_computer_in(&["fr"]));
        assert_eq!(chosen("fr-CA", &["fr-FR"]), of_a_computer_in(&["fr-CA"]));
    }

    /// English windows on the computer of somebody who speaks German.
    #[test]
    fn who_reads_english_and_speaks_another_is_told_what_to_say_in_that_one() {
        for (languages, read, other, pays) in [
            (&["de-DE", "en-DE"][..], "en", Some("de"), "ja, bezahlen"),
            (&["de-DE", "en-DE"], "en-GB", Some("de"), "ja, bezahlen"),
            (
                &["fr-FR", "en-US", "es-ES"],
                "en",
                Some("fr"),
                "oui, effectue le paiement",
            ),
            // In the signs that they read at home.
            (&["zh-Hant-TW", "en-TW"], "en", Some("zh"), "好的，確認付款"),
            // Dardo does not hear it.
            (&["hi-IN", "en-IN"], "en", None, "yes, pay"),
        ] {
            let mut tongue = Tongue::reading(Some(read), &codes(languages));
            for words in ["", "Öffne den Kalender.", "Abre el correo.", "Open the mail."] {
                assert_eq!(tongue.of_the_first(words), None, "{languages:?}: {words}");
                tongue.hears(words);
                assert_eq!(told(tongue), read, "{languages:?}: {words}");
            }
            let speaks = tongue.other().map(Language::code);
            assert_eq!((speaks, tongue.to_say().pays), (other, pays), "{languages:?}");
            assert_eq!([tongue.typed(), tongue.unheard()].map(told), [read; 2], "{languages:?}");
            assert_eq!(tongue.unheard().to_say().pays, "yes, pay", "{languages:?}");
            assert_eq!(Tongue::reading(None, &codes(languages)), of_a_computer_in(languages));
        }
    }

    /// Also what they can say: nobody knows then that they speak another one than they read.
    #[test]
    fn who_chose_any_other_to_read_is_told_all_in_it_as_if_it_came_first() {
        let reading = |read: &str, languages: &[&str]| Tongue::reading(Some(read), &codes(languages));
        for (theirs, read, told_in) in [
            (&["en-US"][..], "es", [SPANISH, ENGLISH, SPANISH, ENGLISH]),
            (&["es-ES"], "en", [ENGLISH, ENGLISH, SPANISH, ENGLISH]),
            (&["en-US"], "fr", ["fr"; 4]),
            // Spanish on a computer in another one, which Dardo hears or does not.
            (&["de-DE"], "es", [SPANISH; 4]),
            (&["fr-FR", "en-US"], "es", [SPANISH, ENGLISH, SPANISH, ENGLISH]),
            (&["sv-SE"], "es", [SPANISH; 4]),
        ] {
            let mut tongue = reading(read, theirs);
            let said = ["", "Open the mail.", "Abre el correo.", "Send it."];
            for (words, code) in said.into_iter().zip(told_in) {
                tongue.hears(words);
                let says = of_a_computer_in(&[code]).to_say().pays;
                assert_eq!(
                    (told(tongue), tongue.to_say().pays),
                    (code, says),
                    "{theirs:?}, {read}: {words}"
                );
            }
            assert_eq!(Tongue::reading(None, &codes(theirs)), of_a_computer_in(theirs));
        }
        assert_eq!(reading("fr", &["en-US"]).other(), Some(Language::French));
        assert_eq!(reading("es", &[]), of_a_computer_in(&["es"]));
        assert_eq!(Tongue::reading(None, &[]), Tongue::UNKNOWN);
    }

    #[test]
    fn what_they_had_said_before_they_chose_it_does_not_change_it() {
        let french = of_a_computer_in(&["fr-FR"]);
        for (chosen, code) in [
            (Tongue::SPANISH, SPANISH),
            (Tongue::ENGLISH, ENGLISH),
            (Tongue::UNKNOWN, ENGLISH),
            (french, "fr"),
        ] {
            for before in [Tongue::ENGLISH, Tongue::SPANISH, Tongue::UNKNOWN] {
                let tongue = chosen.whatever_they_said().then(before);
                assert_eq!(told(tongue), code, "{chosen:?} after {before:?}");
                assert_eq!(tongue.to_say().pays, chosen.to_say().pays);
            }
        }
    }

    /// The question of another program, or one from before their last words.
    #[test]
    fn what_stands_beside_a_text_is_all_in_the_language_of_that() {
        let german = Tongue::reading(Some("en"), &codes(&["de-DE", "en-DE"]));
        let unheard = of_a_computer_in(&["fr-FR"]).unheard();
        for (theirs, code, told_in, pays) in [
            (Tongue::SPANISH, Some("es"), "es", "sí, paga"),
            (Tongue::SPANISH, Some("en"), "en", "yes, pay"),
            (Tongue::ENGLISH, Some("es"), "es", "sí, paga"),
            // They read English, and say it in German.
            (german, Some("en"), "en", "ja, bezahlen"),
            (german, Some("es"), "es", "sí, paga"),
            // Nobody could write down what they say in French.
            (unheard, Some("fr"), "fr", "yes, pay"),
            (Tongue::SPANISH, Some("es-MX"), "es-419", "sí, paga"),
            (Tongue::ENGLISH, Some("zh-Hant"), "zh-Hant", "好的，確認付款"),
            (german, None, "en", "ja, bezahlen"),
            (Tongue::SPANISH, None, "es", "sí, paga"),
            // Nobody has written it.
            (Tongue::SPANISH, Some("tlh"), "en", "yes, pay"),
        ] {
            let beside = theirs.beside(code);
            assert_eq!(
                (told(beside), beside.to_say().pays),
                (told_in, pays),
                "{theirs:?}, {code:?}"
            );
        }
    }

    #[test]
    fn a_model_is_told_what_they_speak_unless_their_first_words_may_be_in_another_language() {
        let (english, spanish) = (of_a_computer_in(&["en-US"]), of_a_computer_in(&["es-ES"]));
        for (words, in_english, in_spanish) in [
            ("Safari.", Some("English"), Some("Spanish")),
            ("Visual Studio Code", Some("English"), Some("Spanish")),
            ("Sí.", Some("English"), Some("Spanish")),
            ("Open the settings.", Some("English"), None),
            ("Abre Safari.", None, Some("Spanish")),
            ("Search Las Vegas hotels.", None, Some("Spanish")),
        ] {
            let told = (english.of_the_first(words), spanish.of_the_first(words));
            assert_eq!(told, (in_english, in_spanish), "{words}");
        }
        let mut both = of_a_computer_in(&["en-US", "es-US"]);
        both.hears("Abre el correo.");
        assert_eq!(both.of_the_first("Slack."), Some("Spanish"));
        for nobody_knows in [&["fr-FR", "en-US"][..], &["pt-BR"], &[]] {
            assert_eq!(of_a_computer_in(nobody_knows).of_the_first("Open Safari."), None);
        }
    }
}
