# The README, in every language

[README.md](../../README.md) and the pages beside this one are made. Nobody edits them.

| What | Where |
|---|---|
| Every word, also those inside the pictures | `texts/en.md`, `texts/es.md` and so on: one file for each language |
| What stands where on the page | `page.md`, for all languages |
| How the pictures look | `pictures/`, for all languages |

## Change a text

1. Change it in `texts/en.md`, and in the other languages. Each heading is the name of a text, and what is under it is the text.
2. `cargo run -p dardo-readme` writes all pages.
3. Is the text inside a picture? Then `docs/readme/pictures.sh` draws them again. `docs/readme/pictures.sh es` draws only the Spanish ones.

A test fails when a page is older than its texts, when a language lacks a text, or when a picture is not there.

No test sees that a text says something else in another language by now. What has changed in English since somebody last worked on the French one:

```sh
git diff $(git log -1 --format=%h -- docs/readme/texts/fr.md) -- docs/readme/texts/en.md
```

`pictures/window/` has Dardo's own window, and its own code draws that, on a Mac: `cargo run -p dardo-ui --example shots -- FOLDER`, and
then `cwebp -q 92 FOLDER/say-en-dark.png -o docs/readme/pictures/window/en-dark.webp`, and so on. Do that when the window has changed.

It has the card that asks before a payment, too, in English and Spanish: `cargo run -p dardo-stage --features testing --example payments -- FOLDER
readme`, then `cwebp -q 90 FOLDER/pay-en-dark.png -o docs/readme/pictures/window/pay-en-dark.webp`. The other languages show the question
without its card until theirs are drawn (`PAYS` in `cards.js`).

## Add a language

1. Copy `texts/en.md` to `texts/nl.md`, and translate what is under the headings. The headings stay. The first line is the name of the language, as it calls itself.
2. Add `"nl"` to `LANGUAGES` in `src/main.rs`. That is also the order of the links at the top of the page.
3. `docs/readme/pictures.sh nl`, and then `cargo run -p dardo-readme`.
4. Let somebody else read it who speaks the language.

## What to keep in mind

- `{root}` in a link is the way to the root of the repository. `<br>` begins a new line, `*word*` in what Dardo says is what matters in it.
- `write.sure` says how many letters of `write.heard` are bright: that far Dardo is sure of the words.
- The pictures make room for long words by themselves. Look at them all the same.
- Dardo's own letters are Latin. For all others the system has some: `--letters` in `pictures/kit.css` says which, and `--close` how close they stand.
- What one says to Dardo on the page has to work: “Open Notes” without Claude, and the words for no, stop and paying as `brain/text/src/answers.rs` has them.
- What stands in Dardo's own windows has the words that they have on a Mac in that language: `brain/language/src` has them. Where Dardo is not written in a language yet, they are in English: **Allow**, **Quit**, **Open at login**.
- A number comes from [BENCHMARKS.md](../../BENCHMARKS.md), or from the page that `compare.sources` names. Change both together.
