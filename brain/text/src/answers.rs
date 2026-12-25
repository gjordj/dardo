//! What people say to stop Dardo and to answer it, in the languages that it hears: a row for
//! each, and a cell for each meaning. The ears ask the table for what stops, and the gate for
//! what is a yes, a no or thanks.
//!
//! English and Spanish are not here. They say much more than this, in patterns: in
//! `utterance.rs` of the ears and in `word_tables.rs` of the gate.
//!
//! All that somebody says is held against every row, since nobody knows the language of one
//! word. So a word is only here when it means the same wherever it is one, and a test holds
//! all of them against each other. A yes that is not sure is left out: then they are asked
//! once more, which costs nothing.
//!
//! Some are in no dictionary: the ears write the same sounds in other words, "听" for "停" and
//! "zometeen" for "zo meteen". What stops may be a little too much. A yes, money and what
//! shuts the ears may not: "ja, vraag" for "ja, graag" is "yes, ask away", and stays out.

use crate::Language;

/// What Dardo tells them to say, and writes on the buttons. People read it aloud as it stands,
/// so it is in the language that their ears are set to: an English "no" is written down there as
/// "ναι" by those for Greek, which is a yes. These are the ways that come through best.
#[derive(Debug, PartialEq, Eq)]
pub struct ToSay {
    pub yes: &'static str,
    pub no: &'static str,
    /// To what goes by itself, in the quotes of the sentence that it stands in. A stop will do: it ends that as well.
    pub cancel: &'static str,
    /// To money. In quotes as well.
    pub pays: &'static str,
    /// To what only they can do: it is done.
    pub done: &'static str,
    /// The same: they do not want to do it. A no, and never a stop of everything else.
    pub leave: &'static str,
}

static IN_ENGLISH: ToSay = ToSay {
    yes: "Yes",
    no: "No",
    cancel: "“cancel”",
    pays: "“yes, pay”",
    done: "Done",
    leave: "Leave it",
};
static IN_SPANISH: ToSay = ToSay {
    yes: "Sí",
    no: "No",
    cancel: "«cancela»",
    pays: "«sí, paga»",
    done: "Ya está",
    leave: "Déjalo",
};

/// Of whoever speaks this.
pub fn to_say(language: Language) -> &'static ToSay {
    let row = ANSWERS.iter().find(|row| row.language == language);
    match row {
        Some(row) => &row.to_say,
        None if language == Language::Spanish => &IN_SPANISH,
        None => &IN_ENGLISH,
    }
}

/// How one language says it. In each cell the ways, in small letters, with `|` between them.
pub struct Answers {
    pub language: Language,
    pub to_say: ToSay,
    /// Its marks tell words apart: "đúng" is right, and "đừng" is don't. In the others somebody
    /// may leave them out.
    pub needs_marks: bool,
    /// There is no space between its words, or not everybody writes the same ones.
    pub runs_on: bool,
    /// Its yes is [`JA`], which is in none of the cells.
    pub says_ja: bool,
    /// What is done ends, whatever it is.
    pub stop: &'static str,
    /// The same, and it is for a question that an app has open as well.
    pub cancel: &'static str,
    /// Nobody is to listen any more. A word for "mute" that says nothing of a microphone may
    /// be about the sound of the computer, and is not here. "Silence" is where it is nearly the
    /// Spanish word, which means this to the ears.
    pub mute: &'static str,
    /// The same whatever they are asked.
    pub yes: &'static str,
    /// A yes to something that waits for them, too.
    pub go_on: &'static str,
    /// No, not yet, wait. What stops is a no as well, and stands only there.
    pub no: &'static str,
    /// Thanks, praise and a hum: neither a yes nor a no.
    pub thanks: &'static str,
    /// At both ends of any of these.
    pub please: &'static str,
    /// In front of them. At the end more of it is to come: "OK, jetzt…".
    pub before: &'static str,
    /// These change nothing of an answer, and are none. Nothing is here that a sentence begins
    /// with behind an "ok", in any language: "Ok, das…", "Ok, tu peux…", "Ok, este…".
    pub fillers: &'static str,
    /// Money goes out by it, and by nothing else in the row. No name of who or what is here.
    pub pays: &'static str,
    /// They have done what only they could do. What can be "I will" as well is not here.
    pub done: &'static str,
}

/// "Yes" in German and in Dutch, and a laugh in Spanish: "ja, ja, ja". Alone it is a yes only
/// where nobody speaks Spanish. Beside another word of an answer it does no harm.
pub const JA: &str = "ja";

