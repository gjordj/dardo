# How Dardo is built

One Rust workspace, and one program for each system. The brain is a library in
every one of them: there is nothing else to start, and no port to open.

```
 mac/program        windows, linux        brain/cli: `dardo serve`
      |                   |                          |
   mac/app             console            a front end of somebody else
      |                   |                          |
      +---- two channels -+------- or a WebSocket ---+
                          |
             the messages of `protocol`
                          |
                        brain
```

An app sees, acts and talks with the user. The brain hears, thinks, decides what
may run, and checks what came of it.

## What happens with a request

1. The app sends what the user wrote, or their voice while they hold the key.
   `speech` makes text of it. By then it knows the user's own words and shortcuts,
   and [the names](#the-names-of-tabs-windows-and-apps) of what they have. It
   knows, too, whether a line waits for their yes (`Config::asked`): a short "sí"
   can be "Stick" for a model, and only then nobody would say that.
   The settings and the other windows of the app are in its pictures like those of
   any app. The companion and its questions are not, and no line can press anything
   in them.
2. "Next song", "turn it down a bit", "open Notes" and other words that say it all
   need no model, in any of the languages that Dardo hears: `instant` makes lines
   of them. English and Spanish have patterns, and a sentence in another language is
   read as the English one for the same (`in_english.rs`). "Go to Invoices" is one of
   them while something is called so. "Press Save" is one, too, in all the
   languages that Dardo hears, while exactly one control in the window in front is
   called that, or has the word for it in another language (`press.rs` in `instant`,
   `named.rs` in `live`, the words in `names.rs` of `lines`). A row that nobody calls
   by all that it says goes by the first text in it. With none there it is the one
   command in the closed menus of the app (`menus.rs` in `mac/hands`), and no menu
   opens. With no such command, with two of a name, or when the app cannot list all
   that is there in time, it is Claude's. "Turn off Bluetooth" presses the switch of
   that name, and only when it is on.
   Before all that, a shortcut of the
   user's own is what it stands for: they said "when I say mail, open Gmail", and
   whoever reads "mail" from then on reads "open Gmail". Only the record keeps the
   word that they said.
3. In Live, and for what is asked in Drive, `live` lets Claude Code write the
   whole way at once, a line for each step: `open "Notes"`, `press cmd+n`,
   `type "Laura"`. What is not on the screen yet goes by its words, as in
   `click @"New note"`, and is looked for once the screen stands still. What was
   in the picture is taken for it only when it is called so: in a menu that did
   not open, "Edit" is no chat with that word in it. The app or the tab that the
   request begins with ("open Notes and ...", "go to Invoices and ...") comes up
   while Claude reads the rest.
   A pause does not end a request. Until something came of it, what the user says
   next is a part of it: Claude is asked again, with all the words as one request.
   A longer one has a list of its parts, which is open until all of them are
   crossed off. What the user adds joins it, marked by Claude with a +, and the app
   shows that it waits. No part leaves the list while the work goes on, so each keeps
   its number: what nobody does any more is skipped, and Claude says why. Nothing is
   done while a part is left: Claude hears which, once, and goes on or asks the user.
   After a question the list waits for one answer. When what they say next has nothing
   to do with it, the list goes, and a part that they were asked about twice is
   skipped. A written procedure has a line for each of its steps: done and looked at,
   skipped, or it did not work, and the last two say why. The user hears the count at
   the end. When it is broken off, "go on" within a day takes the first open step. When
   it makes room for another list, it goes on after that. One that another program had
   is not kept. A line that waits for their yes goes on waiting when the word that was
   heard is no answer.
   Messages to three people or more are a list, too, and have one yes for all of them. It
   is good for one message to each, whatever the model writes. Whoever is to get none
   ("not to Theo") is skipped, after "only to Nora" the others get theirs only when the
   user says so once more, and nobody gets a second one by that yes. What the user says of
   it stays with the list, also when it goes on in another conversation. The words for
   that are tables (`several.rs` in `brain/gate`). Somebody who is named in words that are
   in none of them is asked about, and what may be about the others holds them back until
   the model has read it (`agreed.rs` in `brain/server`).
   Without internet it is asked once that is back, with all they said until then.
   A reply that does not begin within two seconds is asked for once more, and after
   six seconds the user reads that Claude is slow: what needs no thinking does not
   wait for it. One process of Claude Code takes 24 turns; the next one starts
   before that, so nobody waits for it. It reads the last of the conversation
   whole, and of what was before that what they said and were told, a line each
   (`history.rs` in `brain/live`).
4. A long job that Live hands over goes the same way, beside the conversation.
   Other models and other modes are for `planner`. Before each step it shows the
   model the newest picture and a list of what can be pressed in it. When the
   model says `done`, another question with a new picture finds out whether it
   worked. Here and in Live a model that did not get through three replies in a row
   hears that it has to take another way. Six end it, and the user reads what was in
   the way (`obstacles.rs`). A reply of which a part got through counts as a quarter
   of one, and a no of the user as none. One that waits for something, such as a film
   that is being made, looks again once it has waited as long again, and each minute
   in the end. After half an hour it gives up (`waiting.rs` in `brain/live`).
5. `gate` lets a line pass, announces it, asks the user or refuses it. Nothing
   runs around it. What the user asked for in their own words passes. What else
   sends, deletes or closes is announced, and runs unless they stop it. After a
   "no, wait" the model looks at such a line a second time first. What they named
   ("don't send it yet") waits for a yes. Where they want no questions, by "At
   once" or by "yes to all", the model looks twice at that, too, and nobody asks
   them line by line (`Objection` in `brain/gate`): only money, Dardo itself and
   what a rule holds back still wait. When a field says that its message is for
   somebody whom nobody named, and Claude has not seen that their chat is open,
   nothing is written there: it looks first. Messages to three people or more are
   a list, which the user sees and says yes to once, unless they want no
   questions. That yes is for one message to each of them, in the order of the
   list. The session keeps it and not Claude (`agreed.rs` in `brain/server`): any
   other message waits for a yes of its own, and whoever may have theirs already
   is looked at first.
6. The app does it and says what came of it. In Drive, nothing opens twice:
   `open "Figma"` goes to the tab of that name when no app is called so, and a link
   to the page that a browser has open. The model hears that it was there. The next
   link of a site goes into the tab that was opened for it just now. All pages
   that only the model reads (`open "https://…" to read`) go into one tab, and
   once nobody works for a request any more it closes. It stays when the user has
   touched the Mac since, or nobody can say which tab it is. What lies at a path
   opens in its app (`open "~/notes/plan.pdf"`), and nothing that would run
   something (`runs.rs` in `mac/hands`). A window without the keys comes to the front
   before it is clicked (`behind.rs` there): macOS keeps such a click for itself, and
   what is typed next would go elsewhere. A line is done when the app shows what it
   was for: the app of a file has a window in front, a text is in its field, the
   field is empty after it was sent, the tab is gone after cmd+w, what an app asked
   is gone after a "cancel", a dragged tab is where it was dropped, a picture of the
   screen is in the clipboard. Else it has failed and says why (`not_done` in
   `protocol`), the model looks again, and nobody is told that it is done. What a
   click did, only the screen says, and that of a busy terminal changes all the time:
   when something was to open with it, Claude says so once another app is in front.
   After a pick in the menu of a list the app says what the list says now
   (`chosen.rs` in `mac/hands`): a page may write that black on black.
   The programs for a terminal tell less: that a line went out, and that an app is
   open once a window of its own is in front. When it is another one, nothing is
   typed there before the model has seen it. By their path they open folders and no
   files yet: nothing there knows which file would run something.
7. What only the user can do is a line, too (`theirs`): the box that asks whether
   they are a person, a password that they type themselves, a finger on the key.
   Everything else is done first. Then they see the card with what to do and a ring
   around the place, and `theirs.rs` in `brain/live` waits: until they say "done", or
   until the box in that place is on, and for three minutes at most. It looks at the
   pictures that come anyway and asks the app what stands there only once that place
   has changed and rests. No model is asked meanwhile, for a puzzle of pictures may
   have come up and they are at it. Where nobody can tell what stands there, a change
   that rests for two seconds ends it, and the model looks before anything else runs.
   A password, a code and the number of a card wait for their word, as nobody may see
   whether all of it is there, or until their field has gone with its page. Nothing
   counts while another app is in front than at the start: they may fetch a code there.
   Only a question of macOS goes for good once it is answered, and another app follows.
   Once it is over, the pointer alone stops nothing for two seconds, since their hand is
   still on it.
8. "Do you want to save the changes?" comes up a moment after the line that brought
   it. For two seconds after its last line the app looks whether anybody asks
   something new, beside everything else, and tells it (`app_asks`). If Claude is
   about to say that all is done, it gets a new picture instead, with what is asked.
   If it has said so already, it goes on, once. A background job looks for it, too,
   when its judge has said yes. Nobody waits for that. What Claude has seen, or what
   the user wanted to come up, is no news.

## A spoken order, and where its time goes

Counted from the last sound of what the user says:

| After | |
|---:|---|
| 60 ms | The speech model gets what they said, and needs 58 ms for it (`pause.rs` in `brain/speech`) |
| 120 ms | The words are there and are shown, and Claude is asked (`ears.rs` in `brain/live`) |
| 200 ms | An order runs that needs no model and does no harm if they go on: "scroll down", "louder", "open Notes" (`SOON` in `live.rs`) |
| 500 ms | They have finished (`vad.rs`). Any other order without a model runs, and from now on the lines of Claude |
| 900 ms | Claude's first line: it takes 0.75 s to know what to do |

What the program does itself is small beside that: a line is checked in a
microsecond and a click takes 2 ms. After it the next line waits for the app: a
second at most until something changes, and then until nothing has for 150 ms, or
400 ms at most (`eyes.rs`). The first line runs while Claude still writes the
others. All numbers are in [BENCHMARKS.md](BENCHMARKS.md).

- Claude is asked before anybody knows whether the user has finished. Nothing that
  it writes is done or shown until then. When they go on, it is thrown away.
- "Open the" is no end: such words wait 2 s instead of 500 ms. After 20 s in one
  go, what was said until then counts.
- The brain knows only by the sound that time goes by. When none comes any more,
  because the microphone is gone or muted, the app sends silence, and what they
  said has an end.
- Muted, or while another app has the microphone, nobody hears them, and what they
  asked for goes on (`yielding.rs` in `mac/app`).

## Who goes first

When the user says several things, or something happens meanwhile, `live.rs` in
`brain/live` decides:

- "Stop" and "cancel" end everything, also the jobs beside the conversation. In
  Spanish "para Dardo" is "for Dardo" as well: after a request of which nothing came
  yet, or a question of Claude, it belongs to that, as long as nothing is at work.
- Stop, cancel, mute, yes, no and thanks are understood in all the languages that
  Dardo hears. English and Spanish have patterns (`utterance.rs` in `brain/speech`,
  `word_tables.rs` in `brain/gate`), and each of the others a row in `answers.rs` of
  `brain/text`, which both ask as well. Nobody knows the language of a single word,
  so one is only there when it means the same wherever it is a word. "Ja" does not:
  it is a laugh in Spanish, and a yes only where the computer has no Spanish.
- So are "yes to all", "don't ask me again" and "ask me first" (`asks_first` in
  `brain/gate`). In the languages with a row the first two are whole sentences, and the
  third may end one: "schreib Ana, aber frag mich vorher".
- A line that waits takes a yes or a no, if it was there when they began to say it.
  "Envíalo" is a yes to what sends. "Bórralo" is none there: the line does not run, and
  the model hears it (`says_yes_to` in `brain/gate`).
  A lone word that is neither leaves a question waiting, and stops a countdown.
  More than that is a new request, and the line does not run. To money "sí" is
  nothing: it takes "sí, paga" (`says_to_pay` in `brain/gate`). Whoever says less gets
  the question once more with what to say in front, under the same number.
- "Escape" alone is a no to a line that waits, and nothing is pressed. Where none waits it
  is the key (`says_escape` in `brain/gate`).
- To what only they can do, "ya está" and "sí" say that it is done, and "déjalo" that it
  stays as it is. "Vale, voy" is said before one does it: it goes on waiting. Their mouse
  and their keys stop nothing meanwhile. While they talk about it nothing runs, for there
  can be more to it ("ya está, pero no lo envíes"). Whoever says "ya está" within two
  seconds after it was seen that they had done it says nothing new.
- Until something came of a request, what they say is a part of it. A "yes" in that
  approves nothing: nobody has asked them yet.
- After that it goes into the same conversation. What ran stays done, the rest of
  the answer is dropped, and Claude hears of both. After a mere noise Claude says
  whether it goes on.
- An order that needs no model runs by itself only while nothing else is open.
- What came of a job is told when nobody talks.

One task acts at a time, whoever asked for it (`floor.rs` in `brain/server`), and
one agent on the whole computer (`acting.rs` in `brain/gate`). An app that leaves
its session ends all of that, also in the middle.

Some settings count from the next line on, and what is under way goes on
(`session.update`, `Plan::can_become` in `mac/app`): where it works, whether it
asks first, whether it sends without a countdown, and what it may do without asking:
send, pay and type a password (`May` in `brain/gate`). When the user wants their
mouse back, it goes on behind their windows at once, in the app where it was. What
works behind them stays there until it is through: its keys would go to the app
that they have in front. Any other setting takes another session.

## The names of tabs, windows and apps

A speech model writes the words that it knows, and "in voices" for a tab called
Invoices. So it gets the names:

- The apps on the computer when a session begins (`Config::apps`), and what is open
  each time the user begins to talk (`App::looks` in `mac/app`, `Config::open`).
  All apps are asked at once, and none is waited for longer than 600 ms
  (`open_now.rs` in `mac/hands`).
- Whom they write to is in such a name. So it is in memory only, no model that
  thinks gets the list, and with one app chosen there is none.
- `titles.rs` in `brain/speech` takes the 40 that were used last, and of each the
  parts that people say: three words at most, and four letters at least.
- In the engine a name takes the place of what sounds like it (`own_words.rs`), and
  an order or a shortcut of theirs the place of a text of a word or two
  (`instead.rs`). An order about an app and a shortcut help the more, the less the
  model would write them where nobody says a word (`unheard.rs`): it finds that out
  while the app rests. What is expected is also heard where nobody said it, so a
  change there needs the recordings of [BENCHMARKS.md](BENCHMARKS.md).

Which app or tab they mean is another question, and `called.rs` in `brain/lines`
answers it for the instant orders and for the hands: by whole words, and with one
wrong letter in a name of six or more.

## When a picture of the screen is taken

macOS brings one with each change of the screen. `pace.rs` in `mac/eyes` says which
are worth a look: four a second, and every one in the 1.5 s after the hands did
something. One that comes too early waits until it counts. Nobody asks macOS for
another one: it draws the screen for that, which is a change, and so on without an
end. When nothing changes, the last one goes out again each second. None goes out
while a password could be in it (`hold.rs`).

If none came in the first ten seconds of a session, or none that can be read for two
(`cannot_read` in `watcher.rs`), the app says so on the card of what did not work,
and `dardo doctor` says it too (`app/unseen.rs` in `mac/app`). It waits longer on a
Mac that is busy, and says nothing while the screen is locked, no display is awake or
macOS asks something: then none could come.

The brain keeps the newest ones, and Claude gets one

- with the words, if they may be about the screen (`needs_screen` in `request.rs`).
  If it needs one all the same, it writes `LOOK`;
- where its next step depends on what came of the last one, once the screen stands
  still;
- when the user begins to talk, after an order about a screen that kept still: then
  only the words are missing;
- and never one that it has already.

That one still counts while the screen shows the same but for what never rests: a
text cursor, and the sign, the clock and the counter of a program at work.
`still.rs` finds them in the pictures of the last two seconds, by the places that
changed and changed again a second later. What is new in any other place is another
screen, and so is a counter after ten seconds.

## A tab that is watched

"Tell me when the second tab is done" needs no model, and neither does the wait
(`watch.rs` in `brain/instant`, `watching.rs` in `brain/server`):

- The app takes hold of the element with the text of that tab (`runner/watch.rs` in
  `mac/hands`) and reads it there, also while another tab is on. A tab behind another
  one shows for a moment first: only then its terminal tells of its text.
- Every five seconds the brain asks how it stands and gets one word, never the text
  (`ax.watch` in `protocol`). The app keeps a sum of the text to know whether it moves.
- `session.rs` in `brain/lines` reads that word from the end of the text: the box of
  Claude Code, the prompt of Codex, or that of a shell. Another program is another shape
  there. What is still moving is never believed, and what no shape fits is no end.
- What they said to tell it then goes past the gate like their own "type this and send
  it". It goes out once, only where that tab has the keys and its program waits for an
  order, and only when nothing else is written there. An order of another program waits
  for their yes, as always. A question of the program there is never answered.
- "Stop", "cancel", Esc twice, a mute and "stop watching" end it. What they ask for otherwise, a
  call and their own mouse do not. The settings that take another session do.

## What they told it to remember

A model writes `remember "…"` when the user says that something is to hold from now
on, and `remembered.rs` in `brain/server` keeps it:

- Only when they ask for it, in any language that Dardo answers in (`ways.rs` beside
  it), or say yes to the question whether to. Else it has to have their "always" or
  "never" in it, or be a whole sentence that they have just said, and nothing to be
  done now: "write to Ana that I am late" is for once.
- Only in their words (`own_words.rs`). A model may write one in another form and add
  small ones, such as "the", and the names of the apps on this Mac, which are often
  heard wrong. Any other word came from a page, a mail or another program, and a
  number, an address, a name and a "never" have to be just as they said them. A secret
  (`holds_a_secret` in `brain/kernel`) is not kept at all.
- `forget "…"` needs their word too, or a page could have "never write to my boss"
  forgotten.
- What says something else of the same thing is refused until the model names the one
  that it replaces. So there are never two terminals, and nothing goes unsaid.
- It is no permission. The gate goes by the settings and by what they ask for now,
  and never sees any of this.
- A model reads it in a message (`kept.rs` in `brain/live`), once and again when it
  has changed. In its instructions, each change would start another process of
  Claude. Another program that asks for something is told none of it.

`Config::remembered` holds it while the app runs, for every session, and
`memory.rs` in `mac/app` writes it to a file. `None` in there is a user who wants no
memory, or a program without one. What an app before 0.4.80 noted by itself stands
apart in that file. A model reads it with the last tasks, as text that nobody vouches
for, and goes by none of it.

## The history, What's new and the reports

- **History.** The brain tells which order begins and how it ended.
  `mac/app/src/orders.rs` keeps the last 200 while the app runs. On the disk there
  are some only if the user wants a record: 14 days of them, in `record.jsonl`
  (`brain/data`). Beside it are small pictures of what came up for `open` and `tab`.
  `trace/picture.rs` in `brain/server` takes one when nothing on the screen has moved
  for half a second, or else the last one from before the next line. Only the path
  goes to the app.
- **What's new** is a card with things to try (`app/whats_new.rs` in `mac/app`). A
  new one goes to the end of `ALL`, and the first of them is then counted in
  `OLDER`: the settings know only how many somebody has seen. It waits until
  nothing goes on and they make a pause, and ticks what they try (`Did`).
- **"Report this"** makes an issue for GitHub of the last failure that they were
  told (`report.rs` in `mac/app`), with the size of the screen and of its last
  picture, and without names in quotes, addresses or anything that was written. It
  opens in their browser, and they send it themselves. When nothing failed, there
  is none.

## Crates

A crate uses only those below it.

| `brain/` | One job |
|---|---|
| `cli` | The command `dardo`, and the only place that picks who thinks, judges and hears |
| `server` | A session with an app: one task at a time, whoever asked for it |
| `realtime` | A conversation with a service that hears, sees and speaks: Gemini, OpenAI, Qwen |
| `live` | Claude Code, kept running, writes the whole way to what the user wants: in Live, and for one request |
| `data` | The files of the user: notes about apps, logs, the record of what they asked for and what in it did not work, the tokens of today and what they would cost, their voice if they want it recorded |
| `planner` | A task, from what the user asked to what happened |
| `instant` | The phrases that need no model, how people ask for a button by its name, and the shortcuts that the user says for something longer |
| `models` | Who thinks: Claude Code, Codex, services with a key, servers of the user |
| `decide` | Who judges besides the words of the gate: a model or a service |
| `speech` | From sound to words, on this computer or with a service |
| `gate` | Allow, ask or deny a line. One agent acts at a time, and a picture shows only what it may |
| `http` | The one HTTP client: limits, streams, errors without secrets |
| `kernel` | What everybody shares: settings, the clock, private files, what must not be shown, what a request costs, and the traits a part asks for |
| `lines` | The lines a model writes, the names of keys, what nearly every app writes on its buttons, the list of elements |
| `picture` | Pictures of a screen: made, cut, compared, encoded |
| `text` | What is a letter, a space or the same letter, for whatever must be safe; the languages that Dardo hears, which of them somebody talks in, and how they say stop, yes and no in each |
| `language` | What Dardo shows and says by itself: a file for each language, which becomes a part of the program when it is built |
| `translate` | Reads those files, says what is wrong in one and what it lacks, and writes what macOS shows of the app. It is in no program |

| `mac/` | One job |
|---|---|
| `program` | The app for the menu bar, and the only place that knows all the others |
| `ui` | The menu, the settings, the history, the first steps, the shortcuts |
| `app` | The session with the brain and the state of the app, without windows |
| `stage` | The companion, its question, its lists, what it copied of the screen, and what the agent draws over that |
| `eyes` | Pictures that may leave the Mac, and the elements in them |
| `hands` | Does a line: mouse, keys, accessibility, links, the clipboard |
| `voice` | The microphone and who else uses one, the voice, permissions |
| `update` | A newer version of the app: found on GitHub, fetched, checked, put in place |
| `system` | Apps, windows, screens and what accessibility says of them |

| | One job |
|---|---|
| `console` | What the programs for a terminal share: what the user types and is asked, their consent, the session, what opens by its name, what is private, what is safe |
| `windows`, `linux` | What only that system has: pictures, elements, mouse and keys, its apps and their windows |
| `protocol` | What an app and the brain say to each other, checked against its [schema](protocol/README.md) |

## Rules

**A part asks for a trait** (`Model`, `Decider`, `Recognizer`, `Hands`, `Desk`)
and gets it through its constructor. Only `brain/cli` and `mac/program` name the
real ones. Tests give them stand-ins, which every crate offers in `testing`. In
`mac/program/src/together` the whole program runs with them, from what the user says
or types to the hands and back: only the Mac, the ear and the model are played, and
the clock stands still while there is anything to do.

**One reason to change.** A module does one thing and says so in its first line.
If that sentence needs an "and", it is two modules.

**What decides is pure**: values in, values out, no clock, no system. What
touches the system decides nothing and is thin, because no test sees it.

**Said once.** A rule, a sentence to the user and a name have one place.

**They speak one language and may read another.** What answers them is in the one
they speak (`Tongue`). Where they chose to read English and speak another one that comes
first on their computer, it is in English, and only what they can say is in the one they
speak. Whoever chose any other to read says the words of that, too. A question says which one
it is in, and what stands beside it is in the same (`beside`). What comes by itself, and
every window, is in the one they chose or else that of their computer (`Written`):
`View::shown_in`. Its words are whole sentences in `brain/language/texts`, and what has a gap
in it takes that by name. No language is named in the code: which there are is read from that
folder, and how one of them quotes, counts, writes a list or a day is in its file.
[How to add one](docs/languages.md).

**What went wrong is a value on its way up**, such as `Lost` of the microphone or `Why` of a
model, and whoever shows it makes a sentence of it: only there somebody knows the language. A
model, the diary and the journal read English.

**Only what is used.** A setting, a branch or an event nobody needs goes.

**Only a program has a version**, and hands it to whoever shows or tells it. So a
new one builds the programs again and nothing below them.

**Comments say why.** A rule that is there because something went wrong keeps
that reason in a line. Names, comments and messages are in English; words that
users say or buttons show may be in any language.

**Errors are values.** `unwrap` and `expect` only where the code above proves it.

## Threads

The brain and the session of an app run on one thread, with tokio: their state is
`Rc`, `Cell` and `RefCell`, and no borrow is held over an `.await`. Dropping a
future stops its work. What takes more than a few milliseconds, such as a speech
model or an image, goes to `kernel::job::off_thread`.

On the Mac there are more:

- **Main**: AppKit, and nothing that waits.
- **Hands**: one line at a time. The thread that listens to the user's mouse and
  keyboard can stop it between two events.
- **Eyes**: the queue of ScreenCaptureKit, and a thread for accessibility, which
  an app that hangs answers late.
- **Sound**: Core Audio's own threads only pass sound through a ring.

The engine publishes what there is to see as a value and the main thread paints
it. What the user does goes back as a value. Neither calls the other. The hands
ask for a window of the app in the same way, and hear its number once it is there.

## What every program keeps

Private:

- No picture leaves before the user agreed to everybody who gets it.
- With one app chosen, the session is bound to that process, by its number and
  the moment it started. Everything else in a picture is black before it is
  encoded, and nothing else is read or pressed. When the app is gone, so is the
  session.
- A password field is never read, nor anything in it, and black in the pictures.
  So is a field for a card or for a code that was sent: of that one a model hears
  its name and whether something is in it (`secrets.rs` in `brain/lines`). Nothing is
  copied out of any of them (`stays.rs` in `brain/gate`).
  On the Mac a password field stays one while its page shows what is in it, and
  what an app for passwords shows is neither seen nor listed (`secrets` and
  `closed.rs` in `mac/eyes`, `stays.rs` in `mac/hands`). In a picture of the screen
  the fields of the windows behind are black, too, but no picture waits for one of
  them (`secrets/behind.rs`). A value that is nowhere
  else goes through the whole program in a test and may be found nowhere
  (`marked.rs` in `mac/program`). When some program takes a password there and
  nobody says where, there is no picture. Escape, another app and another tab work
  then, too: nobody is locked in.
  On Windows and Linux every such field of an app that was chosen is black, and of
  the whole screen the one that has the keys. When that one is for a card, Windows
  tells the others of its form, too. Of any other nobody tells them, nor on Wayland
  where one is.

Safe:

- A dry run and Guide post nothing, whatever the brain sends: the hands refuse.
- A question that nobody answers within a minute is a no. Only one about money waits
  for as long as they need. It ends with their answer, with something else that they
  ask for, or when what it would press is gone, and they are told that nothing was
  paid. After a yes that is looked at once more: nothing is pressed that is another
  button by then or costs something else.
- A program that cannot ask says no, and tells the user. Silence is a yes only to
  what is announced, and any words but a yes stop that. Only an app that can count
  down hears of it.
- Where a page asks whether a person is there, the person answers. Dardo never ticks such
  a box, never solves its pictures and never looks for a way around it: it shows it to the
  user and waits. The gate refuses a line that would press one that goes by its usual words
  (`person.rs` in `brain/gate`), whatever they asked for and whatever they chose. To wait
  for them is no question of ours, so it comes also where they want none, and it allows
  nothing: whether a form goes out is decided by what they asked for.
- Money is always told, whatever the settings say: it waits for a yes that names it, or
  counts down for three seconds at least when the user lets it pay what they asked for.
  As long as nobody knows what came of the first payment, the next one waits for a yes.
  That holds from one request of a session to the next, whoever carries them out, until
  they have asked for something else and it was done (`open.rs` in `brain/server`).
- What it costs and who gets it is what the button, its dialog or the total in the window
  says, never what a model says. When that is not exactly what goes out there is no sum,
  and they read all that the button says. "Paid" is what the page says, never that a click
  went well.
- A yes that the speech model is not sure of is none, for a cough sounds like one,
  nor is one that was said before anything was asked. A no counts however badly it
  was heard.
- Only what the user said or wrote counts as asked for: never the words of a
  page, of a model or of another program.
- Nobody else turns its checks off: what changes something in a window of the app
  itself waits for their yes, unless they named it. The hands refuse a line there
  that the gate has not checked for it.
- Esc twice stops everything, and whatever the agent held is let go. On Wayland no
  program sees the keys of another one: there a shortcut does it that the user
  confirms, and without one nothing begins that acts.
- "Cancel" stops everything, too, and then a line of its own says no to what the
  app in front asks. No model is told of that line. It posts an Escape only where
  a question surely takes every key: in a terminal that would stop what runs
  there. What a window of the app itself asks, the app takes away by itself.
- Locking the computer, logging out and forcing an app to quit are never typed.
- What the agent posts is marked, and nothing marked can answer its questions.

## Dependencies

Pinned exactly in `Cargo.toml`, with their checksums in `Cargo.lock`, and with a
license that `deny.toml` allows. A new one needs a reason. There are no SDKs of
vendors: a request is a URL, headers and JSON.
