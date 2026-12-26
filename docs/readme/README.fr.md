<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <b>Français</b> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/logo-dark.webp"><img src="../../assets/readme/fr/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">Comment piloter votre Mac<br>les deux mains autour d’une tasse de café</h1>

<p align="center">Dites à votre Mac ce qu’il doit faire. Il regarde l’écran, clique, écrit et vérifie que ça a marché.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="Plus de 4 400 tests, tous au vert"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="La dernière version"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Étoiles"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="Pour macOS 14 ou plus récent, avec une puce Apple"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Authentifié par Apple"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Écrit en Rust"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="Licence MIT"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="Dardo fait quatre choses qu’on lui a demandées d’une traite. Elles forment une liste en haut à droite de l’écran, et ce qui est fait est rayé" width="830">
  </picture>
  <br><sub>Ceci est un dessin. Le film, en une seule prise et avec une horloge, viendra ensuite.</sub>
</p>

Dardo est un agent open source pour votre ordinateur, que vous dirigez à la voix. Il vous entend avec un modèle de reconnaissance vocale, sur votre propre Mac, et il réfléchit avec l’abonnement Claude ou ChatGPT que vous avez déjà, ou avec un modèle à vous.

Dardo est né de [Freefall, de Walid Boulanouar](https://github.com/walidboulanouar/freefall). C’en est une réécriture indépendante en Rust : un seul programme de 44 Mo, à la place d’une app Swift accompagnée d’un programme Python. [Ce qui change](../../DIFFERENCES.md) (en anglais).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Télécharger pour Mac</a></b>, ou <a href="#let-claude-install-it">laissez Claude l’installer pour vous</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/how-dark.webp"><img src="../../assets/readme/fr/how-light.webp" alt="Vous le dites, il regarde, il le fait" width="830"></picture></p>

## Ce que vous pouvez lui dire

<table>
<tr><th></th><th align="left">Vous dites</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>Tout de suite</b></td><td>« Ouvre Notes »</td><td>Ouvre Notes</td></tr>
<tr><td>« Descends »</td><td>Fait défiler la page</td></tr>
<tr><td>« Onglet suivant »</td><td>Passe à l’onglet suivant</td></tr>
<tr><td>« Appuie sur Enregistrer »</td><td>Appuie sur le bouton qui porte ce nom</td></tr>
<tr><td rowspan="2">✍️ <b>Écrire</b></td><td>« Écris que je serai en retard et envoie-le »</td><td>L’écrit là où se trouve votre curseur, et l’envoie</td></tr>
<tr><td>« Dis à Ana que jeudi à deux heures, ça me va »</td><td>Retrouve son mail et y répond</td></tr>
<tr><td rowspan="2">🔎 <b>Trouver</b></td><td>« C’est quand, mon déjeuner avec Marta ? »</td><td>Regarde dans votre calendrier et vous le dit</td></tr>
<tr><td>« Montre-moi où est l’horloge »</td><td>Vous la montre, sans cliquer sur rien</td></tr>
<tr><td rowspan="2">📋 <b>Tâches longues</b></td><td>« Trouve un train, mets-le dans mon calendrier et préviens Marta »</td><td>Fait les choses l’une après l’autre, et les raye d’une liste</td></tr>
<tr><td>« Fais ce que dit cette page »</td><td>Lit d’abord toutes les étapes, et raye chacune dès qu’il a vu que ça a marché</td></tr>
<tr><td rowspan="2">⏳ <b>Surveiller</b></td><td>“Tell me when the second tab is done”</td><td>Surveille cet onglet de votre terminal, et dit quand Claude Code ou Codex a fini ou vous demande quelque chose. En anglais ou en espagnol pour l’instant</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>L’écrit là une fois, et l’envoie</td></tr>
<tr><td rowspan="2">📌 <b>Retenir</b></td><td>« Mets du lait sur ma liste »</td><td>Le note. Votre liste reste en petit dans un coin de l’écran</td></tr>
<tr><td>« Retiens que j’utilise Safari »</td><td>En tient compte à partir de là</td></tr>
<tr><td>💳 <b>Payer</b></td><td>« Paie la facture d’eau »</td><td>S’y rend, vous dit combien ça coûte et attend votre « oui, effectue le paiement »</td></tr>
<tr><td rowspan="2">✋ <b>Arrêter</b></td><td>« Annuler »</td><td>S’arrête</td></tr>
<tr><td>Esc, deux fois</td><td>Arrête tout, en moins de 50 millisecondes</td></tr>
</table>

Il comprend 14 langues. « Ouvre Notes », « descends » et « appuie sur Enregistrer » se font tout de suite dans chacune d’elles. [Tout ce qu’il comprend](../../docs/REFERENCE.md#what-you-can-say) (en anglais).

À vous qui avez un Mac,

Deux jours. C’est le temps qu’ont duré mes crédits quand j’ai utilisé Skydive.

Dardo n’a pas de crédits. Et vous pouvez en lire chaque ligne avant de le laisser approcher de votre souris.

Voici ce qui vous attend.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/list-dark.webp"><img src="../../assets/readme/fr/list-light.webp" alt="Demandez trois choses. Il fait les trois." width="830"></picture>

Elles apparaissent dans une liste, où elles sont rayées une à une. Demandez-en une autre pendant qu’il travaille, et elle s’ajoute aux autres. Si vous l’arrêtez, dites « continue », et il reprend là où il en était.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/write-dark.webp"><img src="../../assets/readme/fr/write-light.webp" alt="Vous parlez. Il écrit." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/mouse-dark.webp"><img src="../../assets/readme/fr/mouse-light.webp" alt="Il travaille. La souris reste à vous." width="410"></picture>

Dans n’importe quelle app, là où se trouve votre curseur. Dites ensuite « envoie-le ».<br>Activez **Travailler derrière mes fenêtres**, et continuez ce que vous faisiez.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/cancel-dark.webp"><img src="../../assets/readme/fr/cancel-light.webp" alt="Trois secondes pour changer d’avis." width="830"></picture>

Avant d’envoyer, de supprimer ou de fermer quelque chose que vous n’aviez pas demandé, il vous prévient. « Annuler » suffit. Dans les réglages, vous choisissez : d’une à dix secondes, une question à chaque fois, ou aucune attente.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/pay-dark.webp"><img src="../../assets/readme/fr/pay-light.webp" alt="Pas un centime ne part sans que vous en ayez parlé." width="830"></picture>

Il vous dit combien ça coûte et à qui va l’argent, puis il attend. Il ne paie que si vous dites « oui, effectue le paiement », parce qu’un « oui » tout court pourrait s’adresser à quelqu’un d’autre dans la pièce. Une question de trop ? Activez **Payer** dans les réglages, et l’achat que vous avez demandé se fait au bout de trois secondes. S’il ne sait pas si un paiement est passé, il vous demande avant de payer une deuxième fois.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/word-dark.webp"><img src="../../assets/readme/fr/word-light.webp" alt="Un mot suffit." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/where-dark.webp"><img src="../../assets/readme/fr/where-light.webp" alt="Vous cherchez ? Il vous montre où." width="410"></picture>

Dites « quand je dis mail, ouvre mes mails ». Ensuite, « mail » suffit. Un seul mot peut aussi valoir pour cinq choses à la suite.<br>Demandez où se trouve quelque chose. Il l’entoure d’un cercle, et ne clique sur rien.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/home-dark.webp"><img src="../../assets/readme/fr/home-light.webp" alt="Votre voix reste sur votre Mac." width="830"></picture>

Un modèle sur votre Mac la transforme en texte. Claude reçoit les mots, et une image de l’écran quand il en a besoin. Sur cette image, les champs pour les mots de passe, les cartes et les codes sont noirs dans l’app au premier plan.

### Le reste tient dans un petit panneau

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Son panneau : son état, avec les touches et l’interrupteur qui coupent son micro, vos dernières demandes, l’interrupteur pour travailler derrière les fenêtres, les tokens du jour, Settings (réglages) et Quit (quitter)" width="460"></picture>

Cliquez sur la flèche dans la barre des menus. Vous voyez vos dernières demandes, ce qui n’a pas marché et ce qu’il a consommé aujourd’hui. L’interrupteur du haut coupe son micro, et la touche Contrôle aussi, si vous appuyez deux fois. Ce qu’il est en train de faire continue.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/window-dark.webp"><img src="../../assets/readme/fr/window-light.webp" alt="Sa fenêtre, ouverte sur ce que vous pouvez lui dire : à gauche une liste de pages, à droite les phrases, avec ce que fait chacune et un bouton pour l’essayer" width="830"></picture>

Cette fenêtre s’ouvre avec **Réglages**, dans le panneau. Vous y trouvez ce que vous pouvez lui dire, souvent avec un bouton pour essayer. Il y a aussi vos mots, vos raccourcis, ce que chaque nouvelle version a apporté et tout ce que vous avez demandé, étape par étape.

</div>

<a id="compare"></a>

## Dardo, Skydive et les autres

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/hours-dark.webp"><img src="../../assets/readme/fr/hours-light.webp" alt="Combien d’heures par semaine chacun peut vous écouter. Dardo : les 168. Skydive : 25 avec l’abonnement à 500 $ par mois, 10 à 200 $ et 5 à 100 $" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Gratuit</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Réfléchit avec un abonnement que vous avez peut-être</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ Votre voix reste sur votre ordinateur</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 Aucune touche à maintenir</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ La souris reste à vous pendant qu’il travaille</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Envoie des images, pas une vidéo en direct</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Vérifié par Apple</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 Son code est ouvert</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Fonctionne en Europe</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ Vous pouvez aussi lui écrire</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Jeux et vidéos</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ oui &nbsp; 🟡 en partie, ou si vous le configurez &nbsp; ❌ non

**Prenez Skydive** si vous voulez quelque chose pour les jeux et les vidéos.

**Prenez Dardo** si vous voulez parler à votre Mac toute la journée sans surveiller un compteur, ou si votre voix doit rester à la maison.

<sub>Ce que vous demandez à Dardo compte dans les limites de votre abonnement Claude. L’écoute, non. Les informations viennent des pages de chaque projet, telles qu’elles étaient le 24 décembre 2026 : <a href="https://openai.com/index/meet-skydive/">Skydive</a> et <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">son aide</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 et <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## Ce qu’il a dans le ventre

| | |
|---|---|
| 🎙️ **Il entend** | Cohere Transcribe Nano, sur votre Mac. Une phrase lui prend 58 ms |
| 🧠 **Il réfléchit** | Claude Sonnet 5.6, via votre propre Claude Code. Il écrit toutes les étapes d’un coup, une par ligne |
| 👀 **Il voit** | Une image de l’écran, et ce qui s’y trouve d’après macOS |
| 🖱️ **Il agit** | De vrais clics et de vraies touches. Un clic prend 2 ms |
| 🔁 **Il vérifie** | Une étape compte comme faite quand l’app le montre : le texte est dans son champ, l’onglet a disparu |
| 🦀 **Il est** | Un seul programme en Rust, 44 Mo. Pas de serveur, pas de compte, pas de port ouvert |

[ARCHITECTURE.md](../../ARCHITECTURE.md) (en anglais) suit une demande tout au long de ce chemin, milliseconde par milliseconde.

## Est-il rapide ?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/speed-dark.webp"><img src="../../assets/readme/fr/speed-light.webp" alt="Dardo à côté du code Python dont il est né. Première action d’une demande écrite : 0,97 s, contre 1,32 s. Première action d’une demande orale : 1,9 s, contre 1,8 s, et là Dardo est donc plus lent. Demandes orales réussies : 27 sur 30, contre 25 sur 30. Questions posées dans les 24 demandes écrites : 8, contre 28. Se met à écouter : 22 ms, contre 119 ms. Mémoire avec le modèle vocal : 597 Mo, contre 648 Mo" width="830"></picture></p>

« Ouvre Notes », « descends » et d’autres petites choses se passent de Claude. Elles se font moins d’une demi-seconde après votre dernier mot. Pour tout le reste, Claude doit réfléchir, et c’est ce que montre le graphique.

Les barres grises, c’est le code Python de Freefall dont Dardo est né, avec le même Claude et les mêmes demandes. [BENCHMARKS.md](../../BENCHMARKS.md) (en anglais) dit comment c’est mesuré, et ce qui ne l’est pas.

### Et pour un travail entier ?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/jobs-dark.webp"><img src="../../assets/readme/fr/jobs-light.webp" alt="Combien de temps prennent des travaux entiers, de votre dernier mot jusqu’à ce que Dardo dise que c’est fait. Descends : 0,4 seconde. Dis à Ana que j’ai dix minutes de retard : 1,5. Où est-ce que je change mon adresse ici : 1,5. Mets dans mon panier le moins cher qui arrive demain : 1,7. Résous ce sudoku : 9,3. Mets dans mon calendrier la réunion dont parle Laura : 11,5. Achète le déca le moins cher, un paquet, et paie : 12,1. Écris aux quatre créateurs de cette page qui parlent d’IA : 14,6" width="830"></picture></p>

De votre dernier mot jusqu’au moment où il dit que c’est fait. Il a payé comme il le fait quand **Payer** est activé : les trois secondes pendant lesquelles vous pouvez encore dire « annuler » sont comprises. Quatre messages le sont aussi, chacun sur ce que la personne avait publié. C’est une voix d’ordinateur qui a parlé, en anglais et sur des pages à nous : personne n’a donc reçu de message, et rien n’a été payé.

### Et à côté d’un autre ?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/fr/race-dark.webp"><img src="../../assets/readme/fr/race-light.webp" alt="Dardo et Glide avec les mêmes 14 petits ordres sur le même Mac, trois fois chacun. Réussis : Dardo 42 sur 42, Glide 20 sur 42. Dans une fenêtre du Mac, Glide est plus rapide pour ce qu’il sait faire, 0,03 seconde pour un clic là où Dardo en met 0,3. Sur une page web, seuls le défilement et la saisie de Glide ont réussi à chaque fois" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) est un autre agent open source pour le Mac. Les deux ont reçu les mêmes 14 petits ordres sur le même Mac, trois fois chacun. Un point plein est un essai réussi, et le nombre dit combien de temps il a pris.

Là où Glide n’a pas besoin de modèle, il est plus rapide que Dardo : 0,03 seconde pour un clic, et Dardo en met 0,3. Quand un modèle est nécessaire, il s’en remet au petit modèle du Mac, qui s’est le plus souvent perdu. Dans Chrome, deux de ses trois clics sur un bouton ne sont jamais arrivés, et il a dit qu’il avait appuyé dessus. Dardo, lui, regarde la page pour voir si ça a marché.

Les deux ont reçu les ordres par écrit, en anglais : le temps de les entendre n’est donc pas compté. Glide a tourné tel qu’il est livré. On peut aussi lui donner un modèle plus grand, et ça, nous ne l’avons pas encore mesuré. Nous avons fait ces mesures nous-mêmes le 24 décembre 2026, et [BENCHMARKS.md](../../BENCHMARKS.md) (en anglais) dit comment.

## Et maintenant, les mauvaises nouvelles

**Il fait des erreurs, et il les fait avec votre souris.** Dans notre propre test, il a réussi 27 demandes orales sur 30. Les trois autres, non.

**Il lui faut un abonnement Claude payant.** Ce que vous demandez compte dans les limites de cet abonnement. [D’autres modèles](#models) marchent aussi, avec moins de ce que vous avez vu plus haut.

**Vous pouvez seulement lui parler.** Il n’y a pas d’endroit où écrire.

## Ce qu’il vous reste à faire

1. [Téléchargez Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) et glissez-le dans Applications.
2. Ouvrez-le et cliquez sur **Autoriser**. macOS vous demande si Dardo peut vous entendre, cliquer et taper à votre place, et voir votre écran.
3. Attendez que ses oreilles arrivent, un modèle vocal de 481 Mo. Puis dites « ouvre Notes ».

S’il ne vous plaît pas, cliquez sur **Quitter** dans le panneau et glissez Dardo dans la corbeille. [Une ligne dans le Terminal](#remove-it) supprime le reste.

Manu

P.-S. : Avant toute autre chose, apprenez où est le frein. Posez la tasse et appuyez deux fois sur Esc. Quoi que Dardo soit en train de faire, il s’arrête en moins de 50 millisecondes. Personne ne devrait prêter sa souris sans savoir ça.

---

<a id="install"></a>

## Installation

Il vous faut un Mac avec une puce Apple, macOS 14 ou plus récent, et un abonnement Claude payant : Pro ou supérieur.

- **La première fois que vous l’ouvrez,** macOS dit qu’il vient d’Internet et qu’Apple n’y a rien trouvé de mauvais. Cliquez sur **Ouvrir**.
- **Quand macOS propose « Quitter et rouvrir »,** acceptez. Dardo revient tout seul.
- **Vous n’avez pas encore Claude Code ?** La première page va le chercher chez Anthropic, et vous vous connectez à votre abonnement dans le navigateur.
- **Sur macOS 27.3 ou plus récent,** quand il demande le droit de cliquer et de taper, choisissez l’option qui s’appelle en anglais **Override System Protections**. Avec **Choose Apps**, ce que Dardo écrit peut se perdre.

À partir de là, il se met à jour tout seul. Si quelque chose ne marche pas, ceci dit ce qui manque :

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Laissez Claude l’installer

Collez ceci dans Claude Code, ou dans n’importe quel agent qui a un terminal sur votre Mac :

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>Ce que lit l’agent (en anglais)</summary>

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

### Désinstallation

1. Si vous avez activé **Ouvrir avec la session** dans ses réglages, désactivez-le.
2. Cliquez sur **Quitter** dans le panneau, et glissez Dardo du dossier Applications dans la corbeille.
3. macOS garde encore son nom dans Réglages Système > Confidentialité et sécurité, dans les listes pour le micro, pour cliquer et taper, et pour l’écran. Retirez-le de là, ou désactivez-le.
4. Avec la ligne ci-dessous, supprimez ce qu’il a gardé. Le premier dossier contient ses réglages, sa mémoire et le modèle vocal, le deuxième le journal, si vous en teniez un, et le troisième ce que vous avez écrit dans `config.toml`.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Si vous avez ajouté Dardo à Claude Code, `claude mcp remove dardo --scope user` l’en retire. Claude Code reste, même si c’est Dardo qui l’a installé pour vous. Anthropic explique [comment le supprimer](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Modèles

C’est Claude Code, avec Sonnet 5.6, qui réfléchit, et Cohere Transcribe Nano qui écrit ce que vous dites, sur votre Mac. Il n’y a qu’avec Claude que vous avez tout Dardo. Avec un autre modèle, vous maintenez une touche enfoncée pendant que vous parlez, et une longue demande n’a pas de liste à l’écran.

<details>
<summary>Comment utiliser un autre modèle</summary>

Créez le fichier `~/.config/dardo/config.toml` :

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` réfléchit. `live_provider` doit être sur `off` avec tout autre modèle que Claude. `stt` écrit ce que vous dites, en 25 langues.

| Vous avez | `provider` | Il faut |
|---|---|---|
| Un abonnement Claude | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), que l’app va chercher pour vous |
| Un abonnement ChatGPT | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), avec votre session ouverte |
| Un modèle à vous | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | Un modèle qui voit les images |
| Une clé d’API | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, le cerveau sans l’app. L’app ne prend pas de clés |

Dans l’app, écouter tout le temps s’appelle **Live**. Avec `off`, appuyez deux fois sur Contrôle et gardez la touche enfoncée pendant que vous parlez.

Avec un abonnement, Dardo lance `claude` ou `codex` comme vous le feriez, et ne lit jamais vos identifiants. Vérifiez que les conditions de votre abonnement le permettent.

Parmi les modèles ouverts d’Ollama, Dardo préfère `qwen3-vl:4b-instruct`. Personne n’en a encore mesuré un seul avec Dardo : il n’y en a donc aucun à recommander.

</details>

<a id="questions"></a>

## Questions

**Est-ce une copie de Skydive ou de Freefall ?** De Skydive, non : c’est [une alternative](#compare). De Freefall, il tient ce qu’il fait, sa façon de dessiner et la plupart de ses règles de sécurité. Le programme, lui, est réécrit, en Rust. [DIFFERENCES.md](../../DIFFERENCES.md) (en anglais) dit ce qui est nouveau.

**Est-ce que ça me coûte autre chose que mon abonnement Claude ?** Non. Il n’y a pas de compte à créer non plus.

**Puis-je utiliser mon abonnement Claude de cette façon ?** Dardo lance le programme `claude` sur votre Mac, tel qu’Anthropic l’a fait, et ne voit jamais vos identifiants. Où un abonnement peut servir, c’est à Anthropic de le dire, et [voici leur page](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**Est-ce mieux que Claude Code quand il se sert lui-même de l’ordinateur ?** Dardo est fait pour qu’on lui parle, et il clique et écrit aussi dans les navigateurs et les terminaux. Pour les fichiers et le code, Claude Code est meilleur. Personne n’a chronométré l’un contre l’autre.

**Puis-je lui écrire ?** Pas dans l’app. Dans Claude Code, oui : activez **Laisser d’autres programmes utiliser Dardo** dans les réglages, puis écrivez « demande à Dardo d’ouvrir le budget et de me dire le total ».

**Dois-je maintenir une touche enfoncée pendant que je parle ?** Pas avec Claude : il écoute jusqu’à ce que vous coupiez son micro.

**Est-ce qu’il écoute tout le monde dans la pièce ?** Oui. Il ne distingue pas votre voix d’une autre. Coupez son micro quand d’autres parlent : appuyez deux fois sur Contrôle. Il finit ce qu’il est en train de faire, et si vous revenez dans la demi-heure, il sait encore de quoi vous parliez.

**Quelles langues comprend-il ?** Quatorze : français, anglais, espagnol, allemand, italien, portugais, néerlandais, polonais, grec, arabe, vietnamien, chinois, japonais et coréen. Les ordres courts, « oui », « non » et « stop » se passent de Claude dans toutes. Moi, je lui parle anglais et espagnol toute la journée. Dans les douze autres, français compris, il n’a entendu que [les voix d’un ordinateur](../../BENCHMARKS.md#short-orders-in-other-languages) (page en anglais), alors dites-moi ce que ça donne avec la vôtre. Ses fenêtres existent en 50 langues : dans celle de votre Mac, ou dans celle que vous choisissez dans les réglages.

**Est-ce qu’il se souvient de moi ?** De ce que vous lui dites de retenir : « retiens que mon terminal est Ghostty ». « Qu’est-ce que tu as retenu sur moi ? » vous dit tout, et « oublie tout » l’efface. C’est dans un fichier sur votre Mac, et Claude le lit avec ce que vous dites. Ça n’autorise rien : pour payer, il vous attend toujours.

**Pourquoi une deuxième flèche suit-elle mon pointeur ?** C’est Dardo. Sa lumière montre s’il vous entend. Pour la cacher tant qu’il n’a rien à dire, désactivez **Afficher la flèche à côté de ma souris** dans les réglages.

**Y en a-t-il un pour Windows ou Linux ?** Il y a un premier aperçu des deux, dans un terminal : vous lui écrivez, il n’a pas encore de voix. Personne ne nous a encore dit ce que ça donne sur son propre ordinateur. [À vous d’ouvrir le bal](../../docs/preview.md) (en anglais).

<a id="privacy"></a>

## Vie privée

Dardo parle à ces trois-là, et à personne d’autre :

- **Claude**, via votre propre Claude Code : vos mots, une fois transformés en texte, et des images de votre écran. Il vous demande votre accord avant que la première image ne parte.
- **GitHub**, une fois par heure et quand vous ouvrez le panneau de Dardo : pour savoir s’il y a une version plus récente.
- **Hugging Face**, une fois : pour le modèle vocal.

Votre voix reste sur votre Mac. Il n’y a pas de statistiques. Dans l’app au premier plan, les champs pour les mots de passe, les cartes et les codes sont noirs dans les images, et ne sont jamais lus. [La référence](../../docs/REFERENCE.md#privacy-in-detail) (en anglais) dit tout.

<a id="safety"></a>

## Sécurité

Un texte à l’écran peut tromper l’agent qui le lit. Ne laissez pas Dardo seul avec quelque chose que vous ne voudriez pas le voir faire.

- Il fait ce que vous demandez, sans demander confirmation.
- Ce que vous n’avez pas mentionné, il l’annonce, et il attend trois secondes. Dites « annuler », cliquez sur ce mot ou appuyez sur Esc.
- **L’argent** attend votre « oui, effectue le paiement », tout le temps qu’il vous faut pour trouver votre carte.
- **Les messages à trois personnes ou plus** attendent votre oui, un seul pour tous, sauf si vous avez nommé chaque personne vous-même. « Pas à Theo » compte, à tout moment.
- **« Je ne suis pas un robot »**, c’est à vous de le cocher. Dardo vous montre la case, vous attend, puis continue.
- Trois interrupteurs disent ce qu’il peut faire sans demander : **Envoyer des messages** est activé, **Payer** et **Taper des mots de passe** sont désactivés.
- Il s’arrête quand vous touchez la souris ou le clavier, sauf s’il travaille derrière vos fenêtres.
- À la fin, il regarde à nouveau l’écran. S’il ne voit pas que ça a marché, il le dit.
- Il ne verrouille jamais le Mac, ne ferme jamais votre session et ne force jamais une app à quitter.

[Ce qui attend votre oui](../../docs/REFERENCE.md#what-waits-for-your-yes) est dans la référence, et [SECURITY.md](../../SECURITY.md) dit comment signaler un moyen de contourner ces contrôles (les deux en anglais).

<a id="write-to-me"></a>

## Écrivez-moi

Vous a-t-il rendu service, ou a-t-il fait une bêtise ? Les deux m’intéressent : **jm.glezderueda at gmail.com**

Si quelque chose ne marche pas, une [issue](https://github.com/manurueda/dardo/issues) vaut mieux. La prochaine personne qui aura le même souci y trouvera la réponse.

<a id="credits"></a>

## Crédits

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) et toutes les personnes qui ont envoyé des modifications à Freefall. Ce que fait Dardo, sa façon de dessiner, son protocole et la plupart de ses règles de sécurité viennent de là.
- [gjordj](https://github.com/gjordj) et [cristyansv](https://github.com/cristyansv), qui ont essayé Dardo sur des Mac que je n’ai pas, y ont trouvé ce qui n’allait pas et l’ont réparé.
- [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent), d’aievolutionpl (MIT), pour les touches de Windows.
- Cohere (Apache 2.0), NVIDIA et Moondream (CC BY 4.0) pour les modèles vocaux, et melser, istupakov et Olicorne pour en avoir fait des fichiers ONNX.
- [Geist](https://github.com/vercel/geist-font), de Vercel et basement.studio (SIL Open Font License 1.1), pour les lettres.

[MIT](../../LICENSE), comme l’original.

## P.-P.-S. pour qui lit jusqu’au bout

Le 22 décembre, personne n’avait entendu parler de Dardo. Cette courbe, c’est ce qui est venu après. La grande marche, c’est le jour où il était sur Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="Les étoiles de Dardo sur GitHub, heure par heure. La courbe est à zéro pendant presque tout le 23 décembre, puis elle grimpe en flèche, et elle est à 165 le 25 décembre" width="830">
  </picture>
</p>