pub static ANSWERS: [Answers; 12] = [
    Answers {
        language: Language::French,
        to_say: ToSay {
            yes: "Oui",
            no: "Non",
            cancel: "“annuler”",
            pays: "“oui, effectue le paiement”",
            done: "C'est fait",
            leave: "Laisse",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "arrête|arrêtez|arrêter|arrête-toi|arrête ça|arrête tout|arrêtez tout|on arrête|stoppe|ça suffit|\
               assez|laisse tomber|laissez tomber",
        cancel: "annule|annuler|annulez|annule ça|annule tout",
        mute: "coupe le micro|coupe ton micro|coupe le microphone|éteins le micro|éteins le microphone|\
               désactive le micro|désactive le microphone|arrête d'écouter|arrête de m'écouter|n'écoute pas|\
               n'écoute plus|ne m'écoute pas|ne m'écoute plus",
        yes: "oui|ouais|mais oui|bien sûr|bien sûr que oui|d'accord|c'est ça|exactement|exact|correct|tout à fait|\
              absolument|certainement|entendu|volontiers|avec plaisir|je confirme|confirme|j'accepte|accepte|\
              fais-le|faites-le|fais ça|faites ça|ça marche|ça me va|vas-y|allez-y",
        go_on: "continue|continuez|poursuis|poursuit|poursuivez",
        no: "non|mais non|pas encore|pas maintenant|pas tout de suite|pas du tout|surtout pas|jamais|bien sûr que non|\
             attends|attendez|attends un peu|une seconde|une minute|un instant|un moment|plus tard|laisse|laisse ça|\
             oublie|oublie ça|ne fais pas ça|ne le fais pas|ne fais rien|n'envoie pas|n'envoie rien|ne l'envoie pas",
        thanks: "merci|merci beaucoup|merci bien|super|génial|parfait|très bien|bien|cool|impeccable|formidable|bravo",
        please: "s'il te plaît|s'il vous plaît|stp|svp",
        before: "euh|bon|ben|bah|alors|eh bien|et|enfin|donc|maintenant",
        // "C'est bon" can be "leave it", too.
        fillers: "tout de suite|c'est bon",
        pays: "paie|paye|payez|payer|paie-le|paye-le|paie ça|paye ça|achète|achète-le|achète ça|fais le paiement|\
               effectue le paiement|confirme le paiement|confirme l'achat|confirme la commande|passe la commande",
        done: "c'est fait|fait|je l'ai fait|c'est terminé|terminé|j'ai terminé|c'est fini|fini|j'ai fini|c'est coché|\
               voilà",
    },
    Answers {
        language: Language::German,
        to_say: ToSay {
            yes: "Ja",
            no: "Nein",
            cancel: "“stopp”",
            pays: "“ja, bezahlen”",
            done: "Fertig",
            leave: "Lass es",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: true,
        stop: "stopp|halt|halt an|anhalten|aufhören|hör auf|hör auf damit|schluss|schluss jetzt|schluss damit|genug|\
               es reicht|das reicht|vergiss es",
        cancel: "abbrechen|brich ab|brich das ab|bricht das ab|abbruch",
        mute: "schalt dich stumm|schalte dich stumm|mikrofon aus|mikro aus|mikrofon ausschalten|\
               schalt das mikrofon aus|schalte das mikrofon aus|schalt das mikro aus|schalte das mikro aus|\
               mach das mikrofon aus|mach das mikro aus|hör nicht zu|hör mir nicht zu|hör nicht mehr zu|\
               nicht zuhören|nicht mehr zuhören|hör auf zuzuhören|hör auf mir zuzuhören",
        // "Na ja" and "ja, gleich" are none.
        yes: "ja bitte|ja danke|ja doch|aber ja|jawohl|jep|klar|na klar|aber klar|klar doch|alles klar|sicher|\
              aber sicher|natürlich|aber natürlich|selbstverständlich|gern|gerne|sehr gern|sehr gerne|in ordnung|\
              einverstanden|genau|richtig|stimmt|korrekt|auf jeden fall|unbedingt|mach das|mach es|mach's|mach mal|\
              tu es|tu das|nur zu|bestätigt|ich bestätige|das stimmt",
        go_on: "weiter|mach weiter|weitermachen|fortfahren|fahr fort",
        no: "nein|aber nein|nee|nö|nicht|noch nicht|jetzt nicht|nicht jetzt|bloß nicht|lieber nicht|besser nicht|\
             natürlich nicht|auf keinen fall|niemals|nie|warte|warte mal|warten|moment|moment mal|einen moment|\
             augenblick|einen augenblick|sekunde|eine sekunde|eine minute|gleich|später|nachher|lass es|lass das|\
             lass mal|mach das nicht|mach es nicht|tu das nicht|tu es nicht|nicht senden|nicht abschicken|\
             schick es nicht|schick das nicht",
        thanks: "danke|danke schön|dankeschön|danke sehr|vielen dank|super|toll|perfekt|prima|gut|sehr gut|schön|\
                 sehr schön|klasse|wunderbar|cool|gut gemacht|kein problem",
        please: "bitte|bitte schön|bitteschön|bitte sehr",
        before: "also|äh|ähm|hm|und|dann|nun|jetzt",
        fillers: "sofort",
        // "Zahl" and "Zahlen" are numbers.
        pays: "bezahl|bezahle|bezahlen|zahle|bezahl es|bezahl das|bezahle es|bezahle das|zahl es|zahl das|kauf es|\
               kauf das|kaufe es|kaufe das|bestell es|bestell das|mach die zahlung|bestätige die zahlung|\
               bestätige den kauf|bestätige die bestellung",
        done: "fertig|ist fertig|bin fertig|ich bin fertig|erledigt|ist erledigt|schon erledigt|gemacht|ist gemacht|\
               hab ich gemacht|ich hab's gemacht|geschafft",
    },
    Answers {
        language: Language::Italian,
        to_say: ToSay {
            yes: "Sì",
            no: "No",
            cancel: "“annulla”",
            pays: "“sì, paga”",
            done: "Fatto",
            leave: "Lascia",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "ferma|fermati|fermo|fermalo|ferma tutto|smettila|smetti|basta|basta così|lascia perdere|lascia stare",
        cancel: "annulla|annullare|annulla tutto|annullalo",
        mute: "silenzio|silenzia il microfono|disattiva il microfono|spegni il microfono|chiudi il microfono|\
               smetti di ascoltare|smettila di ascoltare|smetti di ascoltarmi|smettila di ascoltarmi|\
               non ascoltare|non ascoltarmi|non ascoltare più",
        // "Fallo" is a mistake in Spanish, and "assolutamente" alone can be a no.
        yes: "sì|ma sì|certo|ma certo|certo che sì|certamente|sicuro|sicuramente|va bene|d'accordo|esatto|esattamente|\
              giusto|corretto|proprio così|confermo|conferma|accetto|accetta|assolutamente sì|naturalmente|\
              vai pure|fai pure|procedi pure|volentieri",
        go_on: "continua|prosegui|procedi|vai|vai avanti|avanti",
        no: "no|ma no|non ancora|non ora|non adesso|non subito|certo che no|assolutamente no|meglio di no|aspetta|\
             aspetti|aspetta un attimo|aspetta un momento|un attimo|un momento|un secondo|un minuto|dopo|più tardi|\
             non farlo|non lo fare|non fare niente|non inviare|non inviarlo|non mandarlo|lascia",
        thanks: "grazie|grazie mille|molte grazie|bene|molto bene|benissimo|ottimo|perfetto|fantastico|bravo|brava|\
                 nessun problema",
        please: "per favore|per piacere|per cortesia|prego",
        before: "beh|allora|ecco|e|dunque|ora|adesso",
        // "Va bene così" can be "leave it so".
        fillers: "subito",
        pays: "paga|pagalo|pagala|paga pure|compra|compralo|comprala|fai il pagamento|conferma il pagamento|\
               procedi con il pagamento|conferma l'acquisto|conferma l'ordine",
        done: "fatto|è fatto|già fatto|ecco fatto|l'ho fatto|finito|ho finito|terminato|ho terminato",
    },
    Answers {
        language: Language::Portuguese,
        to_say: ToSay {
            yes: "Sim",
            no: "Não",
            cancel: "“cancela”",
            pays: "“sim, confirma o pagamento”",
            done: "Feito",
            leave: "Deixa",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "para|pare|parar|para com isso|pare com isso|basta|chega|já chega|deixa pra lá|deixa para lá|\
               deixa estar|esquece|esqueça",
        cancel: "cancela|cancelar|cancele|cancela isso|cancele isso|cancela tudo",
        mute: "silêncio|desliga o microfone|desligue o microfone|silencia o microfone|silencie o microfone|\
               desativa o microfone|desative o microfone|para de ouvir|pare de ouvir|para de me ouvir|\
               pare de me ouvir|para de escutar|pare de escutar|não escute|não escutes|não me escute|não ouça|\
               não ouças|não me ouça|não me ouças",
        yes: "sim|claro|claro que sim|com certeza|certamente|está bem|está bom|tá bom|tá bem|certo|isso mesmo|exato|\
              exatamente|correto|de acordo|combinado|pode|pode sim|faz isso|faça isso|confirmo|confirma|\
              confirme|confirmado|aceito|aceita|concordo",
        go_on: "continua|continue|pode continuar|siga|vai em frente|vá em frente|prossiga|avança|avance",
        no: "não|ainda não|agora não|por enquanto não|claro que não|melhor não|é melhor não|nunca|jamais|\
             de jeito nenhum|nem pensar|espera|espere|espera aí|espera um pouco|espere um pouco|um momento|um minuto|\
             um segundo|um instante|só um momento|só um minuto|só um segundo|depois|mais tarde|deixa|\
             não faças isso|não faça isso|não envies|não envie|não mandes|não mande",
        thanks: "obrigado|obrigada|muito obrigado|muito obrigada|valeu|ótimo|perfeito|muito bem|muito bom|legal|\
                 beleza|excelente|sem problema",
        please: "por favor|se faz favor|faz favor|por gentileza",
        before: "bom|bem|então|olha|e|agora",
        // "Já" would let a Spanish laugh through: "Ja, ja, claro." So would "este": "Ok, este…"
        fillers: "agora mesmo|tudo bem",
        pays: "paga|pague|pagar|compra|compre|comprar|faz o pagamento|faça o pagamento|confirma o pagamento|\
               confirme o pagamento|confirma a compra|confirme a compra",
        done: "feito|está feito|tá feito|já está|já está feito|já fiz|está pronto|já está pronto|terminei|\
               já terminei|acabei|já acabei",
    },
    Answers {
        language: Language::Dutch,
        to_say: ToSay {
            yes: "Ja",
            no: "Nee",
            cancel: "“annuleren”",
            pays: "“ja, betaal maar”",
            done: "Klaar",
            leave: "Laat het",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: true,
        stop: "stop maar|stop ermee|stop daarmee|stoppen|hou op|houd op|hou daarmee op|ophouden|op houden|genoeg|halt|\
               laat maar|laat maar zitten|vergeet het|vergeet het maar",
        cancel: "annuleer|annuleren|annuleer dat|annuleer het|anuliert",
        mute: "demp de microfoon|dempte microfoon|microfoon uit|microphone uit|microfoon uitzetten|\
               zet de microfoon uit|zet je microfoon uit|stop met luisteren|niet luisteren|niet meer luisteren|\
               luister niet|luister niet meer",
        yes: "ja graag|ja alsjeblieft|ja alstublieft|ja bedankt|ja dank je|ja hoor|jawel|jazeker|jep|zeker|\
              zeker weten|natuurlijk|tuurlijk|oké|akkoord|is goed|dat is goed|graag|heel graag|doe maar|doe het|\
              doe dat|doe het maar|doe dat maar|ga je gang|klopt|dat klopt|precies|inderdaad|juist|correct|dat mag|\
              ik bevestig",
        go_on: "ga door|ga verder|ga maar door|ga maar verder|doorgaan|verder",
        no: "nee|neen|nee hoor|nehor|niet|nog niet|niet nu|nu niet|niet doen|doe het niet|doe dat niet|doe maar niet|\
             liever niet|beter niet|natuurlijk niet|zeker niet|nooit|wacht|wacht even|wacht eens|moment|momentje|\
             een moment|een momentje|een seconde|een minuut|een ogenblik|straks|zo meteen|zometeen|niet versturen|\
             niet verzenden|stuur het niet|laat het",
        thanks: "bedankt|dank je|dank je wel|dankjewel|dank u|dank u wel|mooi|perfect|geweldig|super|goed|heel goed|\
                 prima|fijn|geen probleem",
        please: "alsjeblieft|alstublieft",
        before: "nou|en|dus|dan|nu",
        // "Is goed zo" can be "leave it so".
        fillers: "meteen",
        pays: "betaal|betaal het|betaal dat|betaal maar|betalen|koop het|koop dat|koop maar|bevestig de betaling|\
               bevestig de aankoop|plaats de bestelling",
        done: "klaar|is klaar|het is klaar|ik ben klaar|gedaan|is gedaan|het is gedaan|ik heb het gedaan|gebeurd|\
               het is gebeurd|gelukt|het is gelukt",
    },
    Answers {
        language: Language::Polish,
        to_say: ToSay {
            yes: "Tak",
            no: "Nie",
            cancel: "“anulować”",
            pays: "“tak, zapłać to”",
            done: "Gotowe",
            leave: "Zostaw",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "stój|zatrzymaj|zatrzymaj się|zatrzymaj to|przestań|dość|dosyć|wystarczy|starczy|nieważne|daj spokój",
        cancel: "anuluj|anuluj to|anuluito|anulować",
        mute: "wycisz się|wycisz mikrofon|wyłącz mikrofon|przestań słuchać|przestań mnie słuchać|nie słuchaj|\
               nie słuchaj mnie",
        // "No" alone is a yes here and a no nearly everywhere: it stays a no.
        yes: "tak|tak jest|no tak|jasne|no jasne|jasne że tak|pewnie|no pewnie|pewnie że tak|oczywiście|\
              oczywiście że tak|dobrze|no dobrze|dobra|no dobra|zgoda|zgadza się|w porządku|okej|zrób to|śmiało|\
              potwierdzam|akceptuję|dokładnie|dokładnie tak",
        go_on: "kontynuuj|dalej|idź dalej",
        no: "nie|jeszcze nie|nie teraz|teraz nie|lepiej nie|raczej nie|na pewno nie|oczywiście że nie|nigdy|\
             nie rób tego|czekaj|poczekaj|zaczekaj|poczekaj chwilę|chwila|chwilę|chwilkę|chwileczkę|moment|momencik|\
             sekunda|sekundę|później|potem|zostaw|zostaw to|nie wysyłaj|nie wysyłaj tego",
        thanks: "dzięki|wielkie dzięki|dziękuję|dziękuję bardzo|bardzo dziękuję|świetnie|super|idealnie|doskonale|\
                 fajnie|brawo|bardzo dobrze|nie ma problemu|nie ma sprawy",
        please: "proszę|proszę bardzo|poproszę",
        before: "więc|i|a|teraz|już",
        fillers: "od razu",
        pays: "zapłać|zapłać to|zapłać za to|kup|kup to|potwierdź płatność|potwierdź zakup|złóż zamówienie",
        done: "gotowe|już gotowe|zrobione|już zrobione|zrobiłem|zrobiłam|już zrobiłem|już zrobiłam|skończyłem|\
               skończyłam",
    },
    Answers {
        language: Language::Greek,
        to_say: ToSay {
            yes: "Ναι",
            no: "Όχι",
            cancel: "“ακύρωση”",
            pays: "“ναι, πλήρωσέ το”",
            done: "Έτοιμο",
            leave: "Άσε",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "σταμάτα|στα μάτια|σταμάτα το|σταμάτησε|σταματήστε|στοπ|φτάνει|αρκετά|άστο|άσ' το|ας το|άσε το|ξέχνα το|\
               ξέχασέ το",
        cancel: "ακύρωση|ακύρωσε|ακύρωσέ το|άκυρο",
        mute: "κλείσε το μικρόφωνο|απενεργοποίησε το μικρόφωνο|σίγαση μικροφώνου|σταμάτα να ακούς|\
               σταμάτα να με ακούς|μην ακούς|μη με ακούς|μην με ακούς",
        yes: "ναι|μάλιστα|βέβαια|βεβαίως|φυσικά|σίγουρα|ασφαλώς|εντάξει|οκ|οκέι|σωστά|ακριβώς|σύμφωνοι|συμφωνώ|κάν' το|\
              κάντο|κάνε το|επιβεβαιώνω",
        go_on: "συνέχισε|συνεχίστε|προχώρα|προχωρήστε",
        no: "όχι|όχι ακόμα|όχι ακόμη|ακόμα όχι|όχι τώρα|τώρα όχι|φυσικά όχι|καλύτερα όχι|μη|μην|μην το κάνεις|ποτέ|\
             περίμενε|περιμένετε|περίμενε λίγο|μια στιγμή|μισό λεπτό|ένα λεπτό|ένα δευτερόλεπτο|αργότερα|μετά|άσε|\
             μην το στείλεις",
        thanks: "ευχαριστώ|σε ευχαριστώ|σας ευχαριστώ|ευχαριστώ πολύ|ωραία|πολύ ωραία|τέλεια|μπράβο|καλά|πολύ καλά|\
                 κανένα πρόβλημα",
        please: "παρακαλώ|σε παρακαλώ|σας παρακαλώ",
        before: "ε|λοιπόν|και|τώρα",
        fillers: "αμέσως",
        // "Πλήρωσε" alone is "they paid", too.
        pays: "πλήρωσέ το|αγόρασέ το|κάνε την πληρωμή|κάνε την αγορά|επιβεβαίωσε την πληρωμή|επιβεβαίωσε την αγορά",
        done: "έτοιμο|είναι έτοιμο|έτοιμος|έτοιμη|το έκανα|τελείωσα|τελείωσε",
    },
    Answers {
        language: Language::Arabic,
        to_say: ToSay {
            yes: "نعم",
            no: "لا",
            cancel: "“إلغاء”",
            pays: "“نعم، ادفع”",
            done: "تم",
            leave: "اتركه",
        },
        needs_marks: false,
        runs_on: false,
        says_ja: false,
        stop: "توقف|توقفي|وقف|قف|أوقف|أوقف ذلك|كفى|يكفي|ستوب|انس الأمر|انسى الأمر",
        cancel: "إلغاء|ألغ|ألغي|ألغه|ألغ ذلك",
        mute: "اكتم الميكروفون|أغلق الميكروفون|أطفئ الميكروفون|أطفأ الميكروفون|أوقف الميكروفون|توقف عن الاستماع|\
               لا تستمع|لا تستمع إلي",
        // "ماشي" is a yes in Egypt and a no in Morocco, and "أجل" is also "put it off".
        yes: "نعم|أيوه|أيوة|أكيد|طبعا|بالطبع|بالتأكيد|موافق|موافقة|أوافق|حسنا|صحيح|بالضبط|افعل ذلك|تفضل|تفضلي|أوكي",
        go_on: "استمر|استمري|أكمل|أكملي|تابع|تابعي|واصل",
        no: "لا|كلا|ليس بعد|ليس الآن|بالطبع لا|طبعا لا|لا تفعل|لا تفعل ذلك|أبدا|انتظر|انتظري|لحظة|لحظة واحدة|دقيقة|\
             دقيقة واحدة|ثانية|ثانية واحدة|لاحقا|فيما بعد|لا ترسل|لا ترسله|لا ترسلها|اتركه|اتركها",
        thanks: "شكرا|شكرا لك|شكرا جزيلا|ممتاز|رائع|جيد|جيد جدا|أحسنت|تمام|لا مشكلة",
        please: "من فضلك|لو سمحت|رجاء|أرجوك",
        before: "طيب|إذن|يعني|الآن",
        fillers: "فورا|حالا",
        pays: "ادفع|ادفعه|ادفعها|اشتره|اشترها|أكد الدفع|أكد الشراء|أكد الطلب|قم بالدفع|أتمم الدفع",
        done: "تم|تم ذلك|انتهيت|لقد انتهيت|فعلت|فعلت ذلك|فعلتها|جاهز",
    },
    Answers {
        language: Language::Japanese,
        to_say: ToSay {
            yes: "はい",
            no: "いいえ",
            cancel: "“キャンセル”",
            pays: "“はい、払って”",
            done: "できました",
            leave: "やめておく",
        },
        needs_marks: true,
        runs_on: true,
        says_ja: false,
        stop: "止めて|止めてください|とめて|とめてください|やめて|やめてください|もうやめて|止めろ|やめろ|止まって|\
               止まれ|とまれ|ストップ|停止|停止して|停止してください|中止|中止して|中止してください|もういい|\
               もういいです|何でもない|なんでもない",
        cancel: "キャンセル|キャンセルして|キャンセルしてください|取り消し|取り消して|取り消してください|取消",
        mute: "マイクを切って|マイクを切ってください|マイクをオフにして|マイクをオフにしてください|マイクオフ|\
               マイクをミュートして|マイクをミュートにして|聞かないで|聞かないでください|聞くのをやめて",
        yes: "はい|ええ|そうです|そうして|そうしてください|いいですよ|オッケー|オッケーです|オーケー|オーケーです|\
              okです|もちろん|もちろんです|やって|やってください|その通り|その通りです|どうぞ|ぜひ|それでいい|\
              それでいいです|賛成|賛成です|はい いいよ|うん いいよ",
        // "Please do" is how many say yes to a question. Behind a request it approves nothing.
        go_on: "続けて|続けてください|続行|続行して|続行してください|進めて|進めてください|お願いします",
        no: "いいえ|いえ|いや|いやだ|いやです|嫌だ|嫌です|だめ|だめだ|だめです|ダメ|ダメだ|ダメです|駄目|駄目です|まだ|\
             まだです|まだだめ|今はまだ|今はだめ|今はダメ|待って|待ってください|ちょっと待って|ちょっと待ってください|\
             しないで|しないでください|やらないで|やらないでください|違う|違います|後で|あとで|後にして|いらない|\
             いりません|送らないで|送らないでください|送信しないで|送信しないでください|いや いいよ|いや いいです|\
             いいえ 大丈夫です|いえ 大丈夫です|いいえ 結構です|いえ 結構です|もう結構です|やめておく|やめておきます",
        // "うん" is how a hum is written down.
        thanks: "ありがとう|ありがとうございます|どうもありがとう|どうもありがとうございます|どうも|いいね|すごい|\
                 最高|完璧|完璧です|素晴らしい|問題ない|問題ありません|うん",
        please: "お願いします|お願い|お願いいたします|ください",
        before: "ええと|えっと|えーと|あの|じゃあ|では|まあ|あ|あー|今|それで|これで",
        // "いいよ", "大丈夫です" and "結構です" are a yes for one and "no, thanks" for another, so
        // they are only there with what tells which.
        fillers: "いいです|今すぐ",
        pays: "払って|払ってください|支払って|支払ってください|支払いをして|支払いをしてください|購入して|\
               購入してください|買って|買ってください|注文して|注文してください|決済して|決済してください",
        done: "できました|できた|もうできました|もうできた|終わりました|終わった|もう終わりました|\
               もう終わった|完了|完了です|完了しました|済みました|やりました",
    },
    Answers {
        language: Language::Korean,
        to_say: ToSay {
            yes: "네",
            no: "아니요",
            cancel: "“취소해 주세요”",
            pays: "“네, 결제해 주세요”",
            done: "다 했어요",
            leave: "그냥 둬요",
        },
        needs_marks: false,
        runs_on: true,
        says_ja: false,
        stop: "멈춰|멈추어|멈춰 줘|멈춰요|멈춰 주세요|멈추세요|그만|이제 그만|그만해|그만해 줘|그만해 주세요|\
               그만하세요|그만둬|그만 더|정지|중지|중지해|중지해 줘|중단|중단해|중단해 줘|스톱|스탑",
        cancel: "취소|취소해|취소해 줘|취소해 주세요|취소하세요",
        mute: "마이크 꺼|마이크 꺼 줘|마이크 꺼 주세요|마이크 음소거|마이크 음소거해 줘|듣지 마|듣지 마세요|그만 들어",
        // "그럼" alone is "then", too.
        yes: "네|네네|넵|예|응|그래|그래요|그렇게 해|그렇게 해 줘|그렇게 해 주세요|좋아|좋아요|좋습니다|맞아|맞아요|\
              맞습니다|물론|물론이죠|물론입니다|그럼요|당연하지|당연하죠|해 줘|해 주세요|하세요|오케이|확인|동의해|\
              동의합니다",
        go_on: "계속|계속해|계속해 줘|계속해 주세요|계속하세요|진행해|진행해 줘|진행해 주세요|진행하세요",
        no: "아니|아니요|아니오|아뇨|아니야|아니에요|아닙니다|안 돼|안 돼요|안 됩니다|하지 마|하지 마세요|아직|\
             아직 아니야|아직 아니에요|아직 안 돼|아직 안 돼요|나중에|이따가|잠깐|잠깐만|잠깐만요|잠시만|잠시만요|\
             기다려|기다려 줘|기다려 주세요|싫어|싫어요|실어|필요 없어|필요 없어요|보내지 마|보내지 마세요|아니 괜찮아|\
             아니 괜찮아요|아니요 괜찮아요|아니요 괜찮습니다|그냥 둬|그냥 둬요|그냥 두세요",
        thanks: "고마워|고마워요|고맙습니다|감사합니다|감사해요|잘했어|잘했어요|최고|최고야|완벽해|완벽해요|문제없어|\
                 문제없어요|음|흠",
        please: "부탁해|부탁해요|부탁합니다|부탁드려요|부탁드립니다|제발",
        before: "어|음|자|아|그럼|그러면|저기|지금",
        // "괜찮아요" is "fine" for one and "no, thanks" for another, behind a "네" as well.
        fillers: "바로",
        pays: "결제해|결제해 줘|결제해 주세요|결제하세요|지불해|지불해 줘|지불해 주세요|구매해|구매해 줘|\
               구매해 주세요|주문해|주문해 줘|주문해 주세요",
        done: "다 했어|다 했어요|다 했습니다|했어|했어요|했습니다|완료|완료했어요|완료했습니다|끝났어|끝났어요|끝났습니다",
    },
    Answers {
        language: Language::Chinese,
        to_say: ToSay {
            yes: "好的",
            no: "不要",
            cancel: "“取消”",
            pays: "“好的，确认付款”",
            done: "完成了",
            leave: "不用了",
        },
        needs_marks: false,
        runs_on: true,
        says_ja: false,
        stop: "停|听|聽|停止|停下|停下来|停下來|听下来|聽下來|停一下|听一下|聽一下|快停|请停止|請停止|别动|別動|别懂|\
               別懂|住手|够了|夠了|算了|算了吧",
        cancel: "取消|取消吧|请取消|請取消|轻取消|輕取消",
        mute: "关闭麦克风|關閉麥克風|关掉麦克风|關掉麥克風|关调麦克风|關調麥克風|把麦克风关掉|把麥克風關掉|关麦|關麥|\
               麦克风静音|麥克風靜音|麦克风景音|麥克風景音|别听了|別聽了|不要听了|不要聽了",
        yes: "是|是的|是啊|对|對|对的|對的|对啊|對啊|好|好的|好啊|好呀|好吧|行|行啊|可以|可以的|当然|當然|当然可以|\
              當然可以|没错|沒錯|确定|確定|确认|確認|同意|我同意|正确|正確|做吧",
        go_on: "继续|繼續|继续吧|繼續吧|请继续|請繼續",
        no: "不|不是|不是的|不要|不用|不用了|不必|不行|不可以|不对|不對|不好|不需要|别|別|先别|先別|先不要|先不用|\
             还没|還沒|还没有|還沒有|还不行|還不行|现在不要|現在不要|现在不行|現在不行|当然不|當然不|等等|等一下|\
             等一等|稍等|稍等一下|慢着|慢著|待会儿|待會兒|晚点|晚點|以后再说|以後再說|别发|別發|不要发|不要發|\
             别发送|別發送|不要发送|不要發送",
        // "嗯" is how a hum is written down.
        thanks: "谢谢|謝謝|谢谢你|謝謝你|谢谢您|謝謝您|多谢|多謝|感谢|感謝|太好了|很好|非常好|不错|不錯|太棒了|完美|\
                 没问题|沒問題|没事|沒事|嗯|嗯嗯",
        please: "请|請|拜托|拜託|麻烦你|麻煩你",
        before: "嗯|啊|哦|那|呃|现在|現在",
        // "就这样" can be "that is all", and "马上" what they say to somebody who waits for them.
        fillers: "立刻|立即",
        pays: "付款|付款吧|付钱|付錢|付钱吧|付錢吧|支付|支付吧|购买|購買|买吧|買吧|确认付款|確認付款|确认支付|\
               確認支付|确认购买|確認購買|下单|下單|下单吧|下單吧",
        done: "完成|完成了|已完成|已经完成|已經完成|好了|已经好了|已經好了|弄好了|做好了|搞定|搞定了",
    },
    Answers {
        language: Language::Vietnamese,
        to_say: ToSay {
            yes: "Có",
            no: "Không",
            cancel: "“hủy đi”",
            pays: "“có, thanh toán đi”",
            done: "Xong rồi",
            leave: "Bỏ qua",
        },
        needs_marks: true,
        runs_on: false,
        says_ja: false,
        stop: "dừng|dừng lại|dừng lại đi|dừng ngay|ngừng|ngừng lại|ngừng lại đi|thôi|thôi đi|đủ rồi|bỏ đi",
        cancel: "hủy|huỷ|hủy bỏ|huỷ bỏ|hủy đi|huỷ đi",
        mute: "tắt mic|tắt mít|tắt mic đi|tắt micro|tắt micro đi|các micro đi|tắt micrô|tắt micrô đi|đừng nghe|\
               đừng nghe nữa|đừng nghe tôi nữa|ngừng nghe",
        yes: "có|vâng|đúng|đúng rồi|đúng vậy|phải|phải rồi|được|được chứ|đồng ý|tôi đồng ý|chắc chắn|chắc chắn rồi|\
              tất nhiên|tất nhiên rồi|dĩ nhiên|dĩ nhiên rồi|làm đi|cứ làm đi|xác nhận|chính xác",
        go_on: "tiếp tục|tiếp tục đi|cứ tiếp tục|cứ tiếp tục đi|tiếp đi",
        no: "không|không phải|không cần|không cần đâu|không được|không muốn|không đâu|không bao giờ|đừng|đừng làm|\
             đừng làm vậy|chưa|chưa được|chưa đâu|khoan|khoan đã|đợi|đợi đã|đợi chút|đợi một chút|chờ|chờ đã|\
             chờ chút|chờ một chút|để sau|lát nữa|tất nhiên là không|dĩ nhiên là không|đừng gửi|bỏ qua|bỏ qua đi",
        // "Ừ" is how a hum is written down, and "dạ" says no more than "I hear you".
        thanks: "cảm ơn|cám ơn|cảm ơn bạn|cám ơn bạn|cảm ơn nhiều|cám ơn nhiều|tốt|tốt lắm|rất tốt|tuyệt|tuyệt vời|\
                 hoàn hảo|không sao|không sao đâu|không có gì|ừ|ừm|dạ",
        please: "làm ơn|xin|xin vui lòng|vui lòng|giúp tôi|nhé|nha|ạ",
        before: "dạ|ừ|ừm|à|thì|vậy|vậy thì|và|bây giờ",
        // "Được rồi" can be "that is enough".
        fillers: "được rồi|ngay|ngay bây giờ|đi|luôn",
        pays: "thanh toán|thanh toán đi|cứ thanh toán đi|trả tiền|trả tiền đi|mua đi|mua nó|mua nó đi|\
               xác nhận thanh toán|đặt hàng|đặt hàng đi",
        done: "xong|xong rồi|đã xong|đã xong rồi|làm xong rồi|tôi làm xong rồi|hoàn thành|đã hoàn thành",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unicode::{lower_without_marks, nfkc};

    /// What means the same in a row: a yes to what waits is a yes, and what stops is a no.
    fn meanings(row: &Answers) -> [(&'static str, Vec<&'static str>); 6] {
        [
            ("yes", vec![row.yes, row.go_on]),
            ("no", vec![row.stop, row.cancel, row.no]),
            ("mute", vec![row.mute]),
            ("thanks", vec![row.thanks]),
            ("pay", vec![row.pays]),
            ("done", vec![row.done]),
        ]
    }

    #[test]
    fn a_word_means_the_same_wherever_it_is_one() {
        let mut known: Vec<(bool, String, &str, Language)> = vec![];
        for row in &ANSWERS {
            for (meaning, cells) in meanings(row) {
                for way in cells.iter().flat_map(|cell| cell.split('|')) {
                    // All that is said is read without its marks, and with them for these.
                    let read = if row.needs_marks {
                        nfkc(way)
                    } else {
                        lower_without_marks(way)
                    };
                    known.push((row.needs_marks, read, meaning, row.language));
                }
            }
        }
        assert!(known.len() > 1000);
        known.sort();
        for pair in known.windows(2) {
            let [(marks, word, means, here), (same_marks, same_word, other, there)] = pair else {
                unreachable!("they come in pairs");
            };
            assert!(
                (marks, word) != (same_marks, same_word) || means == other,
                "“{word}” is {means} in {here:?}, and {other} in {there:?}"
            );
        }
    }

    #[test]
    fn every_language_that_it_hears_has_a_row_but_the_two_with_patterns() {
        assert_eq!(ANSWERS.each_ref().map(|row| row.language), Language::ALL[2..]);
        assert_eq!(Language::ALL[..2], [Language::English, Language::Spanish]);
    }

    #[test]
    fn every_cell_has_words_and_none_of_them_twice() {
        for row in &ANSWERS {
            let more = [row.please, row.before, row.fillers].map(|cell| ("more", vec![cell]));
            for (_, cells) in meanings(row).into_iter().chain(more) {
                let mut ways: Vec<&str> = cells.iter().flat_map(|cell| cell.split('|')).collect();
                assert!(ways.iter().all(|way| !way.is_empty() && way.trim() == *way), "{ways:?}");
                let all = ways.len();
                ways.sort_unstable();
                ways.dedup();
                assert_eq!(ways.len(), all, "{:?}: {ways:?}", row.language);
            }
        }
    }
}
