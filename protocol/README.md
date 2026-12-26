# What the brain and an app say to each other

[dardo-protocol.v1.json](dardo-protocol.v1.json) is the contract, as JSON
Schema (draft 2020-12) with an example of every message. This page is for whoever
builds an app of their own: start `dardo serve`, and connect to
`ws://127.0.0.1:8765/v1/session`.

One connection is one session. A text message is an envelope:

```json
{"type": "input.text.append", "data": {"text": "open the invoice"}}
```

A binary message is a picture or sound: 13 bytes of header (`>BdI`: the kind, the
time, a number) and then a JPEG (kind 1) or 16-bit PCM at 24 kHz, mono (kind 2
from the microphone, kind 3 from the brain).

## A session

| The app | The brain |
|---|---|
| `session.create`: the mode, what it can do, its system | `session.created` |
| A picture, and then `media.frame.meta` with its number, its display and its place on it. Another one whenever the screen has changed | |
| `ax.elements`: what can be pressed in that picture, numbered | |
| `input.text.append`: what the user wants. Or their voice, and `input.audio.end` | `computer.label.updated`, `task.updated` |
| | `computer.commands`: one line to do, such as `click 640 360` |
| `computer.command.results`: whether it worked, and when. The brain waits 30 s for it | the next line, until `task.updated` says `done` or `stopped` |

What the user changes in between, such as the mode, goes to the brain with
`session.update`: the next line heeds it, and what is under way goes on.

Every line reaches the app, also those that do nothing, such as `say` and `done`.
Coordinates are pixels of the picture that `frame_seq` names. A dry run gets the
same lines, and only shows them.

When it asks something (`confirm.request`), show its `summary` as it is: it says
what will happen, or is a whole question, in the language the user talks in. It
begins with the name of the program that wants it, when that is not the user.
`language` says which one it is written in, such as `es` or `pt-BR`: all that you show
beside it, above all the words on your buttons, is in the same one. With `theirs` a model
wrote the `summary`, and the brain does not know for sure which one it took. Then
answer `confirm.reply`: a no when they said nothing for `countdown_s` seconds,
which stand still while they talk.
What the line does that cannot be taken back is in `does`, when anybody knows it: it
`sends`, `deletes`, `pays`, `signs in`, `leaves` a list or a plan, `closes`, or changes
Dardo `itself`. An app that reads their answer in words goes by that: one that asks for
something else ("delete them", to messages that are to be sent) is no yes.
The user can also answer out loud: then the label is no longer `Waiting for
you`, and the question is over. When the user takes over, send
`computer.input.nack`: the task stops.

With `theirs` it asks nothing: the `summary` says what only the user can do, such as to
tick the box that asks whether they are a person. Show it as it is, with a way to say that it
is done (`approved`) and one to leave it. Count nothing for it, and leave their mouse and
keys alone: they do it themselves. The brain sees by itself that they did, and then the label
is another. Where the app can draw, it puts a ring around that place first, a drawing with the
name `theirs`. It goes with the card.

For a request with several parts the brain sends a list of them (`plan.updated`),
and sends it again each time one more is done or something was added. Show it
while the agent works, and for a while when it leaves off with a part undone: that
may wait for the user's word. An empty list takes it away. An app that has no place
for it leaves it out.
What the user asked for while the agent was at something else is `added`: show that it
waits. A shorter request has no list until then, so those parts are all there is to
show of it.
No part leaves the list while the work goes on, up to 40 of them, so each keeps its
number: the one before its words in a written procedure, else its place among those that
are not `added`. Those that nobody does are `skipped` and those that did not work are
`failed`, each with why: show them as neither done nor open. With `waits` the next one
needs a word of the user. While none is done, that can be a yes to all of them, as to a
list of messages, and the question says only how many there are: every app shows that
list, also one that leaves out the others. It has twelve parts at most.

When something that the user asked for did not work, the `error` that ends it has
a list, `tried`: what the agent did for it, each with what came of it. Show its
`message` and that list until the user has read them.

An app that can count down says `countdown` in its `capabilities`. When neither it
nor the settings of the brain want `confirmations`, most requests then come with
`by_itself`: show what is about to happen and how to stop it, wait a few seconds,
longer while somebody talks, and answer yes unless they stopped it. While the
screen is locked nobody sees that: then ask as for the others. An app whose user
wants no countdown answers yes at once, and says `ultra_fast` in `session.create`:
then an order that does no harm runs as soon as its words are there.

