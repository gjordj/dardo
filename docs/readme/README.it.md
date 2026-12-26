<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <b>Italiano</b> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/logo-dark.webp"><img src="../../assets/readme/it/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">Come comandare il Mac<br>con tutte e due le mani attorno al cappuccino</h1>

<p align="center">Di’ al Mac che cosa deve fare. Lui guarda lo schermo, clicca, scrive e controlla se ha funzionato.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="Oltre 4.400 test, tutti superati"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="L’ultima versione"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Stelle"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="Per macOS 14 o versioni successive, con chip Apple"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Autenticato da Apple"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Scritto in Rust"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="Licenza MIT"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="Dardo fa quattro cose chieste tutte d’un fiato. Stanno in una lista in alto a destra sullo schermo, e quelle già fatte sono barrate" width="830">
  </picture>
  <br><sub>Questo è un disegno. Il filmato, in un’unica ripresa e con un orologio, verrà dopo.</sub>
</p>

Dardo è un agente open source per il tuo computer, e lo comandi parlando. Ti sente con un modello di riconoscimento vocale, sul tuo Mac, e pensa con l’abbonamento a Claude o a ChatGPT che hai già, o con un modello tuo.

Dardo è nato da [Freefall, di Walid Boulanouar](https://github.com/walidboulanouar/freefall), e ne è una riscrittura indipendente in Rust: un solo programma da 44 MB al posto di un’app in Swift con accanto un programma in Python. [Che cosa cambia](../../DIFFERENCES.md) (in inglese).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Scarica per Mac</a></b>, oppure <a href="#let-claude-install-it">fallo installare da Claude</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/how-dark.webp"><img src="../../assets/readme/it/how-light.webp" alt="Tu lo dici, lui guarda, lui lo fa" width="830"></picture></p>

## Che cosa puoi dirgli

<table>
<tr><th></th><th align="left">Tu dici</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>Subito</b></td><td>«Apri Note»</td><td>Apre Note</td></tr>
<tr><td>«Scorri giù»</td><td>Fa scorrere la pagina</td></tr>
<tr><td>«Scheda successiva»</td><td>Passa alla scheda successiva</td></tr>
<tr><td>«Premi Salva»</td><td>Preme il pulsante che si chiama così</td></tr>
<tr><td rowspan="2">✍️ <b>Scrivere</b></td><td>«Scrivi che farò tardi e invialo»</td><td>Lo scrive dove hai il cursore, e lo invia</td></tr>
<tr><td>«Di’ ad Ana che giovedì alle due va bene»</td><td>Trova la sua mail e risponde</td></tr>
<tr><td rowspan="2">🔎 <b>Trovare</b></td><td>«Quand’è il pranzo con Marta?»</td><td>Guarda nel tuo calendario e te lo dice</td></tr>
<tr><td>«Mostrami dov’è l’orologio»</td><td>Te lo indica, senza cliccare su nulla</td></tr>
<tr><td rowspan="2">📋 <b>Lavori lunghi</b></td><td>«Trova un treno, mettilo nel mio calendario e avvisa Marta»</td><td>Fa le cose una dopo l’altra, e le spunta da una lista</td></tr>
<tr><td>«Fai quello che dice questa pagina»</td><td>Legge prima tutti i passi, e spunta ognuno quando ha visto che ha funzionato</td></tr>
<tr><td rowspan="2">⏳ <b>Sorvegliare</b></td><td>“Tell me when the second tab is done”</td><td>Tiene d’occhio quella scheda del tuo terminale, e dice quando Claude Code o Codex ha finito o ti chiede qualcosa. Per ora in inglese o in spagnolo</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>Lo scrive lì una volta, e lo invia</td></tr>
<tr><td rowspan="2">📌 <b>Ricordare</b></td><td>«Metti il latte nella mia lista»</td><td>Lo annota. La tua lista resta in piccolo in un angolo dello schermo</td></tr>
<tr><td>«Ricordati che uso Safari»</td><td>Da lì in poi ne tiene conto</td></tr>
<tr><td>💳 <b>Pagare</b></td><td>«Paga la bolletta dell’acqua»</td><td>Ci va, ti dice quanto costa e aspetta il tuo «sì, paga»</td></tr>
<tr><td rowspan="2">✋ <b>Fermare</b></td><td>«Annulla»</td><td>Si ferma</td></tr>
<tr><td>Esc, due volte</td><td>Ferma tutto, in meno di 50 millisecondi</td></tr>
</table>

Capisce 14 lingue. «Apri Note», «scorri giù» e «premi Salva» funzionano subito in tutte. [Tutto quello che capisce](../../docs/REFERENCE.md#what-you-can-say) (in inglese).

A te che hai un Mac,

Due giorni. Tanto sono durati i miei crediti quando ho usato Skydive.

Dardo non ha crediti. E puoi leggerne ogni riga prima di lasciarlo avvicinare al tuo mouse.

Ecco che cosa ti porti a casa.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/list-dark.webp"><img src="../../assets/readme/it/list-light.webp" alt="Chiedigli tre cose. Le fa tutte e tre." width="830"></picture>

Compaiono in una lista e vengono spuntate una a una. Chiedigliene un’altra mentre lavora, e si aggiunge alle altre. Se lo fermi, di’ «continua», e riprende da dove era rimasto.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/write-dark.webp"><img src="../../assets/readme/it/write-light.webp" alt="Tu parli. Lui scrive." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/mouse-dark.webp"><img src="../../assets/readme/it/mouse-light.webp" alt="Lui lavora. Il mouse resta tuo." width="410"></picture>

In qualsiasi app, dove hai il cursore. Poi di’ «invialo».<br>Attiva **Lavora dietro le mie finestre** e vai avanti con quello che stavi facendo.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/cancel-dark.webp"><img src="../../assets/readme/it/cancel-light.webp" alt="Tre secondi per cambiare idea." width="830"></picture>

Prima di inviare, eliminare o chiudere qualcosa che non gli avevi chiesto, te lo dice. Basta dire «annulla». Nelle impostazioni scegli tu: da uno a dieci secondi, una domanda ogni volta, o nessuna attesa.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/pay-dark.webp"><img src="../../assets/readme/it/pay-light.webp" alt="Non spende un centesimo di cui non hai parlato." width="830"></picture>

Ti dice quanto costa e a chi vanno i soldi, e aspetta. Paga solo se dici «sì, paga», perché un «sì» da solo potrebbe essere per qualcun altro nella stanza. Una domanda di troppo? Attiva **Paga** nelle impostazioni, e l’acquisto che gli hai chiesto parte dopo tre secondi. Se non sa se un pagamento è andato a buon fine, chiede prima di pagare di nuovo.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/word-dark.webp"><img src="../../assets/readme/it/word-light.webp" alt="Basta una parola." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/where-dark.webp"><img src="../../assets/readme/it/where-light.webp" alt="Non lo trovi? Te lo indica." width="410"></picture>

Di’ «quando dico posta, apri la mia posta». Da lì in poi basta «posta». Una parola sola può valere anche per cinque cose di fila.<br>Chiedigli dov’è una cosa. Ci disegna un cerchio intorno, e non clicca su nulla.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/home-dark.webp"><img src="../../assets/readme/it/home-light.webp" alt="La tua voce resta sul tuo Mac." width="830"></picture>

Un modello sul tuo Mac la trasforma in testo. A Claude arrivano le parole, e un’immagine dello schermo quando gli serve. In quell’immagine, i campi per password, carte e codici sono neri nell’app in primo piano.

### Il resto sta in un piccolo pannello

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Il suo pannello: come sta, con i tasti e l’interruttore che gli spengono il microfono, le ultime cose che gli hai chiesto, l’interruttore per lavorare dietro le finestre, i token di oggi, Settings (impostazioni) e Quit (esci)" width="460"></picture>

Clicca sulla freccia nella barra dei menu. Vedi le ultime cose che gli hai chiesto, che cosa è andato storto e quanto ha consumato oggi. L’interruttore in alto gli spegne il microfono, e Ctrl premuto due volte fa lo stesso. Quello che sta facendo va avanti.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/window-dark.webp"><img src="../../assets/readme/it/window-light.webp" alt="La sua finestra, aperta su quello che puoi dirgli: a sinistra un elenco di pagine, a destra le frasi, con quello che fa ognuna e un pulsante per provarla" width="830"></picture>

Questa finestra si apre con **Impostazioni**, nel pannello. Ci trovi quello che puoi dirgli, spesso con un pulsante per provare. Ci sono anche le tue parole, le tue scorciatoie, le novità di ogni versione e tutto quello che hai chiesto, passo per passo.

</div>

<a id="compare"></a>

## Dardo, Skydive e gli altri

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/hours-dark.webp"><img src="../../assets/readme/it/hours-light.webp" alt="Quante ore alla settimana ognuno può ascoltarti. Dardo: tutte e 168. Skydive: 25 con l’abbonamento da 500 $ al mese, 10 con quello da 200 $ e 5 con quello da 100 $" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Gratis</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Pensa con un abbonamento che forse hai già</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ La tua voce resta sul tuo computer</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 Nessun tasto da tenere premuto</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ Il mouse resta tuo mentre lui lavora</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Manda immagini, non un video in diretta</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Controllato da Apple</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 Il suo codice è aperto</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Funziona in Europa</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ Puoi anche scrivergli</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Giochi e video</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ sì &nbsp; 🟡 in parte, o se lo configuri tu &nbsp; ❌ no

**Prendi Skydive** se vuoi qualcosa per i giochi e i video.

**Prendi Dardo** se vuoi parlare con il tuo Mac tutto il giorno senza tenere d’occhio un contatore, o se la tua voce deve restare a casa.

<sub>Quello che chiedi a Dardo pesa sui limiti del tuo abbonamento a Claude. L’ascolto no. I dati vengono dalle pagine di ogni progetto, com’erano il 24 dicembre 2026: <a href="https://openai.com/index/meet-skydive/">Skydive</a> e <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">la sua guida</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 e <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## Sotto il cofano

| | |
|---|---|
| 🎙️ **Sente** | Cohere Transcribe Nano, sul tuo Mac. Per una frase ci mette 58 ms |
| 🧠 **Pensa** | Claude Sonnet 5.6, attraverso il tuo Claude Code. Scrive tutto il percorso in una volta, una riga per ogni passo |
| 👀 **Vede** | Un’immagine dello schermo, e quello che macOS dice che c’è |
| 🖱️ **Agisce** | Clic veri e tasti veri. Per un clic ci mette 2 ms |
| 🔁 **Controlla** | Un passo conta come fatto quando l’app lo mostra: il testo è nel suo campo, la scheda è sparita |
| 🦀 **È** | Un solo programma in Rust, 44 MB. Nessun server, nessun account, nessuna porta aperta |

[ARCHITECTURE.md](../../ARCHITECTURE.md) (in inglese) segue una richiesta lungo tutto questo percorso, millisecondo per millisecondo.

## Quanto è veloce?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/speed-dark.webp"><img src="../../assets/readme/it/speed-light.webp" alt="Dardo accanto al codice Python da cui è nato. Prima azione di una richiesta scritta: 0,97 s, contro 1,32 s. Prima azione di una richiesta a voce: 1,9 s, contro 1,8 s, quindi lì Dardo è più lento. Richieste a voce riuscite: 27 su 30, contro 25 su 30. Domande fatte nelle 24 richieste scritte: 8, contro 28. Comincia ad ascoltare: 22 ms, contro 119 ms. Memoria con il modello vocale: 597 MB, contro 648 MB" width="830"></picture></p>

«Apri Note», «scorri giù» e altre piccole cose non hanno bisogno di Claude. Succedono entro mezzo secondo dalla tua ultima parola. Per tutto il resto Claude deve pensare, ed è questo che mostra il grafico.

Le barre grigie sono il codice Python di Freefall da cui è nato Dardo, con lo stesso Claude e le stesse richieste. [BENCHMARKS.md](../../BENCHMARKS.md) (in inglese) dice come abbiamo misurato, e che cosa no.

### E un lavoro intero?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/jobs-dark.webp"><img src="../../assets/readme/it/jobs-light.webp" alt="Quanto durano dei lavori interi, dall’ultima parola fino a quando Dardo dice che è fatto. Scorri giù: 0,4 secondi. Di’ ad Ana che tardo dieci minuti: 1,5. Dove cambio il mio indirizzo qui: 1,5. Metti nel carrello il più economico che arriva domani: 1,7. Risolvi questo sudoku: 9,3. Metti nel mio calendario la riunione di cui parla Laura: 11,5. Compra il decaffeinato più economico, un pacchetto, e paga: 12,1. Scrivi ai quattro creator di questa pagina che parlano di IA: 14,6" width="830"></picture></p>

Dalla tua ultima parola fino a quando dice che è fatto. Ha pagato come fa quando **Paga** è attivo: i tre secondi in cui puoi ancora dire «annulla» sono compresi. Lo sono anche quattro messaggi, ognuno su quello che aveva pubblicato quella persona. A parlare è stata la voce di un computer, in inglese e su pagine nostre, quindi nessuno ha ricevuto messaggi e nulla è stato pagato.

### E accanto a un altro?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/it/race-dark.webp"><img src="../../assets/readme/it/race-light.webp" alt="Dardo e Glide con gli stessi 14 piccoli comandi sullo stesso Mac, tre volte ciascuno. Riusciti: Dardo 42 su 42, Glide 20 su 42. In una finestra del Mac, Glide è più veloce in quello che sa fare, 0,03 secondi per un clic dove Dardo ce ne mette 0,3. In una pagina web, a Glide sono riusciti ogni volta solo lo scorrimento e la scrittura" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) è un altro agente open source per il Mac. Tutti e due hanno ricevuto gli stessi 14 piccoli comandi sullo stesso Mac, tre volte ciascuno. Un punto pieno è un tentativo riuscito, e il numero dice quanto ci ha messo.

Dove Glide non ha bisogno di un modello è più veloce di Dardo: 0,03 secondi per un clic, e Dardo ce ne mette 0,3. Quando un modello serve, si affida a quello piccolo del Mac, che il più delle volte si è perso. In Chrome, due dei suoi tre clic su un pulsante non sono mai arrivati, e lui ha detto di averlo premuto. Dardo guarda la pagina per vedere se ha funzionato.

Tutti e due hanno ricevuto i comandi per iscritto, in inglese, quindi il tempo per sentirli non è compreso. Glide ha girato così come arriva. Gli si può dare anche un modello più grande, e questo non l’abbiamo ancora misurato. Le misure le abbiamo fatte noi, il 24 dicembre 2026, e [BENCHMARKS.md](../../BENCHMARKS.md) (in inglese) dice come.

## E adesso le cattive notizie

**Fa errori, e li fa con il tuo mouse.** Nella nostra prova gli sono riuscite 27 richieste a voce su 30. Le altre tre no.

**Gli serve un abbonamento a pagamento a Claude.** Quello che chiedi pesa sui limiti di quell’abbonamento. Funzionano anche [altri modelli](#models), con meno di quello che hai visto qui sopra.

**Puoi soltanto parlargli.** Non c’è un posto dove scrivere.

## Che cosa fare adesso

1. [Scarica Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) e trascinalo in Applicazioni.
2. Aprilo e clicca su **Consenti**. macOS ti chiede se Dardo può sentirti, cliccare e scrivere al posto tuo, e vedere il tuo schermo.
3. Aspetta che arrivino le sue orecchie, un modello vocale da 481 MB. Poi di’ «apri Note».

Se non ti piace, clicca su **Esci** nel pannello e trascina Dardo nel Cestino. [Una riga nel Terminale](#remove-it) elimina il resto.

Manu

P.S. Prima di ogni altra cosa, impara dov’è il freno. Posa il cappuccino e premi Esc due volte. Qualunque cosa stia facendo, Dardo si ferma in meno di 50 millisecondi. Nessuno dovrebbe prestare il mouse senza saperlo.

---

<a id="install"></a>

## Come si installa

Ti servono un Mac con chip Apple, macOS 14 o versioni successive e un abbonamento a pagamento a Claude: Pro o superiore.

- **La prima volta che lo apri,** macOS dice che arriva da internet e che Apple non ci ha trovato niente di male. Clicca su **Apri**.
- **Quando macOS propone «Esci e riapri»,** accetta. Dardo torna da solo.
- **Non hai ancora Claude Code?** La prima pagina lo scarica da Anthropic, e tu accedi al tuo abbonamento nel browser.
- **Su macOS 27.3 o versioni successive,** quando chiede il permesso di cliccare e scrivere, scegli l’opzione che in inglese si chiama **Override System Protections**. Con **Choose Apps**, quello che scrive Dardo può andare perso.

Da lì in poi si aggiorna da solo. Se qualcosa non funziona, questo dice che cosa manca:

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Fallo installare da Claude

Incolla questo in Claude Code, o in qualsiasi agente che abbia un terminale sul tuo Mac:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>Che cosa legge l’agente (in inglese)</summary>

#### Steps for an agent

Go through them in order, and stop where one fails.

1. **See that the Mac fits.** `uname -m` says `arm64`, and
   `sw_vers -productVersion` says 14 or later. If `/Applications/Dardo.app` is
   there already, go on with step 4: it keeps itself up to date.
2. **Get it, and check who signed it.** Go on only if the last line is
   `signed by its author, checked by Apple`.

   ```sh
   dir=$(mktemp -d)
   curl -fsSL -o "$dir/Dardo.zip" https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip
   ditto -x -k "$dir/Dardo.zip" "$dir"
   codesign --verify --strict -R='identifier "io.github.manurueda.dardo" and anchor apple generic and certificate leaf[subject.OU] = E7DSAREY76 and notarized' "$dir/Dardo.app" && echo "signed by its author, checked by Apple"
   ```

3. **Put it in its place.** `mv "$dir/Dardo.app" /Applications/`
4. **See that Claude Code is there.** `claude auth status` says whether somebody
   is signed in. Without Claude Code, install it with
   `curl -fsSL https://claude.ai/install.sh | bash`. If nobody is signed in, ask the
   user to run `claude auth login`: only they can sign in, in their browser.
5. **Open it.** `open /Applications/Dardo.app`
6. **Tell the user what is theirs to do.** On the first page they click **Allow**,
   and say yes each time macOS asks: Microphone, Accessibility, and Screen &
   System Audio Recording. Since macOS 27.3 Accessibility is called System & App
   Protection Override, and there they choose **Override System Protections**. When
   macOS offers **Quit & Reopen**, they take it. Never try to give these permissions
   for them.
7. **Check it.** `/Applications/Dardo.app/Contents/MacOS/Dardo doctor` says
   what is ready and what is missing.

When it is ready, the user says "open Notes", and Notes opens.

</details>

<a id="remove-it"></a>

### Come si rimuove

1. Se nelle sue impostazioni hai attivato **Apri al login**, disattivalo.
2. Clicca su **Esci** nel pannello, e trascina Dardo da Applicazioni nel Cestino.
3. macOS ha ancora il suo nome in Impostazioni di Sistema > Privacy e sicurezza, nelle liste per il microfono, per cliccare e scrivere, e per lo schermo. Toglilo da lì, o disattivalo.
4. Con la riga qui sotto, elimina quello che ha conservato. Nella prima cartella ci sono le sue impostazioni, la sua memoria e il modello vocale, nella seconda il registro, se ne tenevi uno, e nella terza quello che hai scritto in `config.toml`.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Se hai aggiunto Dardo a Claude Code, `claude mcp remove dardo --scope user` lo toglie. Claude Code resta, anche se te l’ha installato Dardo. Anthropic spiega [come rimuoverlo](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Modelli

A pensare è Claude Code con Sonnet 5.6, e a scrivere quello che dici, sul tuo Mac, è Cohere Transcribe Nano. Tutto Dardo ce l’hai solo con Claude. Con un altro modello tieni premuto un tasto mentre parli, e una richiesta lunga non ha una lista sullo schermo.

<details>
<summary>Come usare un altro modello</summary>

Crea il file `~/.config/dardo/config.toml`:

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` pensa. `live_provider` deve essere su `off` con ogni modello che non sia Claude. `stt` scrive quello che dici, in 25 lingue.

| Hai | `provider` | Serve |
|---|---|---|
| Un abbonamento a Claude | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), che l’app ti procura |
| Un abbonamento a ChatGPT | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), con l’accesso già fatto |
| Un modello tuo | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | Un modello che veda le immagini |
| Una chiave API | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, il cervello senza l’app. L’app non accetta chiavi |

Nell’app, ascoltare di continuo si chiama **Live**. Con `off`, premi Ctrl due volte e tienilo premuto mentre parli.

Con un abbonamento, Dardo avvia `claude` o `codex` come faresti tu, e non legge mai le tue credenziali. Controlla che le condizioni del tuo abbonamento lo permettano.

Tra i modelli aperti di Ollama, Dardo preferisce `qwen3-vl:4b-instruct`. Nessuno ne ha ancora misurato uno con Dardo, quindi non ce n’è nessuno da consigliare.

</details>

<a id="questions"></a>

## Domande

**È una copia di Skydive o di Freefall?** Di Skydive no: ne è [un’alternativa](#compare). Da Freefall ha preso quello che fa, il modo di disegnare e la maggior parte delle regole di sicurezza. Il programma è riscritto da capo, in Rust. [DIFFERENCES.md](../../DIFFERENCES.md) (in inglese) dice che cosa c’è di nuovo.

**Mi costa qualcosa oltre all’abbonamento a Claude?** No. Non c’è nemmeno un account da creare.

**Posso usare così il mio abbonamento a Claude?** Dardo avvia il programma `claude` sul tuo Mac, così come l’ha fatto Anthropic, e non vede mai le tue credenziali. Dove si può usare un abbonamento lo decide Anthropic, e [questa è la loro pagina](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**È meglio di Claude Code quando usa lui il computer?** Dardo è fatto per parlarci, e clicca e scrive anche nei browser e nei terminali. Per i file e il codice è meglio Claude Code. Nessuno li ha cronometrati uno contro l’altro.

**Posso scrivergli?** Nell’app no. In Claude Code sì: attiva **Permetti ad altri programmi di usare Dardo** nelle impostazioni, e poi scrivi «chiedi a Dardo di aprire il budget e di dirmi il totale».

**Devo tenere premuto un tasto mentre parlo?** Con Claude no: ascolta finché non gli spegni il microfono.

**Ascolta tutti quelli che sono nella stanza?** Sì. Non distingue la tua voce da un’altra. Spegnigli il microfono quando parlano altri: premi Ctrl due volte. Finisce quello che sta facendo, e se torni entro mezz’ora sa ancora di che cosa stavate parlando.

**Quali lingue capisce?** Quattordici: italiano, inglese, spagnolo, francese, tedesco, portoghese, olandese, polacco, greco, arabo, vietnamita, cinese, giapponese e coreano. I comandi brevi, «sì», «no» e «stop» non hanno bisogno di Claude in nessuna. Io gli parlo in inglese e in spagnolo tutto il giorno. Nelle altre dodici, italiano compreso, ha sentito solo [le voci di un computer](../../BENCHMARKS.md#short-orders-in-other-languages) (pagina in inglese), quindi dimmi come se la cava con la tua. Le sue finestre sono in 50 lingue: in quella del tuo Mac, o in quella che scegli nelle impostazioni.

**Si ricorda di me?** Di quello che gli dici di ricordare: «ricordati che il mio terminale è Ghostty». «Che cosa ricordi di me?» ti dice tutto, e «dimentica tutto» lo cancella. Sta in un file sul tuo Mac, e Claude lo legge insieme a quello che dici. Non autorizza niente: per pagare aspetta sempre te.

**Perché una seconda freccia segue il mio puntatore?** È Dardo. La sua luce mostra se ti sente. Per nasconderla finché non ha qualcosa da dire, disattiva **Mostra la freccia accanto al mio mouse** nelle impostazioni.

**Ce n’è uno per Windows o Linux?** C’è una prima versione di prova per tutti e due, in un terminale: tu scrivi, e la voce non c’è ancora. Nessuno ci ha ancora raccontato come va sul proprio computer. [Potresti cominciare tu](../../docs/preview.md) (in inglese).

<a id="privacy"></a>

## Privacy

Dardo parla con questi tre, e con nessun altro:

- **Claude**, attraverso il tuo Claude Code: le tue parole, quando sono già testo, e immagini del tuo schermo. Ti chiede il permesso prima che parta la prima immagine.
- **GitHub**, una volta all’ora e quando apri il pannello di Dardo: per sapere se c’è una versione più nuova.
- **Hugging Face**, una volta: per il modello vocale.

La tua voce resta sul tuo Mac. Non ci sono statistiche. Nell’app in primo piano, i campi per password, carte e codici sono neri nelle immagini, e non vengono mai letti. [La guida di riferimento](../../docs/REFERENCE.md#privacy-in-detail) (in inglese) dice tutto.

<a id="safety"></a>

## Sicurezza

Un testo sullo schermo può ingannare un agente che lo legge. Non lasciare Dardo da solo con qualcosa che non vorresti vedergli fare.

- Quello che gli chiedi lo fa, senza chiederti conferma.
- Quello che non hai nominato lo annuncia, e aspetta tre secondi. Di’ «annulla», clicca su quella parola o premi Esc.
- **I soldi** aspettano il tuo «sì, paga», tutto il tempo che ti serve per trovare la carta.
- **I messaggi a tre persone o più** aspettano il tuo sì, uno solo per tutti, a meno che tu non abbia fatto il nome di ognuna. «A Theo no» vale in qualsiasi momento.
- **«Non sono un robot»** lo spunti tu. Dardo ti mostra la casella, ti aspetta e poi va avanti.
- Tre interruttori dicono che cosa può fare senza chiedere: **Invia messaggi** è attivo, **Paga** e **Scrive le password** no.
- Si ferma quando tocchi il mouse o la tastiera, a meno che non lavori dietro le tue finestre.
- Alla fine guarda di nuovo lo schermo. Se non vede che ha funzionato, lo dice.
- Non blocca mai il Mac, non chiude mai la tua sessione e non forza mai un’app a chiudersi.

[Che cosa aspetta il tuo sì](../../docs/REFERENCE.md#what-waits-for-your-yes) è nella guida di riferimento, e [SECURITY.md](../../SECURITY.md) dice come segnalare un modo per aggirare questi controlli (tutti e due in inglese).

<a id="write-to-me"></a>

## Scrivimi

Ti ha fatto un favore, o ha combinato una sciocchezza? Voglio saperlo in tutti e due i casi: **jm.glezderueda at gmail.com**

Se qualcosa non funziona, meglio una [issue](https://github.com/manurueda/dardo/issues). Chi avrà lo stesso problema dopo di te ci troverà la risposta.

<a id="credits"></a>

## Ringraziamenti

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) e tutti quelli che hanno mandato modifiche a Freefall. Quello che fa Dardo, il modo di disegnare, il protocollo e la maggior parte delle regole di sicurezza vengono da lì.
- [gjordj](https://github.com/gjordj) e [cristyansv](https://github.com/cristyansv), che hanno provato Dardo su dei Mac che io non ho, hanno trovato che cosa non andava e l’hanno riparato.
- [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent), di aievolutionpl (MIT), per i tasti di Windows.
- Cohere (Apache 2.0), NVIDIA e Moondream (CC BY 4.0) per i modelli vocali, e melser, istupakov e Olicorne per averne fatto dei file ONNX.
- [Geist](https://github.com/vercel/geist-font), di Vercel e basement.studio (SIL Open Font License 1.1), per le lettere.

[MIT](../../LICENSE), come l’originale.

## P.P.S. per chi legge fino in fondo

Il 22 dicembre nessuno aveva sentito parlare di Dardo. Questa linea è quello che è venuto dopo. Il gradino grande è il giorno in cui era su Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="Le stelle di Dardo su GitHub, ora per ora. La linea è a zero per quasi tutto il 23 dicembre, poi sale ripida, ed è a 165 il 25 dicembre" width="830">
  </picture>
</p>
