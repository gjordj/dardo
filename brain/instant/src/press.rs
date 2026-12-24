//! A control by the name that is written on it: "press Save", "dale al botón Guardar", "保存を押して", and a switch by how
//! they want it: "turn off Bluetooth".
//!
//! All that they said has to be a word for that and a name, with nothing more than an article, a word for the kind of
//! control and a please. Whether there is such a control only the screen says: "hit the road" is one of these
//! sentences, and presses nothing where no button is called "road".

mod ways;

use std::iter::successors;

use dardo_lines::buttons::{Kind, Language, Name};
use dardo_text::text::{len, lower, strip};
use dardo_text::unicode::nfkc;

use self::ways::{WAYS, Ways};
use crate::intent::Intent;
use crate::words::{without_courtesies, without_stutter};

/// Longer ones are for the model.
const MAX_SAID: usize = 100;
const QUESTION_MARKS: [char; 3] = ['?', '？', '؟'];

/// `None`: they ask for something else. `overheard`: by a microphone that is always open.
pub fn by_name(text: &str, overheard: bool) -> Option<Intent> {
    let named = |names: Vec<Name>, intent: fn(Vec<Name>) -> Intent| (!names.is_empty()).then(|| intent(names));
    named(to_press(text, overheard), Intent::Button)
        .or_else(|| named(to_turn(true, text, overheard), |names| Intent::Switch(names, true)))
        .or_else(|| named(to_turn(false, text, overheard), |names| Intent::Switch(names, false)))
}

fn to_press(text: &str, overheard: bool) -> Vec<Name> {
    let patterns = |ways: &Ways| {
        [
            (ways.presses, Verb::PressesKeys),
            (ways.clicks, Verb::Clicks),
            (ways.with_a_kind, Verb::NeedsAKind),
        ]
    };
    names(text, overheard, patterns)
}

/// `on`: or off.
fn to_turn(on: bool, text: &str, overheard: bool) -> Vec<Name> {
    let patterns = |ways: &Ways| [(if on { ways.turns_on } else { ways.turns_off }, Verb::Clicks)];
    names(text, overheard, patterns)
}

