//! What a recording asks for, before anything is planned.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::iter::once;
use std::sync::LazyLock;

use dardo_text::answers::{ANSWERS, Answers};
use dardo_text::courtesies::MURMURS;
use dardo_text::text::lower;
use dardo_text::unicode::{lower_without_marks, nfkc};
use regex::Regex;

use crate::audio::{SILENCE_DB, WINDOW, level, samples_in};

/// False for silence: nothing is transcribed, or sent to a service, for a
/// recording without one loud enough moment. A noisy room passes and is left
/// to `clean_transcript`.
pub fn heard_speech(samples: &[i16], rate: u32) -> bool {
    samples
        .chunks(samples_in(WINDOW, rate).max(1))
        .any(|window| level(window) > SILENCE_DB)
}

/// [BLANK_AUDIO], (coughing), *laughs*, ♪
static NOISE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[[^\]]*\]|\([^)]*\)|\*[^*]*\*|[♪♫]+").expect("the pattern is valid"));

/// The spoken words, without the tags speech-to-text writes for noise. Empty
/// when there is nothing else.
pub fn clean_transcript(text: &str) -> String {
    let words = NOISE.replace_all(text, " ");
    if !words.contains(char::is_alphanumeric) {
        return String::new();
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whole utterances only, so "stop the timer" stays a request. English and Spanish are here,
/// and what a service hears that the models of this computer do not. The other languages have
/// their rows in `dardo_text::answers`.
type Words = LazyLock<HashSet<String>>;

#[rustfmt::skip]
static STOP_WORDS: Words = LazyLock::new(|| {
    [
        // English
        "stop", "stop it", "stop now", "stop that", "stop stop", "abort", "halt", "never mind", "nevermind", "freeze",
        // Spanish
        "para", "para ya", "pare", "detente", "alto", "basta", "basta ya", "parar",
        // Hindi, Russian
        "रुको", "बंद करो", "रुक जाओ", "стоп", "остановись", "хватит",
    ]
    .map(bare)
    .into_iter()
    .chain(elsewhere(|row| row.stop))
    .collect()
});

/// They stop, too. A button that closes a question has these names, so they are
/// also for one that is open.
#[rustfmt::skip]
static CANCEL_WORDS: Words = LazyLock::new(|| {
    [
        // English
        "cancel", "cancel that", "cancel it",
        // Spanish
        "cancela", "cancelar", "cancélalo", "cancélala", "cancela eso", "cancela esto",
        // Russian
        "отмена",
    ]
    .map(bare)
    .into_iter()
    .chain(elsewhere(|row| row.cancel))
    .collect()
});

/// "Mute the sound" is about the Mac.
#[rustfmt::skip]
static MUTE_WORDS: Words = LazyLock::new(|| {
    [
        // English
        "mute", "mute yourself", "mute the mic", "mute the microphone", "turn off the mic", "turn off the microphone",
        "stop listening", "stop listening to me", "don't listen", "don't listen to me",
        // Spanish
        "silencio", "silencia el micro", "silencia el micrófono", "apaga el micro", "apaga el micrófono",
        "deja de escuchar", "deja de escucharme", "para de escuchar", "para de escucharme", "no escuches",
        "no me escuches",
        // "Mute" as a Spanish voice says it, and the model writes it
        "mude",
    ]
    .map(bare)
    .into_iter()
    .chain(elsewhere(|row| row.mute))
    .collect()
});

/// Said around these words. The longest come first: "σε παρακαλώ" before "παρακαλώ".
static POLITE: LazyLock<Vec<String>> = LazyLock::new(|| {
    let ours = ["hey", "ok", "okay", "please", "dardo", "por favor", "vale", "oye"].map(bare);
    let mut all: Vec<String> = ours.into_iter().chain(elsewhere(|row| row.please)).collect();
    all.sort_by_key(|word| Reverse(word.len()));
    all
});

/// What the languages of the table say for it, as [`is_one_of`] looks it up.
fn elsewhere(cell: fn(&Answers) -> &str) -> impl Iterator<Item = String> {
    ANSWERS.iter().flat_map(move |row| {
        cell(row).split('|').flat_map(move |way| {
            let way = if row.needs_marks { marked(way) } else { bare(way) };
            // "Arrête toi" and "멈춰줘" are written, too.
            let also = if row.runs_on {
                way.replace(' ', "")
            } else {
                way.replace('-', " ")
            };
            let also = (also != way).then_some(also);
            once(way).chain(also)
        })
    })
}

/// The whole utterance is a stop word: it stops the running task instead of
/// starting one.
pub fn is_stop(text: &str) -> bool {
    is_one_of(&STOP_WORDS, text) || is_cancel(text)
}

/// It stops, but after a request it can belong to that: "para Dardo" is Spanish
/// for "for Dardo", too. With a comma between the two, or a second "para", it is
/// a stop and nothing else.
pub fn may_be_for_dardo(text: &str) -> bool {
    let said = lower_without_marks(&clean_transcript(text));
    is_stop(text) && said.matches("para").count() == 1 && said.contains("para dardo")
}

/// The last sentence of it is that, whatever they said before in the same breath.
pub fn ends_with_para_dardo(text: &str) -> bool {
    let mut sentences = text.split(['.', '!', '?', '…', '\n']);
    let last = sentences.rfind(|sentence| sentence.contains(char::is_alphanumeric));
    last.is_some_and(may_be_for_dardo)
}

/// It stops, and is for the question that an app has open as well.
pub fn is_cancel(text: &str) -> bool {
    is_one_of(&CANCEL_WORDS, text)
}

/// The whole utterance is for a microphone that is always open: nobody is to
/// listen any more.
pub fn is_mute(text: &str) -> bool {
    is_one_of(&MUTE_WORDS, text)
}

/// All of it is what is heard of a cough, a breath or a hum.
pub fn is_murmur(text: &str) -> bool {
    let said = bare(text);
    !said.is_empty() && said.split(' ').all(|word| MURMURS.contains(&word))
}

fn is_one_of(all: &HashSet<String>, text: &str) -> bool {
    let said = clean_transcript(text);
    is_in(all, &bare(&said)) || !said.is_ascii() && is_in(all, &marked(&said))
}

fn is_in(all: &HashSet<String>, mut said: &str) -> bool {
    while let Some(rest) = POLITE
        .iter()
        .find_map(|word| said.strip_prefix(word.as_str())?.strip_prefix(' '))
    {
        said = rest;
    }
    while let Some(rest) = POLITE
        .iter()
        .find_map(|word| said.strip_suffix(word.as_str())?.strip_suffix(' '))
    {
        said = rest;
    }
    // "stop, stop", "arrête arrête"
    let words: Vec<&str> = said.split(' ').collect();
    let repeated = matches!(words.len(), 2 | 3) && words.iter().all(|word| *word == words[0]);
    let said = if repeated { words[0] } else { said };
    // Where words run on, nobody agrees about the spaces.
    all.contains(said) || !said.is_ascii() && all.contains(&said.replace(' ', ""))
}

/// Small letters without accents, short vowels or punctuation.
fn bare(text: &str) -> String {
    letters(&lower_without_marks(text))
}

/// The same with all that is over and under them: "dừng" is stop, and "dung" is nothing.
fn marked(text: &str) -> String {
    letters(&nfkc(&lower(text)))
}

fn letters(text: &str) -> String {
    let letters = text.replace('’', "'");
    let kept = |c: char| {
        if c.is_alphanumeric() || "'-".contains(c) {
            c
        } else {
            ' '
        }
    };
    let words: String = letters.chars().map(kept).collect();
    words
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches([' ', '\'', '-'])
        .to_owned()
}

#[cfg(test)]
mod tests {
    use dardo_text::Language;
    use dardo_text::answers::to_say;

    use super::*;
    use crate::testing::{quiet, recorded, tone};

    #[test]
    fn silence_is_not_speech_but_a_cough_and_a_word_are() {
        for (name, heard) in [("silence", false), ("cough", true), ("en_stop", true)] {
            assert_eq!(heard_speech(&recorded(name), 16_000), heard, "{name}");
        }
        assert!(!heard_speech(&[], 24_000));
        // One loud enough moment, however short the recording around it.
        let sound = [quiet(24_000, 900), tone(24_000, 30, -50.0, 200.0), quiet(24_000, 25)].concat();
        assert!(heard_speech(&sound, 24_000));
        assert!(heard_speech(&tone(24_000, 10, -50.0, 200.0), 24_000));
        assert!(!heard_speech(&tone(24_000, 900, -60.0, 200.0), 24_000));
    }

    #[test]
    fn noise_tags_are_not_words() {
        for noise in [
            "[BLANK_AUDIO]",
            " [ Silence ] ",
            "(coughing)",
            "[gunshot]",
            "*cough*",
            "♪ ♪",
            "...",
            "",
        ] {
            assert_eq!(clean_transcript(noise), "", "{noise}");
        }
        for (text, words) in [
            (" Open the notes. [BLANK_AUDIO]", "Open the notes."),
            ("(music) open\nit ♪♪ now *laughs* ", "open it now"),
            ("افتح الملاحظات", "افتح الملاحظات"),
            ("打开备忘录", "打开备忘录"),
            ("an (open bracket", "an (open bracket"),
        ] {
            assert_eq!(clean_transcript(text), words);
        }
    }

    #[test]
    fn a_murmur_is_nothing_else() {
        for murmur in ["Mm-hmm.", "Mhm, mhm.", "Uh-huh…", "¡Ajá!"] {
            assert!(is_murmur(murmur), "{murmur}");
        }
        for words in ["", "...", "Mm-hmm, open it.", "Sí.", "Gracias.", "Hm, no."] {
            assert!(!is_murmur(words), "{words}");
        }
    }

    #[test]
    fn a_stop_word_alone_stops() {
        for stop in [
            "Stop.",
            "stop",
            "STOP!",
            "Stop, stop.",
            "stop stop stop",
            "please stop",
            "Dardo, stop.",
            "stop it",
            "Hey Dardo, stop please!",
            "Cancel.",
            "never mind",
            "Arrête.",
            "arrête !",
            "Arrêtez.",
            "arrête-toi",
            "ARRE\u{302}TE",
            "S’il te plaît, arrête",
            "annule",
            "para",
            "para, por favor",
            "Stopp!",
            "pare",
            "وقف.",
            "توقف",
            "توقّف",
            "قف!",
            "كفى",
            "أوقف",
            "停止。",
            "やめて",
            "멈춰",
            "Стоп!",
            "रुको",
            "बंद करो",
            "[noise] stop",
            "Vale, para.",
            "Oye, basta ya, por favor",
        ] {
            assert!(is_stop(stop) && !is_mute(stop), "{stop}");
        }
        for request in [
            "stop the timer",
            "open the stopwatch",
            "type stop",
            "cancel my subscription",
            "para el correo",
            "arrête la musique",
            "توقف عن التشغيل الآن واغلق النافذة",
            "stop stop stop stop",
            "stop cancel",
            "please",
            "[BLANK_AUDIO]",
            "",
            "Open the notes fixture",
        ] {
            assert!(!is_stop(request), "{request}");
        }
    }

    /// As the ears write it down, a language each line.
    #[test]
    fn a_stop_word_stops_in_every_language() {
        for stop in [
            "Arrête, s’il te plaît. | Ça suffit ! | Arrête toi. | Laisse tomber.",
            "Hör auf! | Stopp, bitte. | Halt! | Bitte aufhören. | Abbrechen.",
            "Fermati. | Basta, per favore. | Smettila! | Annulla.",
            "Pare, por favor. | Chega! | Para com isso. | Cancela.",
            "Stop maar. | Hou op! | Genoeg. | Annuleren, alsjeblieft.",
            "Przestań. | Zatrzymaj się, proszę. | Dość! | Stój, stój! | Anuluj.",
            "Σταμάτα! | Στοπ. | ΑΡΚΕΤΑ | Σταμάτα, σε παρακαλώ. | Ακύρωση.",
            "توقف من فضلك. | يكفي. | إلغاء",
            "止めてください。 | ストップ！ | もういいです。 | やめて、お願い。 | キャンセル。",
            "그만해. | 멈춰줘! | 멈춰 주세요. | 제발 그만. | 취소해줘.",
            "停下来。 | 夠了！ | 停，停！ | 算了。 | 取消吧。",
            "Dừng lại. | Thôi! | ĐỦ RỒI | Xin vui lòng dừng lại. | Huỷ bỏ.",
            // The same sounds, written in other words.
            "听。 | 听一下。 | 听下来 | 别懂 | 轻取消 | Στα μάτια. | Ας το. | 멈추어. | انسى الأمر | Op houden. | Anuliert.",
            "Bricht das ab. | Anuluito.",
        ] {
            for stop in stop.split(" | ") {
                assert!(is_stop(stop) && !is_mute(stop), "{stop}");
            }
        }
        for request in [
            "Arrête la musique. | Halt das Fenster offen. | Ferma il timer. | Para casa. | Stop de muziek.",
            "Zatrzymaj muzykę. | Σταμάτα τη μουσική. | 音楽を止めて。 | 음악 멈춰. | 停止音乐。 | Dừng nhạc lại.",
            // Nobody stops here.
            "别停。 | 不要停。 | Nicht aufhören. | Đừng dừng lại. | Non ti fermare.",
            // Without its marks it is a name.
            "Dung.",
        ] {
            for request in request.split(" | ") {
                assert!(!is_stop(request), "{request}");
            }
        }
    }

    #[test]
    fn what_stops_and_what_answers_are_told_apart_in_every_language() {
        for row in &ANSWERS {
            for (cell, [stops, cancels, mutes]) in [
                (row.stop, [true, false, false]),
                (row.cancel, [true, true, false]),
                (row.mute, [false, false, true]),
                (row.yes, [false; 3]),
                (row.go_on, [false; 3]),
                (row.thanks, [false; 3]),
                (row.please, [false; 3]),
                (row.pays, [false; 3]),
                // Many of them begin with what stops: "arrête de me demander".
                (row.yes_to_all, [false; 3]),
                (row.ask_no_more, [false; 3]),
                (row.ask_first, [false; 3]),
                (row.done, [false; 3]),
            ] {
                for way in cell.split('|') {
                    let heard = [is_stop(way), is_cancel(way), is_mute(way)];
                    assert_eq!(heard, [stops, cancels, mutes], "{:?}: {way}", row.language);
                }
            }
        }
    }

    /// They read it aloud from the card.
    #[test]
    fn what_they_are_told_to_say_stops_it_in_every_language() {
        for language in Language::ALL {
            let cancel = to_say(language).cancel;
            assert!(is_stop(cancel), "{language:?}: {cancel}");
        }
    }

    /// It would stop all that they asked for, when only this one thing is over.
    #[test]
    fn what_they_say_of_what_only_they_can_do_stops_nothing() {
        for language in Language::ALL {
            let words = to_say(language);
            for says in [words.done, words.leave] {
                assert!(!is_stop(says) && !is_mute(says), "{language:?}: {says}");
            }
        }
    }

    #[test]
    fn para_dardo_can_be_for_dardo() {
        for either in [
            "Para Dardo.",
            "¡Para Dardo!",
            "para dardo",
            "Vale, para Dardo.",
            "Para Dardo, por favor.",
        ] {
            assert!(may_be_for_dardo(either) && is_stop(either), "{either}");
        }
        for stop in [
            "Para, Dardo.",
            "Dardo, para.",
            "Para.",
            "Para ya.",
            "Para ya, Dardo.",
            "Para, para Dardo.",
            "Stop, Dardo.",
            "Cancela, Dardo.",
        ] {
            assert!(!may_be_for_dardo(stop) && is_stop(stop), "{stop}");
        }
        for request in ["Un correo para Dardo.", "Para Dardo es fácil.", "Dardo.", ""] {
            assert!(!may_be_for_dardo(request) && !is_stop(request), "{request}");
        }
    }

    #[test]
    fn para_dardo_can_end_what_they_say_in_one_breath() {
        for said in [
            "Ponme el modo oscuro. Para dardo.",
            "¿Me buscas un hotel? ¡Para Dardo!",
            "Baja un poco… Vale, para Dardo",
            "Para Dardo.",
        ] {
            assert!(ends_with_para_dardo(said), "{said}");
        }
        for said in [
            "Ponme el modo oscuro. Para, Dardo.",
            "Para Dardo. Ponme el modo oscuro.",
            "Busca un regalo para Dardo.",
            "Ponme el modo oscuro. Para.",
            "",
        ] {
            assert!(!ends_with_para_dardo(said), "{said}");
        }
    }

    #[test]
    fn what_means_cancel_stops_and_is_told_from_the_others() {
        for cancel in [
            "Cancel.",
            "cancel that",
            "Dardo, cancel it, please!",
            "Cancel, cancel.",
            "Annule.",
            "annuler",
            "Cancela.",
            "¡Cancela, cancela!",
            "Vale, cancela, por favor.",
            "Cancelar",
            "Cancélalo.",
            "cancelala",
            "Cancela eso.",
            "cancela esto",
            "Abbrechen!",
            "إلغاء",
            "الغ",
            "取消。",
            "Отмена.",
        ] {
            assert!(is_cancel(cancel) && is_stop(cancel) && !is_mute(cancel), "{cancel}");
        }
        for stop in [
            "Stop.",
            "para",
            "alto",
            "basta",
            "never mind",
            "abort",
            "arrête",
            "停止",
            "стоп",
        ] {
            assert!(is_stop(stop) && !is_cancel(stop), "{stop}");
        }
        for request in [
            "cancel my subscription",
            "cancela la reunión",
            "cancela eso de ayer",
            "stop cancel",
            "",
        ] {
            assert!(!is_cancel(request) && !is_stop(request), "{request}");
        }
    }

    #[test]
    fn whoever_says_so_wants_nobody_to_listen() {
        for mute in [
            "Mute.",
            "Dardo, mute!",
            "Mute yourself, please.",
            "Mute the mic.",
            "Mude.",
            "Turn off the microphone.",
            "Stop listening.",
            "Stop listening to me!",
            "Don’t listen.",
            "Silencio.",
            "Silencio, por favor.",
            "Silencia el micrófono.",
            "Vale, silencia el micro.",
            "Apaga el micro",
            "Deja de escuchar.",
            "Oye, deja de escucharme.",
            "Para de escuchar",
            "No escuches.",
            "¡No me escuches!",
            "Coupe le micro, s’il te plaît.",
            "N’écoute pas.",
            "Mikrofon aus!",
            "Hör mir nicht zu.",
            "Disattiva il microfono.",
            "Silenzio!",
            "Desligue o microfone.",
            "Zet de microfoon uit.",
            "Wyłącz mikrofon.",
            "Κλείσε το μικρόφωνο.",
            "أغلق الميكروفون.",
            "マイクを切って。",
            "마이크 꺼줘.",
            "关掉麦克风。",
            "Tắt micro đi.",
            // The same sounds, written in other words.
            "麦克风景音",
            "关调麦克风",
            "أطفأ الميكروفون",
            "Microphone uit.",
            "Dempte microfoon.",
            "tắt mít",
            "các micro đi",
        ] {
            assert!(is_mute(mute) && !is_stop(mute), "{mute}");
        }
        for other in [
            "Mute the sound.",
            "Silencia el sonido.",
            "Pon el Mac en silencio.",
            "Mute the channel.",
            "Silencia la conversación.",
            "You're on mute.",
            "Estás en silencio.",
            "Can you mute?",
            "Unmute.",
            "Stop listening to that album.",
            "Deja de escuchar esa lista y pon otra.",
            "No escuches lo que dice.",
            "Escucha.",
            // The sound, and not the microphone.
            "静音。",
            "음소거.",
            "ミュート",
            "Stummschalten.",
            "",
        ] {
            assert!(!is_mute(other), "{other}");
        }
    }
}
