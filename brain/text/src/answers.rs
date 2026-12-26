//! What people say to stop Dardo and to answer it, in the languages that it hears: a row for
//! each, and a cell for each meaning. The ears ask the table for what stops, and the gate for
//! what is a yes, a no or thanks, and whether they want to be asked at all.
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
    /// To what goes by itself. A stop will do: it ends that as well.
    pub cancel: &'static str,
    /// To money.
    pub pays: &'static str,
    /// To what only they can do: it is done.
    pub done: &'static str,
    /// The same: they do not want to do it. A no, and never a stop of everything else.
    pub leave: &'static str,
}

static IN_ENGLISH: ToSay = ToSay {
    yes: "Yes",
    no: "No",
    cancel: "cancel",
    pays: "yes, pay",
    done: "Done",
    leave: "Leave it",
};
static IN_SPANISH: ToSay = ToSay {
    yes: "Sí",
    no: "No",
    cancel: "cancela",
    pays: "sí, paga",
    done: "Ya está",
    leave: "Déjalo",
};
/// Its row has the signs of the mainland.
pub static IN_TRADITIONAL_CHINESE: ToSay = ToSay {
    yes: "好的",
    no: "不要",
    cancel: "取消",
    pays: "好的，確認付款",
    done: "完成了",
    leave: "不用了",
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
    /// It says what goes out, and is a yes to messages and to a line that sends. When nothing waits it is a request.
    /// Nothing is here that is for who talks, as "schick mir das".
    pub sends: &'static str,
    /// A yes to this and to all that they are asked from now on. "Ja, alles" is not here, which
    /// answers one question, nor "accept all", which is on a button.
    pub yes_to_all: &'static str,
    /// They want no more questions. The Japanese word for "ask" is the one for "listen", so
    /// there it is only what nobody can say of the ears.
    pub ask_no_more: &'static str,
    /// They want to be asked before it is done, or from now on again. A sentence may end with it.
    pub ask_first: &'static str,
    /// The same in two halves, and either comes first. One is this, or any of those.
    pub ask_me: &'static str,
    /// The other one is this with what it does then, a few words apart: "before you… send".
    /// Where the words run on, it stands behind that.
    pub before_you: &'static str,
    pub act: &'static str,
    /// Between what they ask for and that they want to be asked first.
    pub but: &'static str,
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
            cancel: "annuler",
            pays: "oui, effectue le paiement",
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
        sends: "envoie|envoie-le|envoie-la|envoie-les|envoie tout|envoie-les tous|envoie-les toutes|envoyez-le|\
                envoyez-la|envoyez-les|tu peux l'envoyer|tu peux les envoyer",
        yes_to_all: "oui à tout|oui à tous|oui à toutes|oui pour tout|je dis oui à tout|d'accord pour tout|\
                     d'accord avec tout|je suis d'accord avec tout",
        ask_no_more: "ne me demande plus|ne me demandez plus|ne me demande plus rien|ne me le demande plus|\
                      ne me redemande plus|ne demande plus|ne demande plus rien|me demande plus|\
                      ne me demande pas|ne me demande rien|ne me demande pas à chaque fois|\
                      ne me pose plus de questions|ne me pose plus de question|ne pose plus de questions|\
                      plus besoin de me demander|pas besoin de me demander|tu n'as plus besoin de me demander|\
                      tu n'as pas besoin de me demander|arrête de me demander|arrêtez de me demander|\
                      arrête de demander|arrête de me poser des questions|arrête de poser des questions|\
                      cesse de me demander|fais-le sans me demander|fais-le sans demander|\
                      fais tout sans me demander|sans me demander",
        ask_first: "demande-moi d'abord|demandez-moi d'abord|demande-moi avant|demandez-moi avant|\
                    demande-le-moi d'abord|demande-le-moi avant|demande d'abord|demande avant|\
                    d'abord demande-moi|demande-moi toujours|demande-moi toujours avant|demande toujours avant|\
                    demande-moi à chaque fois|demande-moi à nouveau|demande-moi de nouveau|\
                    recommence à me demander|demande-moi la permission|demande-moi l'autorisation|\
                    demande-moi confirmation|demande ma permission|demande mon accord|attends mon accord|\
                    attends mon feu vert|attends mon ok|attends ma confirmation|attends que je dise oui|\
                    préviens-moi avant|consulte-moi avant|consulte-moi d'abord|montre-le-moi avant|\
                    montre-le-moi d'abord|montre-moi avant|laisse-moi relire avant|laisse-moi vérifier avant|\
                    laisse-moi voir avant|pas sans me demander|rien sans me demander|rien sans mon accord|\
                    ne fais rien sans me demander|ne fais rien sans mon accord|n'envoie rien sans me demander|\
                    n'envoie rien sans mon accord|ne l'envoie pas sans me demander|\
                    ne l'envoie pas sans mon accord|ne supprime rien sans me demander|\
                    n'efface rien sans me demander",
        ask_me: "demande-moi|demandez-moi|demande-le-moi|demande|demande confirmation|préviens-moi|\
                 consulte-moi|montre-le-moi|montre-moi|montre-moi le message",
        before_you: "avant|avant de|avant que tu",
        act: "envoyer|d'envoyer|l'envoyer|envoies|l'envoies|supprimer|effacer|d'effacer|l'effacer|fermer|\
              publier|répondre|faire|agir|d'agir|modifier|changer",
        but: "mais",
        done: "c'est fait|fait|je l'ai fait|c'est terminé|terminé|j'ai terminé|c'est fini|fini|j'ai fini|c'est coché|\
               voilà",
    },
    Answers {
        language: Language::German,
        to_say: ToSay {
            yes: "Ja",
            no: "Nein",
            cancel: "stopp",
            pays: "ja, bezahlen",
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
        sends: "schick es|schick sie|schick ihn|schick es ab|schick sie ab|schick ihn ab|schick alle ab|\
                schicke es ab|schicke sie ab|sende es|sende sie|abschicken|absenden|du kannst es abschicken|\
                du kannst sie abschicken",
        yes_to_all: "ja zu allem|ja zu allen|ja für alles|ja auf alles|ja bei allem|zu allem ja|\
                     ich sag ja zu allem|ich sage ja zu allem|mit allem einverstanden|\
                     ich bin mit allem einverstanden|einverstanden mit allem",
        ask_no_more: "frag nicht mehr|frage nicht mehr|frag mich nicht mehr|frage mich nicht mehr|\
                      frag nicht mehr nach|frag nicht|frag mich nicht|frag nicht nach|frag nichts mehr|\
                      frag mich nichts mehr|nicht mehr fragen|nicht fragen|frag nicht jedes mal|\
                      frag mich nicht jedes mal|frag nicht immer|frag mich nicht immer|frag nie wieder|\
                      frag mich nie wieder|du musst nicht mehr fragen|du musst mich nicht mehr fragen|\
                      du musst nicht fragen|du musst mich nicht fragen|du brauchst nicht mehr zu fragen|\
                      du brauchst mich nicht mehr zu fragen|hör auf zu fragen|hör auf mich zu fragen|\
                      keine fragen mehr|stell keine fragen mehr|mach es ohne zu fragen|mach das ohne zu fragen|\
                      mach alles ohne zu fragen|ohne zu fragen|ohne mich zu fragen",
        ask_first: "frag mich vorher|frage mich vorher|frag mich bitte vorher|frag mich zuerst|\
                    frag mich bitte zuerst|frag mich erst|frag mich bitte erst|frag mich davor|frag vorher|\
                    frage vorher|frag vorher nach|frag zuerst|frag erst|vorher fragen|zuerst fragen|\
                    erst fragen|frag mich immer|frag mich immer vorher|frag mich immer zuerst|\
                    frag immer vorher|frag mich jedes mal|frag mich jedes mal vorher|frag mich wieder|\
                    frag wieder|frag mich ab jetzt wieder|ich will vorher gefragt werden|\
                    ich möchte vorher gefragt werden|hol vorher meine erlaubnis|warte auf mein okay|\
                    warte auf mein ok|warte auf mein ja|warte auf meine bestätigung|warte auf meine erlaubnis|\
                    warte bis ich ja sage|sag mir vorher bescheid|gib mir vorher bescheid|zeig es mir vorher|\
                    zeig es mir erst|zeig es mir zuerst|zeig mir das vorher|lass mich vorher drüberschauen|\
                    lass mich vorher drüberlesen|nicht ohne mich zu fragen|nichts ohne mich zu fragen|\
                    nichts ohne mein okay|nichts ohne meine erlaubnis|schick nichts ohne mich zu fragen|\
                    schick es nicht ohne mich zu fragen|sende nichts ohne mich zu fragen|\
                    lösch nichts ohne mich zu fragen|mach nichts ohne mich zu fragen|\
                    tu nichts ohne mich zu fragen|schick nichts ohne mein okay|mach nichts ohne mein okay|\
                    mach nichts ohne meine erlaubnis",
        ask_me: "frag mich|frage mich|frag|frag nach|sag mir bescheid|gib mir bescheid|sag bescheid|\
                 zeig es mir|zeig mir die nachricht",
        before_you: "bevor|bevor du|ehe du|vor dem",
        act: "schickst|abschickst|verschickst|sendest|absendest|versendest|löschst|machst|tust|veröffentlichst|\
              postest|schließt|antwortest|änderst|rausgeht|senden|abschicken|absenden|verschicken|löschen",
        but: "aber",
        done: "fertig|ist fertig|bin fertig|ich bin fertig|erledigt|ist erledigt|schon erledigt|gemacht|ist gemacht|\
               hab ich gemacht|ich hab's gemacht|geschafft",
    },
    Answers {
        language: Language::Italian,
        to_say: ToSay {
            yes: "Sì",
            no: "No",
            cancel: "annulla",
            pays: "sì, paga",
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
        sends: "invia|invialo|inviala|inviali|inviale|invia tutto|invia pure|mandalo|mandala|mandali|mandale|\
                manda pure|puoi inviarlo|puoi inviarla|puoi inviarli|puoi inviarle",
        yes_to_all: "sì a tutto|sia tutto|sì per tutto|sì a tutti|sì a tutte|dico sì a tutto|dico sia tutto|\
                     d'accordo su tutto|sono d'accordo su tutto|d'accordo con tutto",
        ask_no_more: "non chiedermelo più|non chiedermelo|non chiedermelo ogni volta|non me lo chiedere più|\
                      non me lo chiedere|non chiedermi più|non chiedermi più niente|non chiedermi più nulla|\
                      non chiedermi niente|non chiedere più|non chiedere più niente|non chiedere|\
                      smetti di chiedermelo|smettila di chiedermelo|smetti di chiedere|smettila di chiedere|\
                      smettila di farmi domande|smetti di farmi domande|basta domande|basta con le domande|\
                      non farmi più domande|non fare più domande|niente più domande|fai senza chiedermelo|\
                      fallo senza chiedermelo|fallo senza chiedere|fai tutto senza chiedermelo|\
                      fai tutto senza chiedere|senza chiedermelo|senza chiedere|non serve chiedermelo|\
                      non serve che me lo chiedi|non c'è bisogno di chiedermelo|non devi più chiedermelo|\
                      non devi chiedermelo",
        ask_first: "prima chiedimelo|prima chiedi|prima chiedimi|prima chiedi a me|chiedimelo prima|\
                    chiedi prima|chiedi prima a me|chiedimi prima|chiedimelo sempre|chiedimelo sempre prima|\
                    chiedi sempre prima|chiedimelo ogni volta|chiedimelo di nuovo|ricomincia a chiedermelo|\
                    chiedimi conferma|chiedimi sempre conferma|chiedimi prima conferma|prima chiedimi conferma|\
                    chiedimi il permesso|chiedimi prima il permesso|prima chiedimi il permesso|\
                    aspetta il mio ok|aspetta il mio sì|aspetta la mia conferma|aspetta che ti dica di sì|\
                    avvisami prima|prima avvisami|fammelo vedere prima|prima fammelo vedere|fammi vedere prima|\
                    prima fammi vedere|fammi controllare prima|prima fammi controllare|non senza chiedermelo|\
                    niente senza chiedermelo|niente senza il mio permesso|non fare niente senza chiedermelo|\
                    non fare nulla senza chiedermelo|non fare niente senza il mio permesso|\
                    non inviare niente senza chiedermelo|non inviare nulla senza chiedermelo|\
                    non inviarlo senza chiedermelo|non mandare niente senza chiedermelo|\
                    non mandarlo senza chiedermelo|non cancellare niente senza chiedermelo|\
                    non eliminare niente senza chiedermelo",
        ask_me: "chiedimelo|chiedimi|chiedi|chiedi a me|chiedi conferma|avvisami|dimmelo|consultami|\
                 fammelo vedere|fammi vedere|fammelo controllare|fammi controllare",
        before_you: "prima di|prima che tu|prima che",
        act: "inviare|inviarlo|inviarla|mandare|mandarlo|mandarla|spedire|spedirlo|cancellare|cancellarlo|\
              eliminare|eliminarlo|chiudere|pubblicare|pubblicarlo|rispondere|fare|farlo|agire|modificare|\
              cambiare|invii|mandi",
        but: "ma|però",
        done: "fatto|è fatto|già fatto|ecco fatto|l'ho fatto|finito|ho finito|terminato|ho terminato",
    },
    Answers {
        language: Language::Portuguese,
        to_say: ToSay {
            yes: "Sim",
            no: "Não",
            cancel: "cancela",
            pays: "sim, confirma o pagamento",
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
        go_on: "continua|continue|pode continuar|siga|segue|segue em frente|vai em frente|vá em frente|prossiga|\
                avança|avance",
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
        sends: "envia|envie|envia-o|envia-a|envia-os|envia-as|envie-o|envie-a|envie-os|envie-as|envia todas|\
                envia todos|manda|mande|manda todas|manda todos|pode enviar|pode mandar|podes enviar|podes mandar",
        yes_to_all: "sim para tudo|sim pra tudo|sim a tudo|sina tudo|sim em tudo|sim para todos|sim para todas|\
                     sim a todos|sim a todas|digo sim para tudo|digo sim a tudo|digo que sim a tudo|\
                     concordo com tudo|de acordo com tudo",
        ask_no_more: "não me pergunta mais|não me pergunte mais|não me perguntes mais|\
                      não me pergunta mais nada|não me pergunte mais nada|não me perguntes mais nada|\
                      não me pergunta|não me pergunte|não me perguntes|não me pergunta toda hora|\
                      não me pergunte toda hora|não me pergunta toda vez|não me pergunte toda vez|\
                      não me perguntes sempre|não pergunta mais|não pergunte mais|não perguntes mais|\
                      não precisa mais perguntar|não precisa mais me perguntar|não precisa perguntar|\
                      não precisa me perguntar|já não precisas de perguntar|já não precisas de me perguntar|\
                      não precisas de perguntar|não precisas de me perguntar|não é preciso perguntar|\
                      escusas de perguntar|escusas de me perguntar|para de perguntar|para de me perguntar|\
                      pare de perguntar|pare de me perguntar|deixa de perguntar|deixa de me perguntar|\
                      chega de perguntas|não faça mais perguntas|não faças mais perguntas|\
                      não me faça mais perguntas|não me faças mais perguntas|pode fazer sem perguntar|\
                      podes fazer sem perguntar|pode fazer tudo sem perguntar|podes fazer tudo sem perguntar|\
                      faz sem perguntar|faz sem me perguntar|faça sem perguntar|faça sem me perguntar|\
                      faz tudo sem perguntar|faz tudo sem me perguntar|sem perguntar|sem me perguntar",
        ask_first: "me pergunta antes|me pergunte antes|me pergunta primeiro|me pergunte primeiro|\
                    pergunta-me antes|pergunte-me antes|pergunta-me primeiro|pergunte-me primeiro|\
                    pergunta antes|pergunte antes|pergunta primeiro|pergunte primeiro|antes me pergunta|\
                    antes me pergunte|primeiro me pergunta|primeiro me pergunte|antes pergunta-me|\
                    primeiro pergunta-me|me pergunta sempre|me pergunte sempre|sempre me pergunta|\
                    sempre me pergunte|sempre me pergunta antes|sempre me pergunte antes|pergunta-me sempre|\
                    pergunta-me sempre antes|me pergunta toda vez|me pergunte toda vez|me pergunta de novo|\
                    me pergunte de novo|pergunta-me outra vez|pergunta-me de novo|volta a perguntar|\
                    volte a perguntar|volta a me perguntar|volta a perguntar-me|me pede permissão|\
                    me peça permissão|pede-me permissão|peça-me permissão|pede-me autorização|\
                    me pede confirmação|me peça confirmação|pede-me confirmação|peça-me confirmação|\
                    espera o meu ok|espera meu ok|espera pelo meu ok|espere o meu ok|espere meu ok|\
                    espera a minha confirmação|espera minha confirmação|espera pela minha confirmação|\
                    me avisa antes|me avise antes|avisa-me antes|me mostra antes|me mostre antes|\
                    mostra-me antes|me mostra primeiro|mostra-me primeiro|deixa eu ver antes|\
                    deixa-me ver antes|não sem me perguntar|nada sem me perguntar|nada sem a minha permissão|\
                    nada sem minha permissão|nada sem a minha autorização|não faz nada sem me perguntar|\
                    não faça nada sem me perguntar|não faças nada sem me perguntar|\
                    não envia nada sem me perguntar|não envie nada sem me perguntar|\
                    não envies nada sem me perguntar|não manda nada sem me perguntar|\
                    não mande nada sem me perguntar|não mandes nada sem me perguntar|\
                    não apaga nada sem me perguntar|não apague nada sem me perguntar|\
                    não apagues nada sem me perguntar",
        ask_me: "me pergunta|me pergunte|pergunta-me|pergunte-me|pergunta|pergunte|me avisa|me avise|avisa-me|\
                 avise-me|me mostra|me mostre|mostra-me|mostre-me|me consulta|consulta-me|deixa eu ver|\
                 deixa-me ver",
        before_you: "antes de|antes que",
        act: "enviar|enviares|enviá-lo|mandar|mandares|apagar|apagares|excluir|eliminar|deletar|fechar|\
              fechares|publicar|publicares|postar|responder|responderes|fazer|fazeres|agir|mudar|alterar",
        but: "mas|porém",
        done: "feito|está feito|tá feito|já está|já está feito|já fiz|está pronto|já está pronto|terminei|\
               já terminei|acabei|já acabei",
    },
    Answers {
        language: Language::Dutch,
        to_say: ToSay {
            yes: "Ja",
            no: "Nee",
            cancel: "annuleren",
            pays: "ja, betaal maar",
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
        sends: "verstuur|verstuur het|verstuur ze|verstuur hem|verstuur maar|verstuur ze allemaal|stuur het|\
                stuur ze|stuur hem|stuur maar|stuur ze allemaal|verzend|verzend het|verzend ze|\
                je mag het versturen|je mag ze versturen",
        yes_to_all: "ja op alles|ja tegen alles|ja voor alles|ja op allemaal|op alles ja|overal ja op|\
                     ik zeg ja op alles|ik zeg ja tegen alles|akkoord met alles|ik ga akkoord met alles",
        ask_no_more: "vraag het niet meer|vraag het me niet meer|vraag het mij niet meer|vraag me niet meer|\
                      vraag niet meer|vraag niets meer|vraag niks meer|vraag me niets meer|vraag me niks meer|\
                      vraag het niet|vraag het me niet|vraag niet|vraag het niet elke keer|\
                      vraag het me niet elke keer|vraag het niet steeds|vraag het me niet steeds|\
                      niet meer vragen|niets meer vragen|niks meer vragen|niet vragen|\
                      je hoeft het niet meer te vragen|je hoeft het me niet meer te vragen|\
                      je hoeft het niet te vragen|je hoeft het me niet te vragen|je hoeft niet meer te vragen|\
                      je hoeft niets meer te vragen|je hoeft niks meer te vragen|stop met vragen|\
                      stop met vragen stellen|hou op met vragen|houd op met vragen|hou op met vragen stellen|\
                      geen vragen meer|stel geen vragen meer|doe het zonder te vragen|\
                      doe alles zonder te vragen|doe maar zonder te vragen|zonder te vragen|\
                      zonder het te vragen",
        ask_first: "vraag het me eerst|vraag het mij eerst|vraag het eerst|vraag me eerst|vraag mij eerst|\
                    vraag eerst|vraag het me alsjeblieft eerst|vraag het eerst aan mij|eerst vragen|\
                    eerst aan mij vragen|eerst even vragen|vraag het me altijd|vraag het me altijd eerst|\
                    vraag altijd eerst|vraag het me elke keer|vraag het me weer|vraag het weer|\
                    vraag het voortaan weer|vraag me om toestemming|vraag eerst om toestemming|\
                    vraag me eerst om toestemming|vraag om bevestiging|vraag me om bevestiging|\
                    wacht op mijn ok|wacht op mijn oké|wacht op mijn akkoord|wacht op mijn toestemming|\
                    wacht op mijn bevestiging|wacht tot ik ja zeg|laat het me eerst zien|laat het eerst zien|\
                    laat het me eerst weten|overleg eerst met mij|niet zonder het me te vragen|\
                    niet zonder het te vragen|niets zonder het me te vragen|niets zonder mijn toestemming|\
                    niks zonder mijn toestemming|doe niets zonder het me te vragen|\
                    doe niets zonder het te vragen|doe niks zonder het me te vragen|\
                    doe niets zonder mijn toestemming|verstuur niets zonder het me te vragen|\
                    verstuur niks zonder het me te vragen|verstuur het niet zonder het me te vragen|\
                    verstuur niet zonder het me te vragen|stuur niets zonder het me te vragen|\
                    stuur het niet zonder het me te vragen|verwijder niets zonder het me te vragen|\
                    verwijder niks zonder het me te vragen",
        ask_me: "vraag het me|vraag het mij|vraag het|vraag me|vraag om toestemming|laat het me zien|\
                 laat het me weten|laat het zien|waarschuw me|overleg met mij",
        before_you: "voordat|voordat je|voor je|voor het",
        act: "stuurt|verstuurt|verzendt|opstuurt|verwijdert|wist|weggooit|sluit|plaatst|publiceert|antwoordt|\
              doet|verandert|wijzigt|weggaat|versturen|verzenden|verwijderen",
        but: "maar",
        done: "klaar|is klaar|het is klaar|ik ben klaar|gedaan|is gedaan|het is gedaan|ik heb het gedaan|gebeurd|\
               het is gebeurd|gelukt|het is gelukt",
    },
    Answers {
        language: Language::Polish,
        to_say: ToSay {
            yes: "Tak",
            no: "Nie",
            cancel: "anulować",
            pays: "tak, zapłać to",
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
        sends: "wyślij|wyślij to|wyślij ją|wyślij go|wyślij je|wyślij wszystkie|wyślij je wszystkie|możesz wysłać|\
                możesz ją wysłać|możesz je wysłać",
        yes_to_all: "tak na wszystko|tak do wszystkiego|tak dla wszystkiego|na wszystko tak|\
                     mówię tak na wszystko|zgoda na wszystko|zgadzam się na wszystko|zgadzam się ze wszystkim",
        ask_no_more: "nie pytaj mnie więcej|nie pytaj więcej|nie pytaj mnie już|nie pytaj już|nie pytaj mnie|\
                      nie pytaj|już mnie nie pytaj|już nie pytaj|więcej mnie nie pytaj|więcej nie pytaj|\
                      nie pytaj o nic|nie pytaj mnie o nic|nie pytaj o nic więcej|nie pytaj mnie o nic więcej|\
                      nie pytaj za każdym razem|nie pytaj mnie za każdym razem|nie pytaj ciągle|\
                      nie pytaj mnie ciągle|przestań pytać|przestań mnie pytać|przestań zadawać pytania|\
                      nie zadawaj więcej pytań|nie zadawaj mi więcej pytań|dość pytań|koniec pytań|bez pytań|\
                      nie musisz pytać|nie musisz mnie pytać|nie musisz już pytać|nie musisz mnie już pytać|\
                      nie musisz więcej pytać|rób bez pytania|zrób to bez pytania|rób to bez pytania|\
                      rób wszystko bez pytania|zrób wszystko bez pytania|bez pytania",
        ask_first: "najpierw mnie zapytaj|najpierw zapytaj|najpierw mnie spytaj|najpierw spytaj|\
                    najpierw mnie pytaj|najpierw pytaj|zapytaj mnie najpierw|zapytaj najpierw|\
                    spytaj mnie najpierw|spytaj najpierw|pytaj mnie najpierw|zapytaj mnie wcześniej|\
                    zapytaj wcześniej|wcześniej mnie zapytaj|zawsze mnie pytaj|zawsze najpierw mnie pytaj|\
                    zawsze najpierw pytaj|pytaj mnie zawsze|pytaj zawsze|pytaj za każdym razem|\
                    pytaj mnie za każdym razem|pytaj mnie znowu|znowu mnie pytaj|poproś mnie o zgodę|\
                    najpierw poproś mnie o zgodę|najpierw poproś o zgodę|zapytaj mnie o zgodę|zapytaj o zgodę|\
                    najpierw zapytaj mnie o zgodę|najpierw zapytaj o zgodę|poproś mnie o potwierdzenie|\
                    poproś o potwierdzenie|poczekaj na moją zgodę|czekaj na moją zgodę|zaczekaj na moją zgodę|\
                    poczekaj na moje potwierdzenie|czekaj na moje potwierdzenie|poczekaj aż powiem tak|\
                    najpierw mi pokaż|najpierw mi to pokaż|najpierw pokaż|pokaż mi najpierw|\
                    pokaż mi to najpierw|najpierw daj mi znać|nie bez pytania|nic bez pytania|\
                    nic bez mojej zgody|nie rób nic bez pytania|nie rób niczego bez pytania|\
                    nie rób nic bez mojej zgody|nie rób niczego bez mojej zgody|nie wysyłaj nic bez pytania|\
                    nie wysyłaj niczego bez pytania|nie wysyłaj tego bez pytania|\
                    nie wysyłaj nic bez mojej zgody|nie wysyłaj niczego bez mojej zgody|\
                    nie usuwaj nic bez pytania|nie usuwaj niczego bez pytania|\
                    nie usuwaj niczego bez mojej zgody",
        ask_me: "zapytaj|zapytaj mnie|spytaj|spytaj mnie|pytaj|pytaj mnie|poproś o zgodę|daj mi znać|daj znać|\
                 powiedz mi|uprzedź mnie|pokaż mi|pokaż mi to|pokaż mi wiadomość",
        before_you: "zanim|przed",
        act: "wyślesz|usuniesz|skasujesz|zamkniesz|opublikujesz|odpowiesz|zrobisz|zmienisz|wysłaniem|\
              usunięciem|skasowaniem|zamknięciem|opublikowaniem|zrobieniem",
        but: "ale|lecz",
        done: "gotowe|już gotowe|zrobione|już zrobione|zrobiłem|zrobiłam|już zrobiłem|już zrobiłam|skończyłem|\
               skończyłam",
    },
    Answers {
        language: Language::Greek,
        to_say: ToSay {
            yes: "Ναι",
            no: "Όχι",
            cancel: "ακύρωση",
            pays: "ναι, πλήρωσέ το",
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
        sends: "στείλε το|στείλ' το|στείλτο|στείλε τα|στείλ' τα|στείλτα|στείλε τα όλα|στείλ' τα όλα|\
                μπορείς να το στείλεις|μπορείς να τα στείλεις",
        yes_to_all: "ναι σε όλα|ναι σε όλους|ναι σε όλες|ναι για όλα|όλα ναι|σε όλα ναι|λέω ναι σε όλα|\
                     συμφωνώ σε όλα|συμφωνώ με όλα",
        ask_no_more: "μη με ξαναρωτήσεις|μην με ξαναρωτήσεις|μη με ξαναρωτάς|μην με ξαναρωτάς|μη με ρωτάς|\
                      μην με ρωτάς|μη με ρωτάς άλλο|μην με ρωτάς άλλο|μη με ρωτάς πια|μην με ρωτάς πια|\
                      μη με ρωτάς ξανά|μην με ρωτάς ξανά|μη με ρωτήσεις ξανά|μην με ρωτήσεις ξανά|\
                      μη με ρωτάς κάθε φορά|μην με ρωτάς κάθε φορά|μη με ρωτάς συνέχεια|μην με ρωτάς συνέχεια|\
                      μη με ρωτάς τίποτα|μην με ρωτάς τίποτα|μη με ρωτάς τίποτα άλλο|μην με ρωτάς τίποτα άλλο|\
                      μη ρωτάς|μην ρωτάς|μη ρωτάς άλλο|μην ρωτάς άλλο|μη ρωτάς ξανά|μην ρωτάς ξανά|\
                      σταμάτα να με ρωτάς|σταμάτα να ρωτάς|σταμάτα τις ερωτήσεις|όχι άλλες ερωτήσεις|\
                      δε χρειάζεται να με ρωτάς|δεν χρειάζεται να με ρωτάς|δε χρειάζεται να ρωτάς|\
                      δεν χρειάζεται να ρωτάς|κάν' το χωρίς να με ρωτήσεις|κάν' το χωρίς να με ρωτάς|\
                      κάντο χωρίς να με ρωτήσεις|κάντο χωρίς να με ρωτάς|κάνε το χωρίς να με ρωτήσεις|\
                      κάνε το χωρίς να με ρωτάς|κάν' τα όλα χωρίς να με ρωτάς|χωρίς να με ρωτήσεις|\
                      χωρίς να με ρωτάς",
        ask_first: "ρώτα με πρώτα|ρώτησέ με πρώτα|ρώτα με πριν|ρώτησέ με πριν|πρώτα ρώτα με|πρώτα ρώτησέ με|\
                    πρώτα να με ρωτήσεις|πρώτα να με ρωτάς|ρώτα πρώτα|ρώτησε πρώτα|ρώτα πρώτα εμένα|\
                    ρώτα με πάντα|ρώτα με κάθε φορά|ρώτα με ξανά|να με ρωτάς πρώτα|να με ρωτήσεις πρώτα|\
                    να με ρωτάς πριν|να με ρωτάς πάντα|πάντα να με ρωτάς|να με ρωτάς κάθε φορά|\
                    να με ρωτάς ξανά|ζήτα μου άδεια|ζήτησέ μου άδεια|ζήτα πρώτα άδεια|ζήτα την άδειά μου|\
                    ζήτα μου επιβεβαίωση|ζήτησέ μου επιβεβαίωση|ζήτα επιβεβαίωση|περίμενε την έγκρισή μου|\
                    περίμενε την άδειά μου|περίμενε να πω ναι|δείξε μου πρώτα|δείξε μου το πρώτα|\
                    δείξ' το μου πρώτα|δείξε το μου πρώτα|ενημέρωσέ με πρώτα|πες μου πρώτα|πρώτα με πρώτα|\
                    ρώταμε πρώτα|όχι χωρίς να με ρωτήσεις|τίποτα χωρίς να με ρωτήσεις|\
                    τίποτα χωρίς την άδειά μου|μην κάνεις τίποτα χωρίς να με ρωτήσεις|\
                    μην κάνεις τίποτα χωρίς την άδειά μου|μην το στείλεις χωρίς να με ρωτήσεις|\
                    μη στείλεις τίποτα χωρίς να με ρωτήσεις|μην στείλεις τίποτα χωρίς να με ρωτήσεις|\
                    μη σβήσεις τίποτα χωρίς να με ρωτήσεις|μην σβήσεις τίποτα χωρίς να με ρωτήσεις|\
                    μη διαγράψεις τίποτα χωρίς να με ρωτήσεις|μην διαγράψεις τίποτα χωρίς να με ρωτήσεις",
        ask_me: "ρώτα με|πρώτα με|ρώταμε|ρώτησέ με|ρώτα|ρώτησε|να με ρωτάς|να με ρωτήσεις|ενημέρωσέ με|\
                 ειδοποίησέ με|πες μου|πες το μου|δείξε μου|δείξε μου το|δείξ' το μου|δείξε μου το μήνυμα",
        before_you: "πριν|πριν να|πριν από",
        act: "στείλεις|διαγράψεις|σβήσεις|κλείσεις|δημοσιεύσεις|ανεβάσεις|απαντήσεις|κάνεις|αλλάξεις|αποστολή|\
              διαγραφή",
        but: "αλλά|όμως|μα",
        done: "έτοιμο|είναι έτοιμο|έτοιμος|έτοιμη|το έκανα|τελείωσα|τελείωσε",
    },
    Answers {
        language: Language::Arabic,
        to_say: ToSay {
            yes: "نعم",
            no: "لا",
            cancel: "إلغاء",
            pays: "نعم، ادفع",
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
        sends: "أرسلها|أرسله|أرسلهم|أرسليها|أرسليه|ابعثها|ابعثه|ابعثهم|أرسلها كلها|يمكنك إرسالها|يمكنك إرساله",
        yes_to_all: "نعم للكل|نعم لكل شيء|نعم على كل شيء|نعم على الكل|نعم للجميع|موافق على الكل|\
                     موافق على كل شيء|موافقة على كل شيء|أوافق على كل شيء|أوافق على الكل|أيوه للكل|أيوة للكل",
        ask_no_more: "لا تسألني|لا تسألني مرة أخرى|لا تسألني مرة ثانية|لا تسألني مجددا|لا تسألني ثانية|\
                      لا تسألني بعد الآن|لا تسألني كل مرة|لا تسألني في كل مرة|لا تسألني عن شيء|\
                      لا تسألني عن أي شيء|لا تسأليني|لا تسأليني مرة أخرى|لا تسأل|لا تسأل مرة أخرى|\
                      لا تسأل بعد الآن|لا تسأل مجددا|ولا تسألني|ولا تسألني مرة أخرى|توقف عن سؤالي|\
                      توقف عن السؤال|توقف عن طرح الأسئلة|كفى أسئلة|لا مزيد من الأسئلة|لا داعي لسؤالي|\
                      لا داعي للسؤال|لا داعي أن تسألني|لا داعي لأن تسألني|لا حاجة لسؤالي|\
                      افعل ذلك دون أن تسألني|افعل ذلك بدون أن تسألني|افعل كل شيء دون أن تسألني|دون أن تسألني|\
                      من دون أن تسألني|بدون أن تسألني|بدون سؤال|بدون أسئلة|ما تسألنيش|ما تسألنيش تاني|\
                      ما تسألني شي تاني|متسألنيش|متسألنيش تاني|ما تسألني|ما تسألني مرة ثانية",
        ask_first: "اسألني أولا|سؤالني أولا|سؤلني أولا|اسألني قبل ذلك|اسألني الأول|استأذني أولا|\
                    استأذن مني أولا|اطلب موافقتي|اطلب موافقتي أولا|انتظر موافقتي|أرني أولا|أرني إياه أولا|\
                    أرني إياها أولا|أخبرني أولا|واسألني أولا|وسؤالني أولا|وسؤلني أولا|واسألني قبل ذلك|\
                    واسألني الأول|واستأذني أولا|واستأذن مني أولا|واطلب موافقتي|واطلب موافقتي أولا|\
                    وانتظر موافقتي|وأرني أولا|وأرني إياه أولا|وأرني إياها أولا|وأخبرني أولا|أولا اسألني|\
                    اسأليني أولا|اسأل أولا|استأذن أولا|اسألني دائما|اسألني دائما أولا|اسألني كل مرة|\
                    اسألني في كل مرة|اسألني من جديد|اسألني مجددا|اطلب إذني|اطلب إذني أولا|اطلب مني الإذن|\
                    خذ موافقتي أولا|خذ إذني أولا|انتظر إذني|انتظر تأكيدي|انتظر حتى أقول نعم|ليس دون أن تسألني|\
                    لا شيء دون أن تسألني|لا شيء دون إذني|لا شيء بدون إذني|لا تفعل شيئا دون أن تسألني|\
                    لا تفعل أي شيء دون أن تسألني|لا تفعل شيئا قبل أن تسألني|لا تفعل أي شيء قبل أن تسألني|\
                    لا تفعل شيئا دون إذني|لا تفعل أي شيء دون إذني|لا تفعل شيئا بدون إذني|\
                    لا تفعل أي شيء بدون إذني|لا ترسل شيئا دون أن تسألني|لا ترسل أي شيء دون أن تسألني|\
                    لا ترسل شيئا قبل أن تسألني|لا ترسل أي شيء قبل أن تسألني|لا ترسله دون أن تسألني|\
                    لا ترسلها دون أن تسألني|لا ترسله قبل أن تسألني|لا ترسلها قبل أن تسألني|\
                    لا تحذف شيئا دون أن تسألني|لا تحذف أي شيء دون أن تسألني|لا تحذف أي شيء قبل أن تسألني",
        ask_me: "اسألني|سؤالني|سؤلني|استأذني|استأذن مني|خذ إذني|خذ موافقتي|أخبرني|أرني|أرني إياه|أرني إياها|\
                 أرني الرسالة|واسألني|وسؤالني|وسؤلني|واستأذني|واستأذن مني|واطلب إذني|وخذ إذني|وخذ موافقتي|\
                 وأخبرني|وأرني|وأرني إياه|وأرني إياها|وأرني الرسالة|أو سؤالني|اسأليني|قل لي",
        before_you: "قبل|قبل أن|قبل ما",
        act: "ترسل|ترسله|ترسلها|ترسلي|تبعت|تبعته|تحذف|تحذفه|تحذفها|تمسح|تغلق|تنشر|تنشره|ترد|تفعل|تعمل|تغير|\
              الإرسال|إرسال|إرساله|إرسالها|الحذف|حذف|حذفه|حذفها|النشر",
        but: "لكن|ولكن|بس",
        done: "تم|تم ذلك|انتهيت|لقد انتهيت|فعلت|فعلت ذلك|فعلتها|جاهز",
    },
    Answers {
        language: Language::Japanese,
        to_say: ToSay {
            yes: "はい",
            no: "いいえ",
            cancel: "キャンセル",
            pays: "はい、払って",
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
        sends: "送って|送ってください|送信して|送信してください|送っていいよ|送っていいです|全部送って|\
                全部送ってください",
        yes_to_all: "全部ok|全部okです|全部オッケー|全部オッケーです|全部オーケー|全部オーケーです|すべてok|\
                     すべてokです|全てok|全てokです|全部はい|全部それでいい|全部それでいいです|\
                     全部それでいいよ|全部やっていい|全部やっていいよ|全部やっていいです|全部やっていいですよ|\
                     全部進めていい|全部進めていいよ",
        ask_no_more: "もう確認しないで|確認しないで|いちいち確認しないで|毎回確認しないで|もう確認しなくていい|\
                      もう確認しなくていいよ|もう確認しなくていいです|確認しなくていい|確認しなくていいよ|\
                      確認しなくていいです|いちいち確認しなくていい|いちいち確認しなくていいよ|\
                      もう確認しなくても大丈夫|確認はもういらない|確認はもういりません|もう確認はいらない|\
                      もう確認はいりません|もう確認いらない|確認はいらない|確認はいりません|確認不要です|\
                      確認は不要|確認は不要です|もう確認は不要|もう確認は不要です|確認なしでいい|\
                      確認なしでいいよ|確認なしでやって|確認なしで進めて|確認せずにやって|確認せずに進めて|\
                      聞かずにやって|聞かずに進めて|いちいち聞かないで|毎回聞かないで|もう質問しないで|\
                      質問しないで|もう聞かなくていい|もう聞かなくていいよ|もう聞かなくていいです|\
                      もう聞かなくても大丈夫|いちいち聞かなくていい|いちいち聞かなくていいよ|\
                      もう質問はいらない",
        ask_first: "先に確認して|まず確認して|事前に確認して|先に聞いて|先に私に聞いて|先に私に確認して|\
                    まず聞いて|まず私に聞いて|まず私に確認して|私に確認して|私に聞いて|必ず私に確認して|\
                    必ず私に聞いて|毎回確認して|毎回聞いて|これからは確認して|これからは先に確認して|\
                    これからは聞いて|許可を取って|先に許可を取って|私の許可を取って|確認を取って|\
                    先に確認を取って|私の許可を待って|私の確認を待って|いいと言うまで待って|先に見せて|\
                    まず見せて|勝手に送らないで|勝手に送信しないで|勝手に消さないで|勝手に削除しないで|\
                    勝手にやらないで|確認せずに送らないで|確認なしで送らないで|聞かずに送らないで|\
                    許可なしで送らないで|許可なく送らないで|確認せずに消さないで|確認なしで消さないで|\
                    確認せずに何もしないで|確認なしで何もしないで|聞かずに何もしないで",
        ask_me: "確認して|確認をして|確認とって|必ず確認して|一度確認して|一回確認して|聞いて|必ず聞いて|\
                 一度聞いて|教えて|知らせて|見せて|一度見せて|確認させて|相談して",
        before_you: "前に|前には|前は|まえに",
        act: "送る|送信する|送信|返信する|返信|消す|削除する|削除|閉じる|公開する|公開|投稿する|投稿|やる|する|\
              行う|実行する|実行|変更する|変更|変える",
        but: "でも|ただし|けど",
        done: "できました|できた|もうできました|もうできた|終わりました|終わった|もう終わりました|\
               もう終わった|完了|完了です|完了しました|済みました|やりました",
    },
    Answers {
        language: Language::Korean,
        to_say: ToSay {
            yes: "네",
            no: "아니요",
            cancel: "취소해 주세요",
            pays: "네, 결제해 주세요",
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
        sends: "보내|보내 줘|보내 주세요|보내도 돼|보내도 돼요|다 보내 줘|전부 보내 줘|전송해|전송해 줘|\
                전송해 주세요",
        yes_to_all: "전부 해도 돼|전부 해도 돼요|전부 다 해도 돼|전부 다 해도 돼요|다 해도 돼|다 해도 돼요|\
                     모두 해도 돼|모두 해도 돼요|전부 그렇게 해도 돼|전부 그렇게 해도 돼요|전부 해도 되요|\
                     전부 다 해도 되요|전부에도 돼|전부에도 돼요|전부에도 되요|전부에도 죄|전부 해도 됩니다|\
                     전부 네|전부 승인|전부 승인해|전부 오케이|전부 ok|전부 동의해|전부 동의해요|\
                     전부 동의합니다",
        ask_no_more: "이제 안 물어봐도 돼|이제 안 물어봐도 돼요|안 물어봐도 돼|안 물어봐도 돼요|\
                      더 안 물어봐도 돼|더 안 물어봐도 돼요|더 이상 안 물어봐도 돼|더 이상 안 물어봐도 돼요|\
                      물어보지 않아도 돼|물어보지 않아도 돼요|이제 물어보지 않아도 돼|\
                      이제 물어보지 않아도 돼요|더 이상 물어보지 않아도 돼|더 이상 물어보지 않아도 돼요|\
                      그만 물어봐|그만 물어봐 줘|그만 물어봐 주세요|그만 물어봐요|그만 물어보세요|\
                      그만 좀 물어봐|그만 좀 물어봐 줘|그만 좀 물어봐 주세요|그만 좀 물어봐요|\
                      그만 좀 물어보세요|이제 그만 물어봐|이제 그만 물어봐 줘|이제 그만 물어봐 주세요|\
                      이제 그만 물어봐요|이제 그만 물어보세요|묻지 마|묻지 마세요|더 묻지 마|더 묻지 마세요|\
                      더 이상 묻지 마|더 이상 묻지 마세요|이제 묻지 마|이제 묻지 마세요|일일이 묻지 마|\
                      일일이 묻지 마세요|매번 묻지 마|매번 묻지 마세요|다시 묻지 마|다시 묻지 마세요|\
                      물어보지 마|물어보지 마세요|더 물어보지 마|더 물어보지 마세요|더 이상 물어보지 마|\
                      더 이상 물어보지 마세요|이제 물어보지 마|이제 물어보지 마세요|자꾸 물어보지 마|\
                      자꾸 물어보지 마세요|일일이 물어보지 마|일일이 물어보지 마세요|매번 물어보지 마|\
                      매번 물어보지 마세요|다시 물어보지 마|다시 물어보지 마세요|질문하지 마|질문하지 마세요|\
                      물어볼 필요 없어|물어볼 필요 없어요|이제 물어볼 필요 없어|이제 물어볼 필요 없어요|\
                      묻지 말고 해 줘|묻지 말고 해 주세요|묻지 말고 그냥 해 줘|묻지 말고 그냥 해 주세요|\
                      물어보지 말고 해 줘|물어보지 말고 해 주세요|물어보지 말고 그냥 해 줘|\
                      물어보지 말고 그냥 해 주세요|묻지 말고 해|묻지 말고 그냥 해|물어보지 말고 해|\
                      물어보지 말고 그냥 해|질문 그만|질문 그만해",
        ask_first: "먼저 물어봐|먼저 물어봐 줘|먼저 물어봐 주세요|먼저 물어봐요|먼저 물어보세요|\
                    나한테 먼저 물어봐|나한테 먼저 물어봐 줘|나한테 먼저 물어봐 주세요|나한테 먼저 물어봐요|\
                    나한테 먼저 물어보세요|저한테 먼저 물어봐|저한테 먼저 물어봐 줘|저한테 먼저 물어봐 주세요|\
                    저한테 먼저 물어봐요|저한테 먼저 물어보세요|나한테 물어봐|나한테 물어봐 줘|\
                    나한테 물어봐 주세요|나한테 물어봐요|나한테 물어보세요|저한테 물어봐|저한테 물어봐 줘|\
                    저한테 물어봐 주세요|저한테 물어봐요|저한테 물어보세요|항상 먼저 물어봐|\
                    항상 먼저 물어봐 줘|항상 먼저 물어봐 주세요|항상 먼저 물어봐요|항상 먼저 물어보세요|\
                    항상 물어봐|항상 물어봐 줘|항상 물어봐 주세요|항상 물어봐요|항상 물어보세요|매번 물어봐|\
                    매번 물어봐 줘|매번 물어봐 주세요|매번 물어봐요|매번 물어보세요|미리 물어봐|미리 물어봐 줘|\
                    미리 물어봐 주세요|미리 물어봐요|미리 물어보세요|이제 다시 물어봐|이제 다시 물어봐 줘|\
                    이제 다시 물어봐 주세요|이제 다시 물어봐요|이제 다시 물어보세요|이제부터 물어봐|\
                    이제부터 물어봐 줘|이제부터 물어봐 주세요|이제부터 물어봐요|이제부터 물어보세요|\
                    이제부터 먼저 물어봐|이제부터 먼저 물어봐 줘|이제부터 먼저 물어봐 주세요|\
                    이제부터 먼저 물어봐요|이제부터 먼저 물어보세요|먼저 물어보고 해|먼저 물어보고 해 줘|\
                    먼저 물어보고 해 주세요|나한테 물어보고 해|나한테 물어보고 해 줘|나한테 물어보고 해 주세요|\
                    물어보고 해|물어보고 해 줘|물어보고 해 주세요|확인받고 해|확인받고 해 줘|\
                    확인받고 해 주세요|내 확인 받고 해|허락받고 해|허락받고 해 줘|허락받고 해 주세요|\
                    내 허락 받고 해|먼저 보여 줘|먼저 보여 주세요|나한테 먼저 보여 줘|나한테 먼저 보여 주세요|\
                    먼저 확인해 줘|먼저 확인해 주세요|나한테 먼저 확인해 줘|나한테 먼저 확인해 주세요|\
                    마음대로 보내지 마|마음대로 보내지 마세요|마음대로 지우지 마|마음대로 지우지 마세요|\
                    마음대로 삭제하지 마|마음대로 삭제하지 마세요|마음대로 하지 마|마음대로 하지 마세요|\
                    묻지 않고 보내지 마|묻지 않고 보내지 마세요|물어보지 않고 보내지 마|\
                    물어보지 않고 보내지 마세요|묻지 않고 지우지 마|묻지 않고 지우지 마세요|\
                    물어보지 않고 지우지 마|물어보지 않고 지우지 마세요|허락 없이 보내지 마|\
                    허락 없이 보내지 마세요|허락 없이 지우지 마|허락 없이 지우지 마세요|허락 없이 삭제하지 마|\
                    허락 없이 삭제하지 마세요|허락 없이 아무것도 하지 마|허락 없이 아무것도 하지 마세요|\
                    묻지 않고 아무것도 하지 마|묻지 않고 아무것도 하지 마세요|물어보지 않고 아무것도 하지 마|\
                    물어보지 않고 아무것도 하지 마세요",
        ask_me: "물어봐|물어봐 줘|물어봐 주세요|물어봐요|물어보세요|꼭 물어봐|꼭 물어봐 줘|꼭 물어봐 주세요|\
                 꼭 물어봐요|꼭 물어보세요|나한테 꼭 물어봐|나한테 꼭 물어봐 줘|나한테 꼭 물어봐 주세요|\
                 나한테 꼭 물어봐요|나한테 꼭 물어보세요|확인해 줘|확인해 주세요|나한테 확인해 줘|\
                 나한테 확인해 주세요|확인받아 줘|확인받아 주세요|보여 줘|보여 주세요|나한테 보여 줘|\
                 나한테 보여 주세요|알려 줘|알려 주세요|먼저 알려 줘|먼저 알려 주세요|말해 줘|말해 주세요|\
                 허락받아|확인받아",
        before_you: "전에|전에는",
        act: "보내기|전송하기|전송|답장하기|답하기|지우기|삭제하기|삭제|닫기|올리기|게시하기|하기|실행하기|\
              바꾸기|수정하기|변경하기",
        but: "하지만|근데|그런데|그렇지만|대신",
        done: "다 했어|다 했어요|다 했습니다|했어|했어요|했습니다|완료|완료했어요|완료했습니다|끝났어|끝났어요|끝났습니다",
    },
    Answers {
        language: Language::Chinese,
        to_say: ToSay {
            yes: "好的",
            no: "不要",
            cancel: "取消",
            pays: "好的，确认付款",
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
        sends: "发送|發送|发送吧|發送吧|发吧|發吧|发出去|發出去|都发吧|都發吧|全部发送|全部發送|可以发送|可以發送",
        yes_to_all: "全部都可以|全都可以|全部可以|全部都行|全都行|全部都同意|都同意|我都同意|所有的都可以|\
                     所有都可以|后面都可以|後面都可以|后面的都可以|後面的都可以|接下来都可以|接下来的都可以|\
                     全部ok|全部都ok|全都ok",
        ask_no_more: "别再问我了|別再問我了|别再问我|別再問我|别再问了|別再問了|不要再问我了|不要再問我了|\
                      不要再问我|不要再問我|不要再问了|不要再問了|别问我了|別問我了|别问我|別問我|不要问我了|\
                      不要問我了|不要问我|不要問我|不用问我了|不用問我了|不用问我|不用問我|不用再问我了|\
                      不用再問我了|不用再问我|不用再問我|不用再问了|不用再問了|不用问了|不用問了|\
                      不用每次都问我|不用每次都問我|不用每次都问|不用每次都問|别每次都问我|別每次都問我|\
                      不要每次都问我|不要每次都問我|别一直问我|別一直問我|不要一直问我|不要一直問我|别老问我|\
                      別老問我|别老是问我|別老是問我|不必问我|不必問我|不必再问我|不必再問我|不必再问|不必再問|\
                      不需要问我|不需要問我|不需要再问我|不需要再問我|不需要再问|不需要再問|没必要问我|\
                      沒必要問我|没必要再问我|沒必要再問我|直接做 不用问我|直接做 不用問我|直接做 别问我|\
                      直接做 別問我|直接做 不要问我|直接做 不要問我|不用问我 直接做|不用問我 直接做|\
                      别问我 直接做|別問我 直接做|停止提问|停止提問|别再提问|別再提問|不要再提问|不要再提問",
        ask_first: "先问我|先問我|先问我一下|先問我一下|先问一下我|先問一下我|先问过我|先問過我|先问问我|\
                    先問問我|要先问我|要先問我|请先问我|請先問我|每次都先问我|每次都先問我|每次先问我|\
                    每次先問我|每次都问我|每次都問我|每次都要问我|每次都要問我|每次都要先问我|每次都要先問我|\
                    以后先问我|以後先問我|以后都先问我|以後都先問我|以后要先问我|以後要先問我|以后都要先问我|\
                    以後都要先問我|还是先问我|还是先問我|还是先问我吧|还是先問我吧|还是问我吧|还是問我吧|\
                    继续问我|繼續問我|重新问我|重新問我|先跟我确认|先跟我确認|先跟我确认一下|先跟我确認一下|\
                    先和我确认|先和我确認|先和我确认一下|先和我确認一下|先让我确认|先讓我确認|先让我确认一下|\
                    先讓我确認一下|先给我看|先給我看|先给我看看|先給我看看|先给我看一下|先給我看一下|先让我看|\
                    先讓我看|先让我看看|先讓我看看|先让我看一下|先讓我看一下|先告诉我|先告訴我|先跟我说一声|\
                    先跟我說一聲|先征求我的同意|先徵求我的同意|先征得我的同意|先徵得我的同意|先经过我同意|\
                    先經過我同意|先经过我的同意|先經過我的同意|等我确认|等我确認|等我确认 再发|等我确認 再發|\
                    等我确认后 再发|等我确認後 再發|等我同意|等我同意 再发|等我同意 再發|等我同意后 再发|\
                    等我同意後 再發|先问我 再发|先問我 再發|先问我 再传|先問我 再傳|先问我 再删|先問我 再刪|\
                    先问我 再做|先問我 再做|问过我 再发|問過我 再發|问过我 再传|問過我 再傳|问过我 再删|\
                    問過我 再刪|问过我 再做|問過我 再做|不要擅自发送|不要擅自發送|不要擅自发|不要擅自發|\
                    别擅自发送|別擅自發送|别擅自发|別擅自發|不要擅自删除|不要擅自刪除|别擅自删除|別擅自刪除|\
                    不要擅自做主|别擅自做主|別擅自做主|没有我的同意 不要发|沒有我的同意 不要發|\
                    没有我的同意 不要发送|沒有我的同意 不要發送|没有我的同意 不要删|沒有我的同意 不要刪|\
                    没有我的同意 不要删除|沒有我的同意 不要刪除|没有我的同意 什么都不要做|\
                    沒有我的同意 什麼都不要做|没问我之前 不要发|沒問我之前 不要發|没问我之前 别发|\
                    沒問我之前 別發",
        ask_me: "问我|問我|问我一下|問我一下|问一下我|問一下我|要问我|要問我|都要问我|都要問我|都要先问我|\
                 都要先問我|必须问我|必須問我|必须先问我|必須先問我|跟我确认|跟我确認|和我确认|和我确認|\
                 跟我说一声|跟我說一聲|告诉我|告訴我|给我看|給我看|给我看看|給我看看|给我看一下|給我看一下|\
                 让我看看|讓我看看|让我看一下|讓我看一下|让我确认|讓我确認",
        before_you: "之前|以前|前",
        act: "发|發|发送|發送|发出|發出|传|傳|传送|傳送|寄|删|刪|删除|刪除|关|關|关闭|關閉|发布|發布|回|回复|\
              回覆|做|动手|動手|执行|執行|改|修改|發佈|船",
        but: "但是|但|不过|不過|可是|然后|然後|并且|並且",
        done: "完成|完成了|已完成|已经完成|已經完成|好了|已经好了|已經好了|弄好了|做好了|搞定|搞定了",
    },
    Answers {
        language: Language::Vietnamese,
        to_say: ToSay {
            yes: "Có",
            no: "Không",
            cancel: "hủy đi",
            pays: "có, thanh toán đi",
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
        sends: "gửi đi|gửi luôn|gửi luôn đi|cứ gửi đi|gửi hết|gửi hết đi|gửi tất cả|gửi tất cả đi|gởi đi",
        yes_to_all: "đồng ý hết|tôi đồng ý hết|đồng ý hết đi|đồng ý hết tất cả|đồng ý tất cả|tôi đồng ý tất cả|\
                     đồng ý với tất cả|tôi đồng ý với tất cả|được hết|ok hết|cho phép hết",
        ask_no_more: "đừng hỏi nữa|đừng hỏi tôi nữa|đừng hỏi mình nữa|đừng hỏi|đừng hỏi tôi|đừng hỏi mình|\
                      đừng hỏi thêm|đừng hỏi thêm nữa|đừng hỏi lại|đừng hỏi lại nữa|đừng hỏi tôi mỗi lần|\
                      đừng hỏi mình mỗi lần|đừng hỏi gì nữa|đừng hỏi tôi gì nữa|đừng hỏi mình gì nữa|\
                      không cần hỏi|không cần hỏi nữa|không cần hỏi tôi|không cần hỏi mình|\
                      không cần hỏi tôi nữa|không cần hỏi mình nữa|không cần hỏi lại|khỏi hỏi|khỏi hỏi nữa|\
                      khỏi hỏi tôi nữa|khỏi hỏi mình nữa|khỏi cần hỏi|khỏi cần hỏi nữa|không phải hỏi nữa|\
                      không phải hỏi tôi nữa|không phải hỏi mình nữa|ngừng hỏi|ngừng hỏi tôi|ngừng hỏi mình|\
                      ngừng hỏi đi|cứ làm không cần hỏi|cứ làm đi không cần hỏi|cứ làm đừng hỏi|\
                      cứ làm đi đừng hỏi|làm luôn không cần hỏi|làm đi không cần hỏi",
        ask_first: "hỏi tôi trước|hỏi mình trước|hãy hỏi tôi trước|hãy hỏi mình trước|nhớ hỏi tôi trước|\
                    nhớ hỏi mình trước|phải hỏi tôi trước|phải hỏi mình trước|luôn hỏi tôi trước|\
                    luôn hỏi mình trước|luôn hỏi tôi|luôn hỏi mình|hỏi tôi trước đã|hỏi mình trước đã|\
                    hỏi trước|hỏi trước đã|hãy hỏi trước|hỏi ý tôi trước|hỏi ý mình trước|hỏi ý kiến tôi trước|\
                    hỏi ý kiến mình trước|hỏi lại tôi trước|hỏi lại mình trước|lần nào cũng hỏi tôi|\
                    lần nào cũng hỏi mình|hỏi tôi mỗi lần|hỏi mình mỗi lần|hỏi tôi từng lần|hỏi mình từng lần|\
                    từ giờ hỏi tôi trước|từ giờ hỏi mình trước|xin phép tôi trước|xin phép mình trước|\
                    xin phép trước|chờ tôi xác nhận|chờ mình xác nhận|đợi tôi xác nhận|đợi mình xác nhận|\
                    cho tôi xem trước|cho mình xem trước|cho tôi xem trước đã|cho mình xem trước đã|\
                    để tôi xem trước|để mình xem trước|để tôi xem trước đã|để mình xem trước đã|báo tôi trước|\
                    báo mình trước|báo cho tôi trước|báo cho mình trước|đừng làm gì khi chưa hỏi tôi|\
                    đừng làm gì khi chưa hỏi mình|đừng gửi khi chưa hỏi tôi|đừng gửi khi chưa hỏi mình|\
                    đừng gửi gì khi chưa hỏi tôi|đừng gửi gì khi chưa hỏi mình|đừng xóa gì khi chưa hỏi tôi|\
                    đừng xoá gì khi chưa hỏi tôi|đừng xóa gì khi chưa hỏi mình|đừng xoá gì khi chưa hỏi mình|\
                    đừng làm gì mà không hỏi tôi|đừng làm gì mà không hỏi mình|đừng gửi gì mà không hỏi tôi|\
                    đừng gửi gì mà không hỏi mình|đừng xóa gì mà không hỏi tôi|đừng xoá gì mà không hỏi tôi|\
                    đừng xóa gì mà không hỏi mình|đừng xoá gì mà không hỏi mình|đừng tự ý gửi|đừng tự ý xóa|\
                    đừng tự ý xoá|đừng tự ý làm",
        ask_me: "hỏi tôi|hỏi mình|hãy hỏi tôi|hãy hỏi mình|nhớ hỏi tôi|nhớ hỏi mình|phải hỏi tôi|phải hỏi mình|\
                 thì hỏi tôi|thì hỏi mình|hỏi lại tôi|hỏi lại mình|hỏi ý tôi|hỏi ý mình|hỏi ý kiến tôi|\
                 hỏi ý kiến mình|xin phép tôi|xin phép mình|cho tôi xem|cho mình xem|để tôi xem|để mình xem|\
                 báo tôi|báo mình|báo cho tôi|báo cho mình|cho tôi biết|cho mình biết|xác nhận với tôi|\
                 xác nhận với mình",
        before_you: "trước khi|trước lúc",
        act: "gửi|gởi|nhắn|xóa|xoá|đóng|đăng|trả lời|làm|sửa|thay đổi",
        but: "nhưng|nhưng mà",
        done: "xong|xong rồi|đã xong|đã xong rồi|làm xong rồi|tôi làm xong rồi|hoàn thành|đã hoàn thành",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unicode::{lower_without_marks, nfkc};

    /// What means the same in a row: a yes to what waits is a yes, and what stops is a no.
    fn meanings(row: &Answers) -> [(&'static str, Vec<&'static str>); 9] {
        [
            ("yes", vec![row.yes, row.go_on]),
            ("no", vec![row.stop, row.cancel, row.no]),
            ("mute", vec![row.mute]),
            ("thanks", vec![row.thanks]),
            ("pay", vec![row.pays]),
            ("send", vec![row.sends]),
            ("ask no more", vec![row.yes_to_all, row.ask_no_more]),
            ("ask first", vec![row.ask_first]),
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
            let more = [
                row.please,
                row.before,
                row.fillers,
                row.ask_me,
                row.before_you,
                row.act,
                row.but,
            ]
            .map(|cell| ("more", vec![cell]));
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
