//! Where they stop, and whether their last word says that they go on: by the words of the language that they speak.

use dardo_instant::is_unfinished;
use dardo_text::Language;
use dardo_text::courtesies::HESITATIONS;

/// What needs another word in each language, and whole orders that end with a word that only looks like it.
const THEIRS: [(Language, &[&str], &[&str]); 9] = [
    (
        Language::German,
        &[
            "Schreib Anna und",
            "Öffne die Datei im",
            "Such einen Zug für.",
            "Schreib Anna, äh.",
        ],
        &[
            "Mach das Licht an.",
            "Ruf Anna an.",
            "Nimm den.",
            "Hör mir zu.",
            "Benenne die Datei um.",
            "Wo ist er?",
        ],
    ),
    (
        Language::French,
        &[
            "Supprime les fichiers du",
            "Écris à",
            "Ouvre la",
            "Cherche un train pour…",
        ],
        &["Clique là.", "J'en veux un.", "Viens avec.", "Il y en a ?"],
    ),
    (
        Language::Italian,
        &[
            "Apri il file della",
            "Cerca un treno per",
            "Scrivi a",
            "Apri la posta e",
            "Scrivi a Nora o",
            "Apri la",
        ],
        &["Metti il file là.", "Prendi il mio.", "Dimmi che ora è."],
    ),
    (
        Language::Portuguese,
        &[
            "Abre a pasta de",
            "Diz à Nora que",
            "Procura um comboio para o",
            "Procura voos para",
            "Escreve à Nora, ah.",
        ],
        &[
            "Quero um.",
            "Manda uma.",
            "Abre o meu.",
            "Não, este.",
            "Para.",
            "Não, para.",
        ],
    ),
    (
        Language::Dutch,
        &["Verwijder de bestanden van", "Stuur de mail naar", "Open de"],
        &[
            "Zet het licht aan.",
            "Doe het.",
            "Waar kijk je naar?",
            "Maak hier een foto van.",
            "Kijk er even naar.",
        ],
    ),
    (
        Language::Polish,
        &["Otwórz plik z", "Napisz do", "Powiedz Adzie, że"],
        &["Włącz to.", "Ta jest moja."],
    ),
    (
        Language::Greek,
        &["Γράψε στην", "Ψάξε ένα τρένο για", "Πες ότι"],
        &["Πάρε με.", "Άνοιξε το ταχυδρομείο.", "Κλείσε τα άλλα."],
    ),
    (
        Language::Arabic,
        &["أرسل رسالة إلى", "ابحث عن", "قل لها أن"],
        &["افتح البريد.", "رسالة من؟"],
    ),
    (
        Language::Vietnamese,
        &["Mở tệp của", "Tìm chuyến tàu để", "Viết cho Nora và"],
        // Without its mark it is a crab, and a name.
        &["Cho tôi đi với.", "Tìm món cua.", "Gửi cho Vi.", "Gửi cho em."],
    ),
];

#[test]
fn each_language_has_its_own_words_that_need_another() {
    let mut wrong = vec![];
    for (language, half, whole) in THEIRS {
        let half = half.iter().map(|said| (said, true));
        let whole = whole.iter().map(|said| (said, false));
        let is_wrong = |(said, goes_on): &(&&str, bool)| is_unfinished(said, Some(language)) != *goes_on;
        let these = half.chain(whole).filter(is_wrong);
        wrong.extend(these.map(|(said, goes_on)| format!("{language:?}: {said}, goes on: {goes_on}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whoever hums goes on, whatever they speak: each hum as in English and Spanish, and two of them only behind a mark.
#[test]
fn a_hum_is_one_in_every_language() {
    for (language, ..) in THEIRS {
        for hum in HESITATIONS.into_iter().chain(["ah", "este"]) {
            // It is a word to them: "one" and "this one" in Portuguese, "he" and the end of a verb in German.
            let is_a_word = match language {
                Language::German => ["um", "er"].contains(&hum),
                Language::Portuguese => ["um", "este"].contains(&hum),
                Language::Dutch => hum == "er",
                Language::Vietnamese => hum == "em",
                _ => false,
            };
            for said in [format!("Slack, {hum}."), format!("Slack {hum}")] {
                let goes_on = is_unfinished(&said, None) && !is_a_word;
                assert_eq!(is_unfinished(&said, Some(language)), goes_on, "{language:?}: {said}");
            }
        }
        assert!(!is_unfinished("Slack.", Some(language)) && !is_unfinished("", Some(language)));
    }
}

/// They write no spaces, so nobody can tell their last word.
#[test]
fn where_words_run_on_it_is_as_in_english() {
    for language in [Language::Japanese, Language::Korean, Language::Chinese] {
        for said in ["Open the", "Escribe a Nora que"] {
            assert!(is_unfinished(said, Some(language)), "{language:?}: {said}");
        }
        for said in ["メールを開いて", "메일 열어 줘", "打开邮件。"] {
            assert!(!is_unfinished(said, Some(language)), "{language:?}: {said}");
        }
    }
}
