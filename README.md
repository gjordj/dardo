<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><b>English</b> &nbsp; <a href="docs/readme/README.es.md">Español</a> &nbsp; <a href="docs/readme/README.fr.md">Français</a> &nbsp; <a href="docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="docs/readme/README.it.md">Italiano</a> &nbsp; <a href="docs/readme/README.pt.md">Português</a> &nbsp; <a href="docs/readme/README.ja.md">日本語</a> &nbsp; <a href="docs/readme/README.ko.md">한국어</a> &nbsp; <a href="docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/logo-dark.webp"><img src="assets/readme/en/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">How to run your Mac<br>with both hands around a cup of coffee</h1>

<p align="center">Tell your Mac what to do. It looks at the screen, clicks, types, and checks that it worked.</p>

<p align="center">
  <a href="docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="More than 4,400 tests, all passing"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="The newest version"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Stars"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="For macOS 14 or later, with Apple silicon"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Notarized by Apple"></a>
  <a href="ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Written in Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="MIT licence"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="assets/list-dark.webp">
    <img src="assets/list-light.webp" alt="Dardo does four things that were asked for in one breath. They are a list at the top right of the screen, and what is done is crossed off" width="830">
  </picture>
  <br><sub>This is a drawing. The film, in one take and with a clock, comes next.</sub>
</p>

Dardo is an open-source agent for your computer that you talk to. It hears you with a speech model on your own Mac, and it thinks with the Claude or ChatGPT plan you already have, or with a model of your own.

