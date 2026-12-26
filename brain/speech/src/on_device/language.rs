//! Which languages the user may be speaking, for a model that hears better
//! when it is told, and for the words that they are told themselves.

use dardo_kernel::Config;
use dardo_kernel::config::Env;
use dardo_kernel::shared::Shared;
use dardo_text::Language;
use dardo_text::tongue::Tongue;

use super::catalog::SpeechModel;

/// What the user may be speaking. Only what the model knows.
pub(super) struct Spoken {
    model: &'static SpeechModel,
    /// The one in the settings, else those of this computer, in the user's own
    /// order. Empty: it has to find out by itself.
    theirs: Vec<&'static str>,
    /// What they are told things in. `None`: the one in the settings is the only one.
    told_in: Option<Shared<Tongue>>,
}

impl Spoken {
    pub fn new(model: &'static SpeechModel, config: &Config) -> Spoken {
        let set = chosen(&config.stt_language, &config.env).map(str::to_owned);
        match known(model, set).first() {
            Some(&one) => Spoken::only(model, vec![one]),
            None => Spoken {
                told_in: Some(config.tongue.clone()),
                ..Spoken::only(model, known(model, of_this_computer()))
            },
        }
    }

    pub fn only(model: &'static SpeechModel, theirs: Vec<&'static str>) -> Spoken {
        Spoken {
            model,
            theirs,
            told_in: None,
        }
    }

    /// Whoever chose Spanish on a German computer is told to say "sí, paga". They can choose at any
    /// time, and what they say next is heard in that one, too.
    pub fn now(&self) -> Vec<&'static str> {
        let told_in = self.told_in.as_ref().and_then(|tongue| tongue.lock().speaks());
        let tags = told_in.map(|language| language.code().to_owned());
        let mut languages = self.theirs.clone();
        languages.extend(known(self.model, tags).iter().filter(|one| !self.theirs.contains(one)));
        languages
    }
}

/// What the user is told things in, where no app asks their computer for it.
pub fn tongue_of(config: &Config) -> Tongue {
    let chosen = chosen(&config.stt_language, &config.env);
    let languages: Vec<String> = of_this_computer().collect();
    match chosen.into_iter().find(|one| !one.is_empty()) {
        Some(one) => Tongue::chosen(one, &languages),
        None => Tongue::first_of(&languages),
    }
}

/// What they chose for Dardo to hear. The first one counts, and an empty one is none.
fn chosen<'a>(set: &'a str, env: &'a Env) -> [&'a str; 2] {
    [set, env.get("DARDO_SPEECH_LANGUAGE").unwrap_or("")]
}

/// In the user's own order. "C" is how a Linux says that nobody chose any.
fn of_this_computer() -> impl Iterator<Item = String> {
    sys_locale::get_locales().filter(|tag| !matches!(&**tag, "" | "C" | "POSIX"))
}

/// `tags` are such as `fr`, `fr-FR` or `fr_CA.UTF-8`.
fn known(model: &SpeechModel, tags: impl IntoIterator<Item = String>) -> Vec<&'static str> {
    let mut known = vec![];
    for tag in tags {
        let code = Language::of(&tag).map(Language::code);
        let language = model.languages.iter().find(|language| Some(**language) == code);
        known.extend(language.filter(|language| !known.contains(*language)));
    }
    known
}

#[cfg(test)]
mod told {
    use super::*;

    #[test]
    fn who_chose_a_language_is_told_things_in_that_one() {
        let of = |set: &str, var: &str| {
            let config = Config {
                stt_language: set.into(),
                env: [("DARDO_SPEECH_LANGUAGE".into(), var.into())].into_iter().collect(),
                ..Config::default()
            };
            tongue_of(&config)
        };
        // How it is written where they live is what their computer says of it.
        let chosen = |one| Tongue::chosen(one, &of_this_computer().collect::<Vec<_>>());
        assert_eq!(of("fr", "de-DE"), chosen("fr"));
        assert_eq!(of("", "de-DE"), chosen("de-DE"));
        assert_eq!(of("es", ""), chosen("es"));
        assert_ne!(of("sv", ""), of("fr", ""));
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use super::super::catalog::find;
    use super::*;

    fn cohere() -> &'static SpeechModel {
        find("cohere:transcribe-2-nano").unwrap()
    }

    #[test]
    fn the_languages_are_the_users() {
        let of_this_computer = |tags: &[&str]| known(cohere(), tags.iter().map(|tag| tag.to_string()));
        assert_eq!(of_this_computer(&["en-US", "es-US"]), ["en", "es"]);
        assert_eq!(of_this_computer(&["ca-ES", "es-ES", "en-GB", "es-MX"]), ["es", "en"]);
        assert_eq!(of_this_computer(&["eu_ES.UTF-8", "en_US.UTF-8"]), ["es", "en"]);
        assert_eq!(of_this_computer(&["", "sv_SE.UTF-8"]), [""; 0]);
        let any = Spoken::new(cohere(), &Config::default()).now();
        assert!(
            any.iter().all(|language| cohere().languages.contains(language)),
            "{any:?}"
        );
    }

    #[test]
    fn one_that_is_set_is_the_only_one() {
        let of = |model, set: &str| {
            let config = Config {
                stt_language: set.into(),
                env: [("DARDO_SPEECH_LANGUAGE".into(), "fr-FR".into())].into_iter().collect(),
                tongue: Tongue::SPANISH.into(),
                ..Config::default()
            };
            Spoken::new(model, &config).now()
        };
        assert_eq!(of(cohere(), ""), ["fr"]);
        assert_eq!(of(cohere(), "de"), ["de"]);
        // One the model does not know changes nothing.
        assert_eq!(of(cohere(), "sv"), ["fr"]);
        assert_eq!(of(find("parakeet:v3").unwrap(), "de"), [""; 0]);
    }

    /// The card says "sí, paga" then, and was written down as German or English.
    #[test]
    fn who_chose_another_language_to_read_is_heard_in_that_one_too() {
        let of = |model, computer: &[&str], read: Option<&str>| {
            let computer: Vec<String> = computer.iter().map(|tag| tag.to_string()).collect();
            let speech = Spoken {
                told_in: Some(Tongue::reading(read, &computer).into()),
                ..Spoken::only(model, known(model, computer))
            };
            speech.now()
        };
        let german = &["de-DE", "en-DE"][..];
        for (computer, read, languages) in [
            (german, Some("es"), &["de", "en", "es"][..]),
            (german, Some("pt-BR"), &["de", "en", "pt"]),
            (&["es-ES"], Some("en"), &["es", "en"]),
            // It would find out by itself, and may take it for any.
            (&["sv-SE"], Some("es"), &["es"]),
            // Many read English, and speak what comes first on their computer.
            (german, Some("en"), &["de", "en"]),
            (german, Some("de"), &["de", "en"]),
            (german, None, &["de", "en"]),
            // Dardo hears no Swedish.
            (german, Some("sv"), &["de", "en"]),
            (&["sv-SE"], None, &[]),
            (&["sv-SE", "en-SE"], Some("sv"), &["en"]),
            (&[], None, &[]),
        ] {
            assert_eq!(of(cohere(), computer, read), languages, "{computer:?}, {read:?}");
        }
        let hears_it = find("parakeet:v3").unwrap();
        assert_eq!(of(hears_it, german, Some("es")), [""; 0]);
    }
}