Money is asked about as `pays`. Out loud a yes alone does not pay: the `summary` says
what does, and when they say only yes the question comes once more in other words,
with the same `confirm_id`. A `confirm.reply` with `approved` always pays, so send it
for a click or a key on a button and for nothing less. This question has no end: who
looks for their card needs more than a minute, so leave `countdown_s` alone and
answer nothing for them. Who wants it to pay without a question what they asked for
says `pays` in `session.create`. Then it comes with `by_itself` and `pays`: give them
three seconds, also when they want no countdown. In the same way `sends` as false asks
before every message, and `signs_in` types a password that they gave.

With `pays` comes `payment`: how much, who gets it and what else there is to say, as
which program wants it. What is not in it is not known, so show nothing for it. Without
an `amount` show the `summary`: it says all that is known.
Who gets it may stand only in the address field of the browser, and a page can call a
field of its own as the browser calls that one. An app that can tell says `in_page` of
each field to write in that is inside of a web page, and the brain takes no name from it.
An app that shows what becomes of the money says `payments` in its `capabilities`. For
each question with `pays` it hears one `payment.ended` with the same `confirm_id`.
`paid` means that the page says that it has the order. `not paid` comes when they said
no, when the button was gone or cost something else, and when the page says that it did
not work: then `why` has a few words for the user. `unknown` means that the button was
pressed and nobody can tell what came of it: with a `why` they should read that, and
without one there is nothing to say. Before all that `payment.began` may come: the money
may go, and the brain is about to press the button. After `payment.seen` it has a picture
of the page since then: uncover that page, they may have to do something there. Say only
after `paid` that something was paid. That a line went well is no reason to say so.

An app that can tell what is under a point or what has the keyboard says so in
`capabilities` (`ax.at`, `ax.focus`). The brain asks it with `ax.query` before a
click, a Return or a text, and judges the line by what it hears. It types
nothing where the app says that no text would take it (`takes_text`).

One that can keep hold of an element says `ax.kept`. While a payment waits, the brain
asks once what is there with `keeps`, and then now and then with `kept` whether that
very element still exists. It is still there behind another window or in another tab,
and gone when its page has closed or its app has ended. Then nobody has to answer any
more.

One that can read the text of a terminal also while its tab is behind others says
`ax.watch`. When the user wants to hear when what runs in a tab is through, the brain has
the app take hold of that tab (`watch` in `ax.query`, with `starts`), and then asks every
few seconds how it stands. The app reads the text, judges it by its end and says one word:
the text itself never goes to the brain. It says `changed` when it shows something else
than the last time, for only what has come to rest counts. When the user mutes the app, it
sends `watch.stop`, and lets go of a tab when the brain says that it `ends`.

One that can tell which app a name opens says `ax.app`. The brain asks it when a
request begins with opening one, and opens it while a model still reads the rest.

When the user names a button, as in "press Save", the brain asks only for the window
in front (`front`), and it waits no longer than 300 ms. An answer that does not hold
all of them says `truncated`: a second one of that name may be missing in it, and then
nothing is pressed by its name. A control whose texts the app tells apart says the
first of them in `first_text`: a row that nobody calls by all that it says goes by that
one.

One that reads the menus of an app while they are closed says `ax.menus`. The brain
asks for their commands when the user names something that is on no button, as in
"press Export", and sends `choose "File > Export…"` for the only one of that name. One
that cannot be used now is in the list as well, with `enabled` false: the user may
mean that one. Before each such line it asks for that command once more, and judges
the line by its name and its keys. The app presses it and opens no menu.

One that can say no to what an app asks says `cancel`. When the user says that
word, everything stops, and then comes one more line: `cancel` for a question with
nothing to write in it, `cancel any` for whatever is asked. It is for a sheet, a
dialog or a menu of the app in front. The app presses the button for it, or Escape
when there is none, and no Escape where nothing is asked: that stops what runs in a
terminal. In front it can be the app itself, which takes away what it asks. With
nothing to cancel the answer is `nothing_to_cancel`, and nobody is told of it.

An app that shows how much the models read and write says `tokens` in its
`capabilities`. It hears the sum of the day in `tokens.today`, at the start and
each time it grows, and what that would cost at the prices of the API. While
`unpriced` is more than zero it would cost more: the brain does not know the
prices of every model.