Dardo began as [Freefall by Walid Boulanouar](https://github.com/walidboulanouar/freefall), and is an independent rewrite of it in Rust: one program of 44 MB in place of a Swift app with a Python program beside it. [What is different](DIFFERENCES.md).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Download for Mac</a></b>, or <a href="#let-claude-install-it">let Claude install it for you</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/how-dark.webp"><img src="assets/readme/en/how-light.webp" alt="You say it, it looks, it does it" width="830"></picture></p>

## What you can say

<table>
<tr><th></th><th align="left">You say</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>At once</b></td><td>“Open Notes”</td><td>Opens Notes</td></tr>
<tr><td>“Scroll down”</td><td>Moves the page</td></tr>
<tr><td>“Two”</td><td>Goes to the second tab of your terminal</td></tr>
<tr><td>“Press Save”</td><td>Presses the button with that name</td></tr>
<tr><td rowspan="2">✍️ <b>Write</b></td><td>“Type I'll be late and send it”</td><td>Types it where you are, and sends it</td></tr>
<tr><td>“Tell Ana that Thursday at two works”</td><td>Finds her mail and answers it</td></tr>
<tr><td rowspan="2">🔎 <b>Find</b></td><td>“When is lunch with Marta?”</td><td>Looks in your calendar and tells you</td></tr>
<tr><td>“Show me where the clock is”</td><td>Points at it, and clicks nothing</td></tr>
<tr><td rowspan="2">📋 <b>Long jobs</b></td><td>“Find a train, put it in my calendar and tell Marta”</td><td>Does one after the other, and crosses them off a list</td></tr>
<tr><td>“Do what this page says”</td><td>Reads all of its steps first, and crosses each off once it has seen that it worked</td></tr>
<tr><td rowspan="2">⏳ <b>Watch</b></td><td>“Tell me when the second tab is done”</td><td>Watches that tab of your terminal, and says when Claude Code or Codex is done or asks you something</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>Types that there once, and sends it</td></tr>
<tr><td rowspan="2">📌 <b>Keep</b></td><td>“Put milk on my list”</td><td>Writes it down. Your list stays small in a corner of the screen</td></tr>
<tr><td>“Remember that I use Safari”</td><td>Goes by that from then on</td></tr>
<tr><td>💳 <b>Pay</b></td><td>“Pay the water bill”</td><td>Goes there, tells you what it costs, and waits for your “yes, pay”</td></tr>
<tr><td rowspan="2">✋ <b>Stop</b></td><td>“Cancel”</td><td>Stops</td></tr>
<tr><td>Esc, twice</td><td>Stops everything, in less than 50 milliseconds</td></tr>
</table>

It understands 14 languages. “Open Notes”, “scroll down” and “press Save” happen at once in every one of them. [Everything that it understands](docs/REFERENCE.md#what-you-can-say).

Dear Mac owner,

Two days. That is how long my credits lasted when I used Skydive.

Dardo has no credits. And you can read every line of it before you let it near your mouse.

This is what you get.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/list-dark.webp"><img src="assets/readme/en/list-light.webp" alt="Ask for three things. It does all three." width="830"></picture>

They come up as a list and get crossed off. Say another one while it works, and it joins them. Stop it, and “go on” takes up where it was.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/write-dark.webp"><img src="assets/readme/en/write-light.webp" alt="You talk. It types." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/mouse-dark.webp"><img src="assets/readme/en/mouse-light.webp" alt="It works. You keep your mouse." width="410"></picture>

In any app, wherever your cursor is. Then say “send it”.<br>Turn on **Work behind my windows**, and go on with what you were doing.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/cancel-dark.webp"><img src="assets/readme/en/cancel-light.webp" alt="Three seconds to change your mind." width="830"></picture>

Before it sends, deletes or closes something that you didn't ask for, it says so. “Cancel” is enough. In the settings you choose: one to ten seconds, a question each time, or no waiting at all.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/pay-dark.webp"><img src="assets/readme/en/pay-light.webp" alt="It never spends a cent you didn't mention." width="830"></picture>

It tells you what it costs and who gets it, and waits. Only “yes, pay” pays, because a “yes” alone could be meant for somebody else in the room. One question too many? Turn on **Pay** in the settings, and what you asked it to buy goes ahead after three seconds. If it can’t tell whether a payment went through, it asks before it pays again.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/word-dark.webp"><img src="assets/readme/en/word-light.webp" alt="One word is enough." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/where-dark.webp"><img src="assets/readme/en/where-light.webp" alt="Can't find it? It points." width="410"></picture>

Say “when I say mail, open my mail”. From then on, “mail” does it. One word can also stand for five things in a row.<br>Ask where something is. It draws a ring around it, and clicks nothing.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/home-dark.webp"><img src="assets/readme/en/home-light.webp" alt="Your voice stays on your Mac." width="830"></picture>

A model on your Mac turns it into text. Claude gets the words, and a picture of the screen when it needs one. In the app in front, the fields for passwords, cards and codes are black in it.

### The rest fits in one small panel

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/box-dark.png"><img src="assets/box-light.png" alt="Its panel: how it is, with the keys and the switch that mute it, what was asked for last, the switch to work behind the windows, the tokens of today, Settings and Quit" width="460"></picture>

Click the arrow in the menu bar. You see what you asked for last, what went wrong, and what it has used today. The switch at the top mutes it, and so does Control twice. What it is doing goes on.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/window-dark.webp"><img src="assets/readme/en/window-light.webp" alt="Its window, open at what you can say: a list of pages at the left, and at the right the things to say, with what each does and a button to try it" width="830"></picture>

**Settings** in the panel opens it. What you can say is in there, and many of those have a button to try them. So are your words, your shortcuts, what each new version brought, and all that you asked for, step by step.

</div>

<a id="compare"></a>

## Dardo, Skydive and the others

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/hours-dark.webp"><img src="assets/readme/en/hours-light.webp" alt="How many hours a week each can listen to you. Dardo: all 168. Skydive: 25 with the plan at $500 a month, 10 at $200, and 5 at $100" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Free</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Thinks with a plan you may have</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ Your voice stays on your computer</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 No key to hold</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ You keep your mouse while it works</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Sends pictures, not a live video</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Checked by Apple</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 Its code is open</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Works in Europe</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ You can also type to it</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Games and videos</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ yes &nbsp; 🟡 in part, or if you set it up &nbsp; ❌ no

**Take Skydive** if you want something for games and videos.

**Take Dardo** if you want to talk to your Mac all day without watching a meter, or if your voice should stay at home.

<sub>What you ask of Dardo counts toward the limits of your Claude plan. Listening does not. The facts are from the pages of each project, as they were on 24 December 2026: <a href="https://openai.com/index/meet-skydive/">Skydive</a> and <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">its help</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 and <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## What is inside

| | |
|---|---|
| 🎙️ **Hears** | Cohere Transcribe Nano, on your Mac. A sentence takes it 58 ms |
| 🧠 **Thinks** | Claude Sonnet 5.6, through your own Claude Code. It writes the whole way at once, a line for each step |
| 👀 **Sees** | A picture of the screen, and what macOS says is on it |
| 🖱️ **Acts** | Real clicks and real keys. A click takes 2 ms |
| 🔁 **Checks** | A step counts as done when the app shows it: the text is in its field, the tab is gone |
| 🦀 **Is** | One program in Rust, 44 MB. No server, no account, no open port |

[ARCHITECTURE.md](ARCHITECTURE.md) follows one request through all of it, millisecond by millisecond.

## How fast is it?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/speed-dark.webp"><img src="assets/readme/en/speed-light.webp" alt="Dardo beside the Python code that it began as. First action of a written task: 0.97 s, before 1.32 s. First action of a spoken task: 1.9 s, before 1.8 s, so there Dardo is slower. Spoken tasks done right: 27 of 30, before 25 of 30. Questions asked in the 24 written tasks: 8, before 28. Starts to listen: 22 ms, before 119 ms. Memory with the speech model: 597 MB, before 648 MB" width="830"></picture></p>

“Open Notes”, “scroll down” and other small things need no Claude. They happen within half a second of your last word. For everything else Claude has to think, and that is what the picture shows.

The gray bars are the Python code of Freefall that Dardo began as, with the same Claude and the same tasks. [BENCHMARKS.md](BENCHMARKS.md) says how it was measured, and what was not.

### And a whole job?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/jobs-dark.webp"><img src="assets/readme/en/jobs-light.webp" alt="How long whole jobs take, from the last word until Dardo says that it is done. Scroll down: 0.4 seconds. Tell Ana I’m ten minutes late: 1.5. Where do I change my address here: 1.5. Put the cheapest one that arrives tomorrow in my cart: 1.7. Solve this sudoku: 9.3. Put the meeting Laura mentions in my calendar: 11.5. Buy the cheapest decaf, one bag, and pay: 12.1. Write to the four creators here who talk about AI: 14.6" width="830"></picture></p>

From your last word until it says that it is done. It paid as it does with **Pay** turned on: the three seconds in which you can still say “cancel” are in there. So are four messages, each about what that person had posted. A computer voice said them, in pages of our own, so nobody got a message and nothing was paid.

### And beside another one?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/en/race-dark.webp"><img src="assets/readme/en/race-light.webp" alt="Dardo and Glide with the same 14 small orders on the same Mac, three times each. Right: Dardo 42 of 42, Glide 20 of 42. In a Mac window, Glide is quicker at what it can do, 0.03 seconds for a click where Dardo takes 0.3. In a web page only its scrolling and typing worked every time" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) is another open agent for the Mac. Both got the same 14 small orders on the same Mac, three times each. A full dot is a try that came out right, and the number is how long it took.

Where Glide needs no model it is quicker than Dardo: 0.03 seconds for a click, and Dardo takes 0.3. What needs one goes to the small model of the Mac, and that one mostly got lost. In Chrome, two of its three clicks on a button never arrived, and it said that it had pressed it. Dardo looks at the page to see whether it worked.

Both got the orders as text, so hearing is not in these times. Glide ran as it comes. It can also be given a larger model, and we have not measured that yet. We measured this ourselves on 24 December 2026, and [BENCHMARKS.md](BENCHMARKS.md) says how.

## Now the bad news

**It makes mistakes, and it makes them with your mouse.** In our own test it did 27 of 30 spoken tasks right. The other three it did not.

**It needs a paid Claude plan.** What you ask counts toward the limits of that plan. [Other models](#models) work too, with less of what you saw above.

**You can only talk to it.** There is no place to type.

## What to do now

1. [Download Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) and drag it to Applications.
2. Open it and click **Allow**. macOS asks whether it may hear you, click and type for you, and see your screen.
3. Wait for its ears, a speech model of 481 MB. Then say “open Notes”.

If you don't like it, click **Quit** in the panel and drag Dardo to the Trash. [One line in the Terminal](#remove-it) deletes the rest.

Manu

P.S. Learn the brake before you learn anything else. Put the cup down and press Esc twice. Whatever Dardo is doing stops in less than 50 milliseconds. Nobody should hand over a mouse without knowing that.

---

<a id="install"></a>

## Install

You need a Mac with Apple silicon, macOS 14 or later, and a paid Claude plan: Pro or more.

- **The first time you open it,** macOS says that it came from the internet and that Apple found nothing bad in it. Click **Open**.
- **When macOS offers Quit & Reopen,** take it. Dardo comes back by itself.
- **You have no Claude Code yet?** The first page gets it from Anthropic, and you sign in to your plan in the browser.
- **On macOS 27.3 or later** choose **Override System Protections** where it asks for the right to click and type. With **Choose Apps**, what Dardo types may get lost.

From then on it keeps itself up to date. If something does not work, this says what is missing:

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Let Claude install it

Paste this into Claude Code, or into any agent with a terminal on your Mac:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>What the agent reads</summary>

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

### Remove it

1. If you turned on **Open at login** in its settings, turn it off.
2. Click **Quit** in the panel, and drag Dardo from Applications to the Trash.
3. macOS still has its name under System Settings > Privacy & Security, in the lists for the microphone, for clicking and typing, and for the screen. Take it out there, or turn it off.
4. Delete what it kept with the line below. The first folder has its settings, its memory and the speech model, the second the record, if you kept one, and the third what you wrote in `config.toml`.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

If you added Dardo to Claude Code, `claude mcp remove dardo --scope user` takes it out. Claude Code stays, also when Dardo got it for you. Anthropic says [how to remove that](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Models

Claude Code with Sonnet 5.6 does the thinking, and Cohere Transcribe Nano writes down what you say, on your Mac. Only with Claude do you get all of Dardo. With another model you hold a key while you talk, and a long request has no list on the screen.

<details>
<summary>How to use another model</summary>

Make the file `~/.config/dardo/config.toml`:

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` thinks. `live_provider` has to be off with every model but Claude. `stt` writes down what you say, in 25 languages.

| You have | `provider` | Needs |
|---|---|---|
| A Claude plan | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), which the app gets for you |
| A ChatGPT plan | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), signed in |
| A model of your own | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | A model that sees pictures |
| An API key | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, the brain without the app. The app takes no keys |

Listening all the time is called **Live** in the app. With `off`, press Control twice and keep it down while you talk.

With a plan, Dardo starts `claude` or `codex` as you would, and never reads how you are signed in. Check that the terms of your plan allow it.

Of the open models in Ollama, Dardo prefers `qwen3-vl:4b-instruct`. Nobody has measured one in it yet, so there is none to recommend.

</details>

<a id="questions"></a>

## Questions

**Is it a copy of Skydive or of Freefall?** Of Skydive no: it is [an alternative](#compare) to it. From Freefall it has what it does, how it draws and most of its safety rules. The program is written again, in Rust. [DIFFERENCES.md](DIFFERENCES.md) says what is new.

**Does it cost me anything besides my Claude plan?** No. There is no account to make, either.

**May I use my Claude plan like this?** Dardo starts the `claude` program on your Mac, as Anthropic made it, and never sees your sign-in. Where a plan may be used is for Anthropic to say, and [this is their page](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**Is it better than the computer use in Claude Code?** It is made for talking, and it clicks and types in browsers and terminals, too. For files and code, Claude Code is better. Nobody has timed one against the other.

**Can I type to it?** Not in the app. In Claude Code you can: turn on **Let other programs use Dardo** in the settings, and then write “ask Dardo to open the budget and tell me the total”.

**Do I have to hold a key while I talk?** Not with Claude: it listens until you mute it.

**Does it listen to everybody in the room?** Yes. It cannot tell your voice from another one. Mute it when others talk: press Control twice. It finishes what it is doing, and when you come back within half an hour it still knows what you were talking about.

**Which languages does it understand?** Fourteen: English, Spanish, French, German, Italian, Portuguese, Dutch, Polish, Greek, Arabic, Vietnamese, Chinese, Japanese and Korean. Short orders, “yes”, “no” and “stop” need no Claude in any of them. I speak English and Spanish to it all day. The other twelve have only heard [the voices of a computer](BENCHMARKS.md#short-orders-in-other-languages), so tell me how it does with yours. Its windows are in 50 languages: as your Mac is, or as you choose in the settings.

**Does it remember me?** What you tell it to: “remember that my terminal is Ghostty”. “What do you remember about me?” tells you all of it, and “forget everything” takes it away. It is in a file on your Mac, and Claude reads it with what you say. It allows nothing: paying still waits for you.

**Why does a second arrow follow my pointer?** That is Dardo. Its light shows whether it hears you. To hide it until it has something to say, turn off **Show the arrow beside my mouse** in the settings.

**Is there one for Windows or Linux?** There is a first preview of both, in a terminal: you type, and it has no voice yet. Nobody has told us yet how it does on a desktop of their own. [You could be the first](docs/preview.md).

<a id="privacy"></a>

## Privacy

Dardo talks to these, and to nobody else:

- **Claude**, through your own Claude Code: your words, once they are text, and pictures of your screen. It asks you before the first picture leaves.
- **GitHub**, once an hour and when you open its panel: whether there is a newer version.
- **Hugging Face**, once: for the speech model.

Your voice stays on your Mac. There are no statistics. In the app in front, the fields for passwords, cards and codes are black in the pictures and never read. [The reference](docs/REFERENCE.md#privacy-in-detail) has all of it.

<a id="safety"></a>

## Safety

Text on a screen can fool an agent that reads it. Do not leave Dardo alone with something that you would not want done.

- It does what you ask for without asking back.
- What you did not mention, it announces, and waits three seconds. Say “cancel”, click that word, or press Esc.
- **Money** waits for your “yes, pay”, for as long as you need to find your card.
- **Messages to three people or more** wait for one yes for all of them, unless you named each of them yourself. “Not to Theo” counts whenever you say it.
- **“I’m not a robot”** is yours to tick. Dardo shows you the box, waits for you, and goes on.
- Three switches say what it may do without asking: **Send messages** is on, **Pay** and **Type passwords** are off.
- It stops when you touch the mouse or the keyboard, unless it works behind your windows.
- At the end it looks at the screen again. If it cannot see that it worked, it says so.
- It never locks the Mac, logs you out or forces an app to quit.

[What waits for your yes](docs/REFERENCE.md#what-waits-for-your-yes) is in the reference, and [SECURITY.md](SECURITY.md) says how to report a way around these checks.

<a id="write-to-me"></a>

## Write to me

Did it do something good for you, or something silly? I want to hear both: **jm.glezderueda at gmail.com**

If something does not work, an [issue](https://github.com/manurueda/dardo/issues) is better. The next one who has the same trouble finds the answer there.

<a id="credits"></a>

## Credits

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) and everybody who sent changes to Freefall. What it does, how it draws, its protocol and most of its safety rules come from there.
- [gjordj](https://github.com/gjordj) and [cristyansv](https://github.com/cristyansv), who tried Dardo on Macs that I do not have, found what was wrong there and repaired it.
- aievolutionpl's [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent) (MIT), for the keys of Windows.
- Cohere (Apache 2.0), NVIDIA and Moondream (CC BY 4.0) for the speech models, and melser, istupakov and Olicorne for making ONNX files of them.
- [Geist](https://github.com/vercel/geist-font) by Vercel and basement.studio (SIL Open Font License 1.1), for the letters.

[MIT](LICENSE), as the original.

## P.P.S. for those who read to the end

On 22 December nobody had heard of Dardo. This line is what came after. The big step is the day on Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/stars-dark.png">
    <img src="assets/stars-light.png" alt="The stars of Dardo on GitHub, hour by hour. The line is at zero for most of 23 December, then it climbs steeply, and it is at 165 on 25 December" width="830">
  </picture>
</p>
