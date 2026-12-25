//! Which languages the user may be speaking, for a model that hears better
//! when it is told, and for the words that they are told themselves.

use dardo_kernel::Config;
use dardo_kernel::config::Env;
use dardo_text::Language;
use dardo_text::tongue::Tongue;

use super::catalog::SpeechModel;

/// The one in the settings, else those of this computer, in the user's own
/// order. Only what the model knows. Empty: it has to find out by itself.
pub(super) fn choose(model: &SpeechModel, set: &str, env: &Env) -> Vec<&'static str> {
    match known(model, chosen(set, env).map(str::to_owned)).first() {
        Some(one) => vec![one],
        None => known(model, of_this_computer()),
    }
}

/// What the user is told things in, where no app asks their computer for it.
pub fn tongue_of(config: &Config) -> Tongue {
    let chosen = chosen(&config.stt_language, &config.env);
    match chosen.into_iter().find(|one| !one.is_empty()) {
        Some(one) => Tongue::first_of(&[one.to_owned()]),
        None => Tongue::first_of(&of_this_computer().collect::<Vec<_>>()),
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
        assert_eq!(of("fr", "de-DE"), Tongue::Other(Language::French));
        assert_eq!(of("", "de-DE"), Tongue::Other(Language::German));
        assert_eq!(of("es", ""), Tongue::OnlySpanish);
        assert_eq!(of("sv", ""), Tongue::Neither);
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use super::super::catalog::find;
    use super::*;

    #[test]
    fn the_languages_are_the_users() {
        let cohere = find("cohere:transcribe-2-nano").unwrap();
        let of_this_computer = |tags: &[&str]| known(cohere, tags.iter().map(|tag| tag.to_string()));
        assert_eq!(of_this_computer(&["en-US", "es-US"]), ["en", "es"]);
        assert_eq!(of_this_computer(&["ca-ES", "es-ES", "en-GB", "es-MX"]), ["es", "en"]);
        assert_eq!(of_this_computer(&["eu_ES.UTF-8", "en_US.UTF-8"]), ["es", "en"]);
        assert_eq!(of_this_computer(&["", "sv_SE.UTF-8"]), [""; 0]);
        let any = choose(cohere, "", &Env::default());
        assert!(
            any.iter().all(|language| cohere.languages.contains(language)),
            "{any:?}"
        );
    }

    #[test]
    fn one_that_is_set_is_the_only_one() {
        let cohere = find("cohere:transcribe-2-nano").unwrap();
        let env: Env = [("DARDO_SPEECH_LANGUAGE".into(), "fr-FR".into())].into_iter().collect();
        assert_eq!(choose(cohere, "", &env), ["fr"]);
        assert_eq!(choose(cohere, "de", &env), ["de"]);
        // One the model does not know changes nothing.
        assert_eq!(choose(cohere, "sv", &env), ["fr"]);
        let hears_it = find("parakeet:v3").unwrap();
        assert_eq!(choose(hears_it, "de", &env), [""; 0]);
    }
}