/// Every way to read the name in it, the most literal one first.
fn names<const N: usize>(
    text: &str,
    overheard: bool,
    patterns: impl Fn(&Ways) -> [(&'static str, Verb); N],
) -> Vec<Name> {
    let text = strip(text);
    let bare = without_courtesies(text);
    let is_for_another = overheard && bare.is_for_anybody();
    let is_a_question = !bare.asks && text.ends_with(QUESTION_MARKS);
    if text.contains('\n') || len(text) > MAX_SAID || is_for_another || is_a_question {
        return vec![];
    }
    let said = lower(&nfkc(without_stutter(bare.words)));
    let mut names = vec![];
    for name in WAYS.iter().flat_map(|ways| ways.read(&said, &patterns(ways))) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Words, or letters where a space between two words is not sure to be written.
type Said<'a> = [&'a str];

fn is_cut_in_letters(language: Language) -> bool {
    matches!(language, Language::Japanese | Language::Korean | Language::Chinese)
}

/// What stands around the name.
#[derive(Clone, Copy, PartialEq)]
enum Verb {
    PressesKeys,
    Clicks,
    NeedsAKind,
}

impl Ways {
    fn read(&self, said: &str, patterns: &[(&'static str, Verb)]) -> Vec<Name> {
        let mut names = vec![];
        // "Buy now" may be the name, and "now" may be for Dardo.
        for said in self.peeled(self.please, &self.cut(said)) {
            for (patterns, verb) in patterns {
                let slots = patterns.split('|').filter_map(|pattern| self.slot(pattern, said));
                names.extend(slots.flat_map(|slot| self.names(slot, *verb)));
            }
        }
        names
    }

    /// Every way to read what stands where the name goes.
    fn names(&self, slot: &Said, verb: Verb) -> Vec<Name> {
        // "Schalte bitte das WLAN aus."
        let polite = self.peeled(self.please, slot).into_iter();
        let bare: Vec<&Said> = polite.flat_map(|said| self.peeled(self.the, said)).collect();
        if verb == Verb::PressesKeys && bare.iter().any(|said| self.is_keys(said)) {
            return vec![];
        }
        let mut read: Vec<(&Said, Option<Kind>)> = vec![];
        if verb != Verb::NeedsAKind {
            read.extend(bare.iter().map(|said| (*said, None)));
        }
        for said in bare {
            for (words, kind) in [
                (self.button, Some(Kind::Button)),
                (self.tab, Some(Kind::Tab)),
                (self.link, Some(Kind::Link)),
                (self.tickbox, Some(Kind::Box)),
                (self.menu, Some(Kind::Menu)),
                (self.thing, None),
            ] {
                let beside = self.without(words, said).map(|rest| self.peeled(self.of, rest));
                let names = beside
                    .into_iter()
                    .flatten()
                    .flat_map(|rest| self.peeled(self.the, rest));
                read.extend(names.map(|name| (name, kind)));
            }
        }
        read.retain(|(said, _)| !self.is_one_of([self.there, WAYS[0].there], said));
        let name = |(said, kind): (&Said, _)| Name::new(&said.join(" "), self.language, kind);
        read.into_iter().filter_map(name).collect()
    }

    fn cut<'a>(&self, said: &'a str) -> Vec<&'a str> {
        let words = said
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty());
        match is_cut_in_letters(self.language) {
            true => words
                .flat_map(|word| word.split(""))
                .filter(|letter| !letter.is_empty())
                .collect(),
            false => words.collect(),
        }
    }

    /// What stands where `_` is in the pattern.
    fn slot<'s, 'a>(&self, pattern: &'static str, said: &'s Said<'a>) -> Option<&'s Said<'a>> {
        let (before, after) = pattern.split_once('_')?;
        let slot = said
            .strip_prefix(&self.cut(before)[..])?
            .strip_suffix(&self.cut(after)[..])?;
        (!slot.is_empty()).then_some(slot)
    }

    /// Without one of these words before or after it. `None`: none of them is there, or nothing else.
    fn without<'s, 'a>(&self, words: &'static str, said: &'s Said<'a>) -> Option<&'s Said<'a>> {
        words.split('|').find_map(|word| {
            let word = self.cut(word);
            let rest = said.strip_prefix(&word[..]).or_else(|| said.strip_suffix(&word[..]))?;
            (!word.is_empty() && !rest.is_empty()).then_some(rest)
        })
    }

    /// All of it, and then what is left each time that one of these words is taken away.
    fn peeled<'s, 'a>(&self, words: &'static str, said: &'s Said<'a>) -> Vec<&'s Said<'a>> {
        successors(Some(said), |said| self.without(words, said)).collect()
    }

    /// "Command S", "intro". The words in English are on the keys of nearly everybody.
    fn is_keys(&self, said: &Said) -> bool {
        let is_key = |said: &Said| {
            let is_letter = matches!(said, [key] if key.len() == 1);
            is_letter || self.is_one_of([self.keys, WAYS[0].keys], said)
        };
        is_key(said) || said.chunks(1).all(is_key)
    }

    fn is_one_of(&self, cells: [&'static str; 2], said: &Said) -> bool {
        let mut words = cells.into_iter().flat_map(|cell| cell.split('|'));
        words.any(|word| self.cut(word) == said)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use dardo_lines::buttons::plain;
    use dardo_lines::buttons::testing::every_word;

    use super::*;

    /// The names that nearly every app has.
    static WRITTEN: LazyLock<Vec<String>> = LazyLock::new(|| every_word().map(|(word, _)| plain(word)).collect());

    /// Those of them that these words press.
    fn presses(said: &str) -> Vec<&'static String> {
        let names = to_press(said, true);
        let is_meant = |written: &&String| names.iter().any(|name| name.is(written));
        WRITTEN.iter().filter(is_meant).collect()
    }

    fn kinds(said: &str) -> Vec<Option<Kind>> {
        to_press(said, true).into_iter().map(|name| name.kind).collect()
    }

    /// The word of each language for "Save", asked for in many ways.
    #[test]
    fn a_name_is_enough_in_every_language() {
        #[rustfmt::skip]
        let ways: [(&str, &[&str]); 14] = [
            ("Save", &[
                "Press Save.", "press the Save button", "Click on Save", "hit the save button, please", "tap “Save”",
                "Dardo, click Save", "Click on the button that says Save.", "press save now", "press the button save",
            ]),
            ("Guardar", &[
                "Pulsa Guardar.", "Dale a guardar", "Haz clic en el botón Guardar.", "dale al botón de guardar",
                "Pulsa en guardar, por favor", "Vale, pulsa «Guardar»", "Pincha en guardar", "toca el botón guardar",
                "Haz click en Guardar", "pulsa el botón que pone guardar", "presiona guardar ya", "clica en Guardar",
            ]),
            ("Enregistrer", &[
                "Clique sur Enregistrer.", "Appuie sur « Enregistrer »", "cliquez sur le bouton Enregistrer",
                "Appuyez sur le bouton enregistrer, s'il vous plaît", "clique le bouton enregistrer",
            ]),
            ("Speichern", &[
                "Klick auf Speichern.", "Drück auf Speichern", "Klicke bitte auf den Button „Speichern“",
                "drücken Sie auf Speichern", "Auf Speichern klicken", "drück den Speichern-Knopf",
                "Klick mal auf Speichern", "Speichern anklicken", "klick Speichern an",
            ]),
            ("Salva", &[
                "Premi Salva.", "Clicca su Salva", "clicca sul pulsante Salva", "Fai clic su Salva, per favore",
                "premi il tasto Salva", "tocca il pulsante salva",
            ]),
            ("Salvar", &[
                "Clica em Salvar.", "Clique no botão Salvar", "Aperta Salvar", "carrega no botão salvar",
                "toque em salvar, por favor", "Pressione o botão de salvar",
            ]),
            ("Opslaan", &[
                "Klik op Opslaan.", "Druk op de knop Opslaan", "klik even op opslaan", "Op opslaan klikken",
                "druk op de opslaan-knop, alsjeblieft", "tik op Opslaan",
            ]),
            ("Zapisz", &[
                "Kliknij Zapisz.", "Naciśnij przycisk Zapisz", "kliknij w zapisz", "proszę nacisnąć zapisz",
                "Wciśnij przycisk „Zapisz”", "kliknij przycisk z napisem zapisz",
            ]),
            ("Αποθήκευση", &[
                "Πάτα Αποθήκευση.", "Πάτησε το κουμπί Αποθήκευση", "Κάνε κλικ στο κουμπί «Αποθήκευση»",
                "κάνε κλικ στην αποθήκευση", "Πατήστε αποθήκευση, παρακαλώ",
            ]),
            ("حفظ", &[
                "اضغط على حفظ", "اضغط على زر الحفظ", "انقر فوق «حفظ»", "انقر على الزر حفظ من فضلك", "اضغط حفظ.",
            ]),
            ("保存", &[
                "保存を押して。", "「保存」をクリックしてください", "保存ボタンを押して", "保存のボタンをタップして", "保存 押して",
                "その保存ボタンをクリック",
            ]),
            ("저장", &[
                "저장 눌러줘.", "저장 버튼을 눌러 주세요", "저장을 클릭해줘", "저장 클릭", "“저장” 버튼 좀 눌러줘", "저장 버튼 클릭하세요",
            ]),
            ("保存", &[
                "点击保存。", "点一下保存按钮", "请点击“保存”", "按保存", "按一下那个保存按钮", "帮我点保存吧", "點擊保存",
            ]),
            ("Lưu", &[
                "Bấm Lưu.", "Nhấn vào nút Lưu", "Click vào Lưu", "ấn nút lưu giúp tôi", "Nhấp vào “Lưu” đi",
            ]),
        ];
        for (save, said) in ways {
            for said in said {
                let presses = presses(said);
                assert!(!presses.is_empty(), "{said}");
                // Some languages share the word.
                assert!(presses.iter().all(|word| **word == plain(save)), "{said} {presses:?}");
                assert!(to_press(said, true).iter().any(|name| name.means("save")), "{said}");
            }
        }
    }

    #[test]
    fn what_they_call_it_tells_two_of_a_name_apart() {
        use Kind::{Box, Button, Link, Menu, Tab};
        for (said, kind) in [
            ("click the Search box", Box),
            ("click the search field", Box),
            ("pulsa la pestaña Ajustes", Tab),
            ("haz clic en el enlace de ayuda", Link),
            ("clique sur le menu Fichier", Menu),
            ("klick auf den Reiter Allgemein", Tab),
            ("設定ボタンを押して", Button),
            ("点击设置菜单", Menu),
        ] {
            assert!(kinds(said).contains(&Some(kind)), "{said}");
        }
        assert_eq!(kinds("press Save"), [None]);
        // It is also what such a button may say.
        let menu = to_press("pulsa menú", true);
        assert!(menu.iter().any(|name| name.is("menu")), "{menu:?}");
    }

    /// Whether they want the one on or off that all of them call so.
    fn turns_bluetooth(said: &str) -> Option<bool> {
        let is_it = |name: &Name| name.is("bluetooth") || name.means("bluetooth");
        match by_name(said, true)? {
            Intent::Switch(names, on) => names.iter().any(is_it).then_some(on),
            _ => None,
        }
    }

    #[test]
    fn a_switch_is_wanted_on_or_off_in_every_language() {
        #[rustfmt::skip]
        let ways: [([&str; 2], [&str; 2]); 14] = [
            (["Turn on Bluetooth.", "switch the Bluetooth on"],
             ["Turn Bluetooth off, please", "disable the Bluetooth switch"]),
            (["Enciende el Bluetooth.", "Activa Bluetooth"],
             ["Apaga ya el Bluetooth, por favor", "desactiva el Bluetooth"]),
            (["Active le Bluetooth.", "allume le bluetooth"],
             ["Désactivez le Bluetooth, s'il vous plaît", "éteins le Bluetooth"]),
            (["Schalte bitte das Bluetooth ein.", "Bluetooth einschalten"],
             ["Mach mal Bluetooth aus", "deaktiviere Bluetooth"]),
            (["Attiva il Bluetooth.", "accendi il bluetooth"],
             ["Spegni il Bluetooth, per favore", "disattiva Bluetooth"]),
            (["Liga o Bluetooth.", "ative o Bluetooth"],
             ["Desliga o Bluetooth, por favor", "desativar Bluetooth"]),
            (["Zet Bluetooth aan.", "schakel de Bluetooth in"],
             ["Zet de bluetooth even uit", "Bluetooth uitschakelen"]),
            (["Włącz Bluetooth.", "proszę włączyć Bluetooth"],
             ["Wyłącz Bluetooth, dzięki", "wyłączyć Bluetooth"]),
            (["Ενεργοποίησε το Bluetooth.", "άναψε το bluetooth"],
             ["Απενεργοποίησε το Bluetooth", "απενεργοποιήστε το Bluetooth"]),
            (["شغل البلوتوث.", "فعّل البلوتوث من فضلك"],
             ["أوقف تشغيل البلوتوث", "عطل البلوتوث"]),
            (["Bluetoothをオンにして。", "ブルートゥースをつけてください"],
             ["Bluetoothをオフにして", "Bluetoothを切って"]),
            (["블루투스 켜줘.", "블루투스를 켜 주세요"],
             ["블루투스 좀 꺼 줘", "블루투스 끄세요"]),
            (["开启蓝牙。", "請啟用藍牙"],
             ["停用蓝牙", "请把蓝牙停用"]),
            (["Bật Bluetooth lên.", "bật bluetooth"],
             ["Tắt Bluetooth đi", "làm ơn tắt Bluetooth"]),
        ];
        for (on, off) in ways {
            for (sentences, on) in [(on, true), (off, false)] {
                for said in sentences {
                    assert_eq!(turns_bluetooth(said), Some(on), "{said}");
                }
            }
        }
        // None of them is the other one, too.
        for ways in &WAYS {
            for (patterns, on) in [(ways.turns_on, true), (ways.turns_off, false)] {
                for pattern in patterns.split('|') {
                    let said = pattern.replace('_', " bluetooth ");
                    assert_eq!(turns_bluetooth(&said), Some(on), "{said}");
                }
            }
        }
    }

    /// "Now" may be of the name or for Dardo, and so may "the" and "button".
    #[test]
    fn the_most_literal_way_comes_first() {
        let read = |said: &str| -> Vec<Name> { to_press(said, true) };
        for (said, names) in [
            ("press buy now", ["buynow", "buy"]),
            ("press The Archive", ["thearchive", "archive"]),
            ("click the add button", ["theaddbutton", "addbutton"]),
            ("pulsa ver la lista", ["verlalista", "verlalista"]),
        ] {
            let read = read(said);
            assert!(
                read[0].is(names[0]) && read[1.min(read.len() - 1)].is(names[1]),
                "{said} {read:?}"
            );
        }
    }

    #[test]
    fn a_key_is_no_button() {
        for said in [
            "press enter",
            "Press tab.",
            "hit the space bar",
            "press command S",
            "press shift tab",
            "press a",
            "pulsa intro",
            "pulsa la barra espaciadora",
            "presiona escape",
            "pulsa enter",
            "appuie sur Entrée",
            "drück auf Enter",
            "drück auf die Leertaste",
            "premi Invio",
            "carrega no enter",
            "druk op spatie",
            "naciśnij spację",
            "πάτα enter",
            "اضغط على إدخال",
            "エンターを押して",
            "엔터 눌러줘",
            "按回车",
            "nhấn enter",
            "press enter now",
        ] {
            let names = to_press(said, true);
            assert!(names.is_empty(), "{said} {names:?}");
        }
        assert!(!to_press("click Delete", true).is_empty(), "nobody clicks a key");
        assert!(!to_press("press the Delete button", true).is_empty());
    }

    #[test]
    fn who_points_at_something_does_not_name_it() {
        for said in [
            "click here",
            "hit it",
            "press that one",
            "pulsa ahí",
            "dale a eso",
            "clique sur ça",
            "klick auf das da",
            "clicca qui",
            "clica aqui",
            "klik op dit",
            "kliknij tutaj",
            "κάνε κλικ εδώ",
            "انقر هنا",
            "여기 눌러줘",
            "点这里",
            "bấm vào đây",
        ] {
            let names = to_press(said, true);
            let is_a_name = |there: &&str| names.iter().any(|name| name.is(there));
            assert!(
                !["here", "ahi", "aqui", "这里"].iter().any(is_a_name),
                "{said} {names:?}"
            );
            assert!(presses(said).is_empty(), "{said}");
        }
    }

    /// People say all of that near a microphone, and to Dardo about something else.
    #[test]
    fn ordinary_talk_presses_nothing() {
        for said in [
            // English
            "Press release.",
            "Hit the road.",
            "Hit me up later",
            "Don't press save",
            "Push it to Friday",
            "Can you press save?",
            "I clicked save",
            "Save it",
            "Click save and send it to Ana",
            "She pressed cancel",
            "The save button does not work",
            "Tap water is fine",
            "Should I press save?",
            // Spanish
            "Dale.",
            "Dale, cerrar",
            "Toca cerrar.",
            "Toca enviar el correo",
            "No pulses guardar",
            "Dale a entender que no",
            "Le he dado a guardar",
            "¿Le doy a guardar?",
            "Guardar es importante",
            "Pulsa guardar y luego cierra",
            "Me dijo que pulsara cancelar",
            "Dale recuerdos",
            "Hay que guardar",
            // French
            "La presse, copier",
            "Touche pas",
            "N'appuie pas sur Enregistrer",
            "J'ai cliqué sur Annuler",
            "Une clique, fermer",
            "Il faut enregistrer",
            "Presse envoyer",
            // German
            "Drück mal",
            "Klick nicht auf Speichern",
            "Ich habe auf Speichern geklickt",
            "Drucke senden",
            "Drück schließen",
            "Ich muss noch speichern",
            // Italian
            "Tocca a te",
            "Tocca chiudere",
            "Non premere Salva",
            "Ho cliccato su Annulla",
            "Devo salvare",
            // Portuguese
            "Prima salvar",
            "Carrega salvar",
            "Não clique em Salvar",
            "Cliquei em cancelar",
            "Tenho de guardar",
            // Dutch
            "Klik niet op Opslaan",
            "Druk sluiten",
            "Ik heb op annuleren geklikt",
            "Het is druk",
            "Klik open",
            // Polish
            "Nie klikaj Zapisz",
            "Kliknąłem Anuluj",
            "Muszę zapisać",
            // Greek
            "Μην πατάς Αποθήκευση",
            "Πάτησα Άκυρο",
            "Πρέπει να κλείσω",
            // Arabic
            "لا تضغط على حفظ",
            "ضغطت على إلغاء",
            "يجب أن أحفظ",
            // Japanese
            "保存を押さないで",
            "保存しました",
            "キャンセルを押した",
            "保存するのを忘れた",
            // Korean
            "저장 누르지 마",
            "저장했어",
            "취소를 눌렀어",
            // Chinese
            "不要点击保存",
            "我点了取消",
            "保存好了",
            "按时完成",
            // Vietnamese
            "Đừng bấm Lưu",
            "Tôi đã bấm Hủy",
            "Ăn xong",
            "Lưu rồi",
        ] {
            assert!(presses(said).is_empty(), "{said}");
        }
        for said in [
            "I turned off Bluetooth",
            "Don't turn off Bluetooth",
            "Can you turn on Bluetooth?",
            "Turn on Bluetooth and call Ana",
            "Turn it off",
            "Bluetooth is on",
            "Check Bluetooth",
            "He apagado el Bluetooth",
            "No apagues el Bluetooth",
            "¿Apago el Bluetooth?",
            "Apaga y vámonos",
            "Conecta el Bluetooth",
            "J'ai activé le Bluetooth",
            "N'active pas le Bluetooth",
            "Ich habe Bluetooth ausgeschaltet",
            "Schalte Bluetooth nicht aus",
            "Ich muss Bluetooth ausschalten",
            "Ho spento il Bluetooth",
            "Non spegnere il Bluetooth",
            "Desliguei o Bluetooth",
            "Não desligues o Bluetooth",
            "Ik heb Bluetooth uitgezet",
            "Zet Bluetooth niet uit",
            "Wyłączyłem Bluetooth",
            "Nie wyłączaj Bluetooth",
            "Μην ανάψεις το Bluetooth",
            "Απενεργοποίησα το Bluetooth",
            "لا تشغل البلوتوث",
            "شغلت البلوتوث",
            "Bluetoothをオンにしないで",
            "Bluetoothを切った",
            "블루투스 켜지 마",
            "블루투스 껐어",
            "不要停用蓝牙",
            "我开启了蓝牙",
            "Đừng tắt Bluetooth",
            "Tôi đã bật Bluetooth",
        ] {
            assert_eq!(turns_bluetooth(said), None, "{said}");
        }
        assert!(
            !to_press("Can you press save?", false).is_empty(),
            "to who listens only then, it is an order"
        );
        assert!(to_press(&format!("press {}", "a b ".repeat(30)), true).is_empty());
        assert!(to_press("press save\nand go", true).is_empty());
    }

    #[test]
    fn the_table_is_written_as_it_is_compared() {
        for ways in &WAYS {
            let Ways {
                presses,
                clicks,
                with_a_kind,
                turns_on,
                turns_off,
                the,
                of,
                ..
            } = *ways;
            let Ways {
                button,
                tab,
                link,
                tickbox,
                menu,
                thing,
                please,
                there,
                keys,
                ..
            } = *ways;
            let patterns = [presses, clicks, with_a_kind, turns_on, turns_off]
                .into_iter()
                .filter(|cell| !cell.is_empty());
            for pattern in patterns.flat_map(|cell| cell.split('|')) {
                assert_eq!(pattern.matches('_').count(), 1, "{pattern}");
            }
            for cell in [
                presses, clicks, turns_on, turns_off, button, tab, link, tickbox, menu, thing, please, there, keys,
            ] {
                assert!(!cell.is_empty(), "{:?} lacks a word", ways.language);
            }
            for cell in [
                presses,
                clicks,
                with_a_kind,
                turns_on,
                turns_off,
                the,
                of,
                button,
                tab,
                link,
                tickbox,
                menu,
                thing,
                please,
                there,
                keys,
            ] {
                assert_eq!(cell, lower(&nfkc(cell)));
                let words: Vec<&str> = cell.split('|').collect();
                assert!(words.iter().all(|word| word.trim() == *word), "{cell}");
                let is_twice = |(n, word): (usize, &&str)| words[..n].contains(word);
                assert!(!words.iter().enumerate().any(is_twice), "{cell}");
            }
        }
        let languages = WAYS.each_ref().map(|ways| ways.language);
        assert_eq!(languages, Language::ALL);
    }
}
