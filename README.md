<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/dardo-logo-dark.png">
    <img src="assets/dardo-logo-light.png" alt="Dardo" width="320">
  </picture>
</p>

<p align="center">Tell your Mac what to do. It looks at the screen, clicks, types, and checks that it worked.</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/stage-dark.png">
    <img src="assets/stage-light.png" alt="It answers a mail. Beside its pointer the words light up as it writes them" width="760">
  </picture>
</p>

Dardo is an open-source agent for your computer that you talk to. It hears you
with a speech model on your own Mac, and it thinks with the Claude or ChatGPT
plan you already have, with an API key, or with a model of your own.

Dardo began as
[Freefall by Walid Boulanouar](https://github.com/walidboulanouar/freefall),
and is an independent rewrite of it in Rust: one
program of 32 MB in place of a Swift app with a Python program beside it.
[What is different](DIFFERENCES.md).

## Install

You need a Mac with Apple silicon, macOS 14 or later, and a paid Claude plan: Pro
or more.

1. **Get it.** Download
   [Dardo for Mac](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip).
   In your Downloads, double-click it if it is still a zip, and drag Dardo to
   Applications.
2. **Open it.** The first time, macOS says that it came from the internet and that
   Apple found nothing bad in it. Click **Open**.
3. **Click Allow** on its first page. One after another, macOS asks whether
   Dardo may hear you, click and type for you, and see your screen. When it
   offers **Quit & Reopen**, take it: Dardo comes back by itself. If you have no
   Claude Code yet, the page gets it first, and you sign in to your Claude plan in
   the browser.

Then a list at the top right of the screen has four things to try, to begin with.
Above them it says how far its speech model is, 481 MB that come meanwhile. When it
is here, say "open Notes". From here on Dardo keeps itself up to date.

So far it has run on one Mac (M3 Max, macOS 27). If it does not work on yours,
open an [issue](https://github.com/manurueda/dardo/issues).

### Let Claude install it

Paste this into Claude Code, or into any agent with a terminal on your Mac:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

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
   System Audio Recording. When macOS offers **Quit & Reopen**, they take it.
   Never try to give these permissions for them.
7. **Check it.** `/Applications/Dardo.app/Contents/MacOS/Dardo doctor` says
   what is ready and what is missing.

When it is ready, the user says "open Notes", and Notes opens.

### From source

You need [Rust](https://rustup.rs) 1.92 or later and Apple's command line tools
(`xcode-select --install`).

```sh
git clone https://github.com/manurueda/dardo
cd dardo
SIGN=local mac/program/package/build.sh
open target/package/Dardo.app
```

`SIGN=local` signs the app with a certificate made for your Mac, in a keychain of
its own. With it macOS keeps the permissions you gave when you build again. A
release has another signature, so your own build tells you when there is one and
does not take it.

## Use

Just talk. It listens from the start, your words become text on your Mac, and it
begins a moment after you stop. What needs no thinking happens at once: "scroll
down", "a bit further up", "next tab", "go to the budget tab", "type I'll be late
and send it", "take a screenshot". The name of a button is enough, too: "press Save".
So is that of something in a menu, which stays closed. "Turn off Bluetooth" presses
that switch when you see it on the screen, and leaves it alone when it is off already.
You can say all this in any language that it hears, whichever one the app is in. Outside
English and Spanish only "type …" takes a moment longer, and an app whose name you say in
another alphabet than it has.
What is open already does not open again: "open Figma" goes to the app, or to the tab
that has it. "Copy the screen" puts a picture of it into the clipboard, and you see
that for a moment, as macOS does only with those that it saves.

- **Live** is that listening. A click on the arrow in the menu bar shows how it is,
  with the switch that mutes it. **Control twice** does that from anywhere, and
  twice again unmutes it; beside the switch you can pick other keys. That stops
  nothing: what it is doing goes on to its end, and for half an hour you can go on
  from there. "Mute" and "deja de escuchar" mute it too, and end what it is doing. To
  say one thing while it is muted, keep Control down the second time. While another
  app uses the microphone, as on a call, it hears nothing and says so, and it listens
  again by itself afterwards, or at once with Control twice. A MacBook with its lid
  closed turns its own microphone off: then it needs a headset, and says so.
- **What you asked for last** is under that, and what it does now comes first. A
  click on one opens the **history** there: the last 200, by day, with what was done
  for each, how long it took, and why it did not work or what it asked you. **Copy**
  gives you that as text, for a report. It begins empty when the app starts, unless
  it may keep what you ask: then it also has small pictures of what it opened.
- **Work behind my windows**, below, lets you go on with your mouse and keyboard
  meanwhile, also when you turn it on while it works. Some apps ignore clicks while
  they are behind. Without it, it uses your mouse and keyboard, and stops when you
  touch them. The two switches have nothing to do with each other: you can have both.
- **Its arrow** is lit while it hears you and gray while it does not, and a light
  runs through it while it thinks. The first time that you see each, it says beside
  it what that means. If you do not want it beside your mouse all the time, turn off
  **Show the arrow beside my mouse** in the settings: then it only comes when it has
  something to say or to ask, or while it works. Your screenshots, your recordings
  and a screen that you share have Dardo in them, as any other app, until you turn
  off **Show Dardo in screenshots and recordings** there.
- **My words**, a page of its window, are the names it should know: your products,
  people, places. It hears them better then, and writes them as you do. You can
  also say "learn Supabase". If it got one wrong, say so, and that one is gone.
  The names of your apps, and of the tabs and windows that are open, it knows by
  itself.
- **Shortcuts** are words of your own for something longer. Say "when I say mail,
  open Gmail", and from then on "mail" is enough. One can stand for all that you can
  ask for, also for several things at once. Its window has a page where you see them,
  change them and take them away. "One", "two" and "three" go to that tab of the
  terminal without your help, and you can turn that off there.
- **What you have to do** can be a list of your own. "Put buying milk on my list"
  writes it down, "what do I have to do?" shows you all of it, and "I have the milk"
  takes it off. It stays on your Mac from one day to the next. The list comes at the
  top right of the screen when it changes. The rest of the time its first line is
  small at the bottom right: a click opens the list, and a switch in the settings
  takes that away.
- **What it should remember** it keeps when you say so: "remember that my terminal is
  Ghostty", "from now on write to Marta formally". It tells you what it kept, and goes
  by that from then on, also tomorrow. "What do you remember about me?" tells you all of
  it, "forget what my terminal is" takes one away, and "forget everything" all of it,
  after a yes. Only what you say yourself is kept, and never a password, a code or a
  card. It allows nothing: what pays, sends or deletes goes by your settings and by what
  you ask for then. Your model reads it with what you say.
- **A long request** gets a list at the top right of the screen: its parts, crossed
  off one by one. Close it, and the part it is at is small at the bottom right. What
  you add while it works joins the list, and it is not done before all of it is. A
  part that needs your word waits for you, until you ask for something else.
- **A written procedure**, "do what this page says", gets a line for each of its steps,
  up to 40. It is read to its end first. A step is crossed off once the screen shows
  that it worked, and at the end you hear how many are done, and which are not and why.
  When it is broken off, by you or by a limit of Claude, you hear how far it got, and
  "go on" takes the first open one, for a day.
- **Messages to three people or more** are a list, too, of up to twelve: who gets one,
  and the message word for word, or what a long one is about. You see it before anything
  goes out, and then they go out one after another. When you have named all of them
  yourself, nobody asks you. When Dardo had to find out who they are, as in a note, one
  yes is for all of it, or say first what to change: "not to Theo".
- **What you ask for while it is at something** waits there in a colour of its own,
  also when there is no list, until its turn comes. Hide it, and it is still done;
  say "not the court" and it is not.
- **What did not work** is on a card with what it tried. **Report this**, on that
  card or said aloud, opens an issue on GitHub that is written already. You read it
  there, and send it yourself.
- **Without internet** its arrow is red, with a small sign beside it. It still
  hears you, and does what needs no thinking. The rest waits, and it goes on when
  the internet is back. When Claude is slow to answer, it says that it heard you,
  and what you say meanwhile is added.
- **Its window** has a list of pages at the left: what you can say, what each version
  brought, your words, your shortcuts, the history and the settings. The last four open
  by their names, like an app: "open Dardo's settings", "abre el historial de Dardo",
  "open my words in Dardo". So does "the Dardo menu". It sees them, and changes a
  setting when you name it: "turn off Live in Dardo".
- **What's new** in a newer version is in the middle of the screen once you pause:
  a few things, and what to say to try each. What you have tried is crossed off,
  and after a minute all of it goes. "What's new?" brings it back.
- "**Stop**", or **Esc twice**, stops everything. When nothing runs and you are
  talking, as on a phone call, Esc twice mutes the microphone, and Esc twice again
  unmutes it.
- "**Cancel**" stops everything, too, and then says no to what the app in front of
  you asks, such as whether a tab may close, or whether to delete Dardo's own
  history. When something was running, you may have meant that alone: then a
  question that you can write in stays until you say it again.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/box-dark.png">
    <img src="assets/box-light.png" alt="Its menu: how it is, with the keys and the switch that mute it, what was asked for last, the switch to work behind the windows, the tokens of today, Settings and Quit" width="460">
  </picture>
</p>

## Models

There is nothing to choose. Claude Code with Sonnet 5.6 thinks and talks with
you, and Cohere Transcribe Nano (14 languages) writes down what you say, on your
Mac. For another one there is `~/.config/dardo/config.toml`:

```toml
provider = "chatgpt:default"        # thinks
live_provider = "off"               # talks with you in Live
stt = "parakeet:ultra"              # writes down what you say, in 25 languages
```

| You have | `provider` | Needs |
|---|---|---|
| A Claude plan | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), which the app gets for you |
| A ChatGPT plan | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), signed in |
| A model of your own | `ollama:`, `lmstudio:`, `vllm:` or `openai-compatible:` | A model that sees pictures |
| An API key | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:` or `vercel:` | `dardo serve`, with the key in its environment |

With a plan, Dardo starts `claude` or `codex` as you would, and never reads
how you are signed in. Check that the terms of your plan allow it.

## Privacy

- Your screen and what you ask go to the model you picked, and to nobody with a
  model on your computer. The app names everybody who gets something, and asks
  before the first picture leaves.
- With a Claude plan, Claude Code by itself adds the e-mail address of your account
  and the date to each conversation. Dardo never sees that address, and has no way
  to leave it out.
- In Live, a picture of the screen can go to Claude as soon as you begin to talk,
  before your words are there: Claude takes longer to read it than to read them.
  That is so after an order that was about the screen, while the screen keeps
  still. Mute the microphone, or turn Live off, and none goes.
- While a window of Dardo is open, such as the settings or the history, it is
  in the pictures like that of any app. The companion and its questions are not.
- When you ask for a tab and none has that name, your model gets the names of the
  tabs and windows that you have open, at most 40, to find the one you mean. The
  same for an app: when none is called just so, it gets the names of up to five that
  are called nearly so.
- To open no page twice, Dardo reads which one each window of your browsers
  shows, before it opens a link. That stays in the memory of your Mac: no model gets
  those addresses, and no log has them.
- Your Mac judges which steps are risky, unless you name a model for that
  (`decider`).
- Your voice stays on your Mac, unless you pick a service to hear you.
- There are no statistics, and nothing is reported by itself. "Report this" opens a
  page of GitHub that everybody can read once you send it. It says what was tried
  and what came of it, the app, its version and that of your macOS. What you asked
  for and what was typed is not in it, and names and addresses are left out.
- The app keeps itself up to date. About once an hour, and when you open its
  settings, it asks GitHub for its latest release, with nothing about you or your
  Mac in the question, and takes it only with the signature of the one you have.
  `updates = false` in `~/.config/dardo/config.toml` turns that off.
- Password fields are black in the pictures and never read. A field that its app
  does not call a password field cannot be known.
- Settings and memory are files that only you can read, in
  `~/Library/Application Support/Dardo`. The history is in no file, unless you
  turn on the record below. **Delete all**, at the bottom of the history, deletes
  the history, the memory, your notes about apps, the diary, the record, what is
  recorded of your voice, and the list of tasks that an older version kept.
- The diary is `diary.txt` in the same folder. When something does not work, it
  says what happened and when: that it heard 15 letters, and never which.
- **Keep what I ask, what came of it and small pictures, for 14 days**, under
  **Privacy** in the settings, is off until you turn it on. Then `record.jsonl` in
  `~/.dardo` has a line for each order: your words as they were understood, the app in
  front, what was done, what came of it and how long that took. `dardo tried` finds in
  it what did not work. The folder `pictures` beside it has small pictures of the
  screen, for the history: one for each app, page or tab that Dardo went to, and at
  most six for an order. None of this ever leaves your Mac. Of what Dardo typed, and
  of what you say about a password, a key or a code, the record only has the number of
  letters, and no picture. A password that you say without calling it one is in it,
  unless it was typed into a password field. Turn the switch off, and the record is
  deleted, with its pictures.
- **Record my voice, for 7 days**, at the same place, is off until you turn it on. It
  is there to find out what the speech model misheard. While it is on, each phrase
  is kept in the folder `voice`, beside the diary: its sound with the second before
  it, the words that were understood, and the name of the microphone. Whoever talks
  near you is in it, too. Nothing of it leaves your Mac, and while it records you,
  its menu says so. Each phrase goes after 7 days, and its sound before that when all
  of them take more than 1 GB. **Delete**, under the switch, and **Delete all** take
  them at once. What a model hears by itself in Live, such as Gemini, is not recorded.

## Safety

- What you ask for is done: say "send it", and it is sent, without a question. Messages
  to three people or more whom you have not all named yourself have one question for all
  of them, and whoever is not on that list gets nothing by your yes.
- Money is the exception. Dardo asks first, with what it costs and who gets it when
  the button says so, and waits for a yes that says so too: "yes, pay", "pay it", "buy
  it", "go ahead and pay". A "yes" alone pays nothing, for it can be meant for
  somebody else in the room. Then Dardo tells you once what to say, and goes on
  waiting. Take your time to find your card: this question does not end by itself.
  When the button has gone by then, Dardo pays nothing and says so. When it costs
  something else, it asks again.
- Three switches under **Before it acts** in the settings say what it does without
  asking you:
  - **Send messages** is on. Turn it off, and it asks each time before it sends
    something, also when you told it to.
  - **Pay** is off. Turn it on, and what you asked it to pay or buy needs no yes. You
    always have three seconds to say "cancel", or more if you chose more. Money you
    never spoke of still waits for "yes, pay".
  - **Type passwords** is off. Dardo then types one by itself only when you asked it
    to sign in. Turn it on, and it also types one that you gave it in the same
    request. It never looks one up.
- For all the rest it does not ask for permission. When it is about to send, delete,
  close or sign in to something you did not name, it says so in plain words, in
  English or Spanish as you talk, with "Say “cancel” to cancel" under it. Whoever speaks
  another language reads there the word of that one. The word is a button too, and the
  light in it is the time that is left: three seconds. Say it, click it, press Esc or say
  anything but "yes", and it does not happen. After "wait, save it first" it saves first.
  The time stands still while you talk. **Seconds to cancel** in the settings gives you
  from 1 to 10.
- Whatever you choose, these wait for your yes: money and such a list of messages, as
  said above, a password that you did not ask it to type, what you said not to do, what
  another program asks for, a text that hides a command, and a change in Dardo itself
  that you did not name.
  While the screen is locked, nothing goes by itself.
- If you want to be asked instead, say "ask me first", or choose **Ask me** in place of
  **Count down** in the settings. Then **Pay** and **Type passwords** do not count
  either. If you want neither, choose **At once**: there is no time to say no then,
  except to money.
- It stops when you touch the mouse or the keyboard, unless it works in the
  background.
- It never locks the Mac, logs you out or forces an app to quit. A file opens by
  its path, unless it would run something: a script, an installer or a disk image
  you open yourself.
- At the end it looks at the screen again. If it cannot see that it worked, it
  says so.

Text on a screen can fool an agent that reads it. Do not leave it alone with
something you would not want done.

## Benchmarks

This program, and the last version whose brain was in Python: the same tasks,
model and speech model, on one Mac. Times are medians.

| | Rust | Python |
|---|---:|---:|
| Written tasks done right | 24 of 24 | 24 of 24 |
| Spoken orders done right | 27 of 30 | 25 of 30 |
| First action of a written task | 0.97 s | 1.32 s |
| First action of a spoken order | 1.9 s | 1.8 s |
| Says it is done | 5.7 s, after a last look | 5.0 s, without one |
| Questions to you in the 24 tasks | 8 | 28 |
| App on your disk | 32 MB | 324 MB |

[BENCHMARKS.md](BENCHMARKS.md) has the rest: 14 speech engines, which Claude is
best for Live, how it was measured, and what was not.

## Command line and MCP

The app is also a command:

```sh
alias dardo=/Applications/Dardo.app/Contents/MacOS/Dardo   # where you put it
dardo doctor     # what works here, and what to fix
dardo tried      # what you asked for and looks as if it had not worked
dardo help
```

Another agent can ask the app that is open to do something. Turn on **Let other
programs use Dardo** in the settings, and press **Add** beside Claude Code there. In
a terminal that button is:

```sh
claude mcp add --scope user dardo -- /Applications/Dardo.app/Contents/MacOS/Dardo mcp
```

Then tell Claude Code "ask Dardo to open the budget and tell me the total". It waits
until that is over, and hears what was done and said and why something was not. You
read who asks beside the arrow and in the history, and you stop it as always. Whatever
your settings say, what another program wants to send, pay, delete or close waits for
your yes. Any other agent that knows MCP starts the same program with `mcp`.

`dardo serve` opens the brain for a front end of your own, which talks to it
as [protocol](protocol/README.md) says. What the app does not show can be set in
`~/.config/dardo/config.toml`: every setting is in
[config](brain/kernel/src/config/mod.rs).

## Windows and Linux

There is a first preview for both: Dardo in a terminal, where you type what you
want and it does it with your mouse and keyboard. It has the same brain, and no
voice yet. Tests try each change in real windows of both systems, but **no person
has used it on a desktop of their own yet**.
[How to try it](docs/preview.md) takes a page.

The guides for [Windows](windows/README.md) and [Linux](linux/README.md) say what
works there and what does not. A shortcut that you tell it holds until the program
ends. One that is to stay goes into `config.toml`, as `mail = "open Gmail"` under
`[shortcuts]`.

## Development

```sh
./check.sh        # format, lints and 2,600 tests, without network or screen
```

[ARCHITECTURE.md](ARCHITECTURE.md) says what is where,
[CONTRIBUTING.md](CONTRIBUTING.md) how to change it, and
[SECURITY.md](SECURITY.md) how to report a way around the safety checks.

## Credits

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) and everybody
  who sent changes to Freefall. What it does, how it draws, its protocol and most
  of its safety rules come from there.
- aievolutionpl's
  [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent)
  (MIT), for the keys of Windows.
- Cohere (Apache 2.0), NVIDIA and Moondream (CC BY 4.0) for the speech models,
  and melser, istupakov and Olicorne for making ONNX files of them.
- [Geist](https://github.com/vercel/geist-font) by Vercel and basement.studio
  (SIL Open Font License 1.1), for the letters.

[MIT](LICENSE), as the original.