An app whose user wants to see how much of their plan is used says `limits` in
`session.create`, or later in `session.update`. It hears of the limits that hold for
the model in `limits.now`, each time that Claude Code says something of them. Show the
one nearest to its end, since that one stops the user first, and none whose `until` is
over. The user can use the same plan elsewhere, so an old number (`at`) says little.
Nothing comes while nobody knows anything, as with a key or with another model.

An app that shows what its user asked for says `orders` in its `capabilities`.
It hears of each thing they ask for in its session when it begins, in
`order.began`: their words, and since when. It hears of the same `at` again when
the words change, and in `order.ended` once it is over: their words, what was done
for it line by line, how it ended and why. A text that was typed is only counted,
and so are words that may have a password in them. Two kinds of them are not worth
a place on the screen once they are over: what was said to somebody else
(`silent`), and what they said more of before anything was done for it (`went on`,
with an empty `did`), because the next one has the words of both. What another
program asked for comes in the same way, with the name of that program in `who`.
Show the name with the words: they are not the user's.

A line that `sends` is a Return or a click that sends what is written. An app that
can read the field looks whether the text has left it, for 0.7 s at most, or for 5 s
while a browser is on its way to another page. It answers `still_there` when it has
not. Then nobody is told that it was sent, and the model looks at the screen.

An app whose own windows are in the pictures says `io.github.manurueda.dardo`
for the `app` of everything in them, and for `frontmost_bundle` while they have the
keyboard. A line that changes something there waits for the user's yes, unless they
asked for it in their own words: a page could tell the agent to turn a check off.
The brain asks what is there once more when it is the line's turn. What was checked
for such a window says `own`. The app refuses any other line that would press or
type something in one, with `stale_target`: the window came up after the check.

A program in a terminal may keep what it is sent until it has time, as Claude Code
does while it answers or compacts its conversation. An app that sees a line send
what is in the box of such a program says `unread` in `observed`. The line has
gone well, and the next one runs. But before anybody is told that it was sent, the
brain asks with `ax.query` (`unread`) what became of it. As long as it waits there,
the brain goes on asking now and then, and tells the user once the app answers
`read`. While it compacts, no key
hurries what waits: the app presses none for that, and answers `compacting`. An
answer to a question of the program is followed in the same way. While that has not
read it, the app presses no second one, and answers `asking`: the program would take
it for what it shows next.

In `background` nothing comes to the front, also what `open` and `tab` are about.
The app says `stayed_behind` in `observed` then, so that the brain does not open it
again and the user hears why they do not see it.

In `drive`, `open` goes to the tab or the window that has the page of a link open,
or a name that no app has. Then the app says `was_open` in `observed`, so that no
model waits for something to load, or opens it once more.

A page may write what is chosen in a list so that no picture shows it, black on
black. When a line has picked something in the menu of a list, an app that can read
the list says in `chosen` of `observed` what it says then. A browser takes the choice
over some moments after the menu has closed. The app waits for that, 300 ms, and one
second more while the list still says what was chosen before. The model hears it as
words of the page.

An `open` that is `to_read` has a page that the model looks something up in, and
that nobody asked to see. In `drive`, an app that knows which tab it opened puts all
of them into that one, one after another, and closes it on `order.ended`. It leaves
it open when the user has done something in it, when it is the last tab of its
window, and when it is not certain that it is that very tab. To any other app it is
an `open` like all others.

"Do you want to save the changes?" comes up some 100 to 500 ms after the line that
brought it, when its result is long sent and nobody waits for anything any more. An
app that sees one says so in `app_asks` of `client.state`, right away. The brain then
does not tell the user that all is done, or goes on when it has: the model looks at
the screen again. An app that never says it loses only that.

## What an app has to keep

- It does nothing in `dry-run` and `guide`, whatever the brain sends.
- No picture leaves before the user agreed to who gets it. With one app chosen,
  a picture shows only its windows, and when there is none there is no picture.
- It never reads what a password field holds, and never lists it.
- Esc twice lets go of everything and sends a nack with the scope `escape`.
- When it cannot ask the user, the answer is no.
- `drive` needs the user's consent in the app (`drive_consent`), and
  `drive_allowed = true` in the settings of the brain.

## A change

The schema comes first, with an example. `cargo test -p dardo-protocol` checks
every type of [src](src) against it, both ways. A new optional field is still v1.
Another meaning of one that is there is not.
