use crate::learn::{always, needs, tried};
use crate::news::{Date, Texts, Version, When, on};

pub const TEXTS: Texts = Texts {
    head,
    older: "Older",
    is_new: "New",
    is_better: "Better",
    versions: VERSIONS,
};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn head(number: &str, when: When) -> String {
    let month = |date: Date| MONTHS[usize::from(date.month) - 1];
    match when {
        When::Today => format!("{number}, today"),
        When::Yesterday => format!("{number}, yesterday"),
        When::ThisYear(date) => format!("{number}, {} {}", date.day, month(date)),
        When::YearsAgo(date) => format!("{number}, {} {} {}", date.day, month(date), date.year),
    }
}

#[rustfmt::skip] // One thing in each line.
const VERSIONS: &[Version] = &[
    Version {
        number: "0.4.88",
        date: on(2026, 12, 26),
        new: &[
            needs("Done", "It goes on from there", "When it shows you what only you can do"),
        ],
        better: &[
            "“I’m not a robot”: you tick it, and Dardo does the rest",
            "In the app you use, Claude no longer sees cards or passwords",
            "If a payment fails, the next try waits for your “yes, pay”",
            "So does a price that changes again and again",
        ],
    },
    Version {
        number: "0.4.87",
        date: on(2026, 12, 25),
        new: &[
            always("Your Claude usage in the menu bar: turn it on in General"),
        ],
        better: &[
            "The arrow shows when Dardo thinks, also between two steps",
            "In a form it knows what a list says, even one that looks empty",
        ],
    },
    Version {
        number: "0.4.86",
        date: on(2026, 12, 25),
        new: &[
            needs("Buy it", "A card: how much, and which shop", "At the last button of a shop"),
        ],
        better: &[
            "Only “yes, pay” pays: after a “yes” alone the words nod",
            "If the price changes while it waits, it asks again",
            "“Paid” shows only when the shop confirms the order",
        ],
    },
    Version {
        number: "0.4.85",
        date: on(2026, 12, 25),
        new: &[
            needs("Go to the third", "That tab: its number is enough", "In the terminal"),
            needs("Go to the next one", "“Go to the previous one” goes back", "After going to a tab"),
        ],
        better: &[
            "It never pays a second time by itself: it asks you",
            "A tab by its number: “tab three”, in all 14 languages",
            "After a search it goes on at once",
        ],
    },
    Version {
        number: "0.4.84",
        date: on(2026, 12, 25),
        new: &[],
        better: &[
            "With two Anas it asks which one, also at “At once”",
        ],
    },
    Version {
        number: "0.4.83",
        date: on(2026, 12, 25),
        new: &[
            needs("Yes to all", "It asks no more about that request", "When it asks too much"),
        ],
        better: &[
            "“At once” no longer stops to ask at each step",
            "“Pay” in what you dictate to Claude is no payment any more",
            "What you think of Claude’s work gets there with no question",
            "It fills in Figma’s number fields without a stop at each",
        ],
    },
    Version {
        number: "0.4.82",
        date: on(2026, 12, 25),
        new: &[
            needs("Do what this note says", "Step by step, to its end", "With a note of steps in front"),
            needs("Write to each of these people", "One yes for all of them", "With three people or more"),
        ],
        better: &[
            "After a stop, “go on” takes up its list where it was",
            "After six tries that fail it stops, and says at what",
            "Its list has up to 40 steps, and says which it left out",
        ],
    },
    Version {
        number: "0.4.81",
        date: on(2026, 12, 25),
        new: &[
            always("Short orders run at once in all 14 languages"),
        ],
        better: &[
            "“Onglet suivant” and “Nächster Tab” need no Claude",
            "“Ouvre Notes” opens the app as soon as you have said it",
        ],
    },
    Version {
        number: "0.4.80",
        date: on(2026, 12, 25),
        new: &[
            always("All of Dardo is in one window, with a list"),
            always("What you can say, and what is new, each on a page"),
            always("What it shows can be in English or in Spanish"),
            always("Your list stays small in the corner"),
            always("“Yes”, “no” and “stop” work in 14 languages"),
            needs("Remember that I use Safari", "It goes by that from then on", "With what it should know"),
            needs("Turn on Wi-Fi", "Presses the switch, if it is off", "Where there is one"),
        ],
        better: &[
            "Before it pays it asks, and only “yes, pay” is a yes",
            "To send, to pay and to type passwords: a switch for each",
            "Menus go by their name, too: “press Export”",
            "A button is found by the first line of what it says",
            "“Open the camera settings” opens that page of Privacy",
            "It waits for a slow page before it says “not sent”",
        ],
    },
    Version {
        number: "0.4.79",
        date: on(2026, 12, 25),
        new: &[
            needs("Press Save", "A button by its name, at once", "Where there is one"),
            always("Dardo for Windows and Linux: a first preview, without a voice"),
        ],
        better: &[
            "One click works in a window behind another, too",
            "The Spanish “para Dardo” after a request no longer stops it",
        ],
    },
    Version {
        number: "0.4.78",
        date: on(2026, 12, 24),
        new: &[
            always("What you add while a long job runs goes to that job"),
            always("A file opens by its path, in its app"),
        ],
        better: &[
            "It says that something is open once it is there",
            "Without a microphone it says what is missing",
        ],
    },
    Version {
        number: "0.4.77",
        date: on(2026, 12, 24),
        new: &[
            always("The arrow beside your mouse can go, in General"),
            always("⌥⇧⌘ alone can mute it"),
            always("The history has small pictures of what it opened"),
        ],
        better: &[
            "It remembers what you said forty requests ago",
            "Muting stops nothing: it goes on to its end",
            "After a mute it still knows what you talked about",
            "It closes the pages that it opened to look something up",
            "Its list goes once you talk of something else",
            "Dardo is in your screenshots and recordings",
            "The history has one line for each thing it did",
            "The history says what it asked you",
            "It tells you once Claude Code has your message",
            "“Four” finds the fourth tab while it works, too",
            "“Go to Dardo” goes to your tab about Dardo",
            "It can go to the other window of an app",
            "The Spanish “para Dardo” can mean “for Dardo”",
            "“Yes, please” and “um, yes” are a yes",
            "What you dictate never goes to a program without a window",
            "“Report this” is about the last thing that failed",
            "The first time, it says what is missing and what to do",
        ],
    },
    Version {
        number: "0.4.76",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "“Tell it yes” answers the question of Claude Code",
            "“One” finds its tab, also with a hint on the screen",
            "It answers in your language",
            "It gets through pages that move",
            "It looks for a new version once an hour",
            "Deleting the recordings deletes nothing else",
        ],
    },
    Version {
        number: "0.4.75",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "It works on MacBook Pro 14 and 16, and on Air 15",
            "Found and repaired by cristyansv",
        ],
    },
    Version {
        number: "0.4.74",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "A job no longer ends half done without telling you",
            "It uses less of your Claude plan",
            "Claude Code shows which step waits for your yes",
        ],
    },
    Version {
        number: "0.4.73",
        date: on(2026, 12, 24),
        new: &[
            tried("Put milk on my list", "A list of your own"),
        ],
        better: &[
            "What you want noted in Claude Code goes there",
            "Fewer noises are taken for one of your shortcuts",
        ],
    },
    Version {
        number: "0.4.72",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Your own shortcuts are heard far more often",
        ],
    },
    Version {
        number: "0.4.71",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Changing a setting no longer ends what it is doing",
            "Sent behind your windows, it stays in the same app",
        ],
    },
    Version {
        number: "0.4.70",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "It tells you when Claude gives no answer",
            "“In the background” begins at once, without a question",
        ],
    },
    Version {
        number: "0.4.69",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Choosing the mute keys tells you what is missing",
            "Changing them by voice asks you only once",
        ],
    },
    Version {
        number: "0.4.68",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "Behind your windows it opens and saves files, too",
        ],
    },
    Version {
        number: "0.4.67",
        date: on(2026, 12, 24),
        new: &[
            always("Claude Code can ask Dardo for things, and you decide"),
        ],
        better: &[
            "Right after it starts, dictated text goes in your field",
            "It no longer misses what a slow app asks",
        ],
    },
    Version {
        number: "0.4.66",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "What you say before muting it still gets done",
            "It sees what an app asks at the last moment",
            "A “yes” counts only after it has asked something",
            "While muted, the countdown shows the Esc key",
        ],
    },
    Version {
        number: "0.4.65",
        date: on(2026, 12, 24),
        new: &[],
        better: &[
            "“Go to” an app or tab is heard far better",
            "Orders after “ok” are heard too",
            "Numbers from one to nine are heard better",
            "If a new version fails at the start, the old one returns",
        ],
    },
    Version {
        number: "0.4.64",
        date: on(2026, 12, 24),
        new: &[
            needs("Work behind my windows", "You can say it now", "When you need your mouse"),
        ],
        better: &[
            "What did not work is told in your language",
            "The history says what each click was looking for",
        ],
    },
    Version {
        number: "0.4.63",
        date: on(2026, 12, 24),
        new: &[
            tried("Copy the screen", "And you see the picture"),
        ],
        better: &[
            "“Add that I’ll be late” goes after what you wrote",
        ],
    },
    Version {
        number: "0.4.62",
        date: on(2026, 12, 24),
        new: &[
            needs("When I say mail, open Gmail", "Shortcuts of your own", "With your own words"),
            tried("What’s new?", "Shows what has changed"),
            always("At the start, you get four things to try"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.61",
        date: on(2026, 12, 24),
        new: &[
            always("A new panel under the icon, with your last five requests"),
        ],
        better: &[
            "What is open already does not open twice",
            "It says what is missing, with a button to fix it",
        ],
    },
    Version {
        number: "0.4.60",
        date: on(2026, 12, 24),
        new: &[
            needs("Report this", "Writes a report, for you to send", "After something failed"),
        ],
        better: &[
            "Ask for its windows in your own words",
        ],
    },
    Version {
        number: "0.4.59",
        date: on(2026, 12, 24),
        new: &[
            tried("Open Dardo’s settings", "And its other windows"),
            always("Name one of its settings, and it changes it"),
        ],
        better: &[
            "Only you can change how Dardo works",
        ],
    },
    Version {
        number: "0.4.58",
        date: on(2026, 12, 24),
        new: &[
            always("“Cancel” is a button too, with the time that is left"),
            always("Its light tells you once what it means"),
        ],
        better: &[
            "A short “sí” is heard",
        ],
    },
    Version {
        number: "0.4.57",
        date: on(2026, 12, 23),
        new: &[
            always("You see what waits while it is busy"),
        ],
        better: &[
            "It no longer hangs when your headphones go away",
            "Long texts arrive whole in iTerm2, by gjordj",
            "It says when an app stays behind, by gjordj",
        ],
    },
    Version {
        number: "0.4.56",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Messages no longer end up in the wrong chat",
        ],
    },
    Version {
        number: "0.4.55",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Your text really arrives in busy terminals",
            "Chats and mail on web pages get their text",
            "In the background, text goes to no other window",
            "It no longer quits when told to open itself",
            "All of this is the work of gjordj",
        ],
    },
    Version {
        number: "0.4.54",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "The mute notice shows which key to press",
            "It rests while nothing happens",
        ],
    },
    Version {
        number: "0.4.53",
        date: on(2026, 12, 23),
        new: &[
            always("Requests with several parts always get a list"),
        ],
        better: &[
            "A part that needs your word waits for you",
            "“Cancel” leaves alone the mail you are writing",
        ],
    },
    Version {
        number: "0.4.52",
        date: on(2026, 12, 23),
        new: &[
            always("It tells you when Claude is slow"),
        ],
        better: &[
            "A misheard “yes” no longer closes the question",
        ],
    },
    Version {
        number: "0.4.51",
        date: on(2026, 12, 23),
        new: &[
            needs("Cancel", "Says no to what an app asks, too", "When an app asks something"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.50",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "When Claude does not answer, it asks again",
        ],
    },
    Version {
        number: "0.4.49",
        date: on(2026, 12, 23),
        new: &[
            always("It hears nothing while you are on a call"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.48",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "A pause no longer splits what you ask",
        ],
    },
    Version {
        number: "0.4.47",
        date: on(2026, 12, 23),
        new: &[
            always("The history has every request, step by step"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.46",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "It checks that your text is there before sending it",
        ],
    },
    Version {
        number: "0.4.45",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "It keeps up with the services that you have a key for",
        ],
    },
    Version {
        number: "0.4.44",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "“Go to” a tab or an app happens at once",
            "In a terminal, scrolling and closing tabs happen at once",
        ],
    },
    Version {
        number: "0.4.43",
        date: on(2026, 12, 23),
        new: &[
            always("Choose from one to ten seconds to cancel, or none"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.42",
        date: on(2026, 12, 23),
        new: &[
            always("Without internet its arrow is red, and your request waits"),
        ],
        better: &[
            "Two tabs closed in a row are really two",
            "It checks that a dragged tab has moved",
        ],
    },
    Version {
        number: "0.4.41",
        date: on(2026, 12, 23),
        new: &[
            needs("Two", "Goes to that tab of your terminal", "With the terminal open"),
            always("After an update, a list says what is new"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.40",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Answers show their buttons only when you point at them",
        ],
    },
    Version {
        number: "0.4.39",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "“Move this tab to the end” moves the right one",
            "What you say goes to your app, even with Settings open",
        ],
    },
    Version {
        number: "0.4.38",
        date: on(2026, 12, 23),
        new: &[
            always("The menu says what today’s tokens cost, more or less"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.37",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "An open AirDrop window no longer stops it",
            "The Spanish “pon” and “haz” are heard better",
        ],
    },
    Version {
        number: "0.4.36",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Apps with long names are heard",
        ],
    },
    Version {
        number: "0.4.35",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "A word that only sounds alike no longer opens an app",
        ],
    },
    Version {
        number: "0.4.34",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Part of its name is enough to open an app",
            "The names of your apps are heard much better",
        ],
    },
    Version {
        number: "0.4.33",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "It knows the names of the apps you have",
        ],
    },
    Version {
        number: "0.4.32",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "It sees web pages right after Chrome starts",
        ],
    },
    Version {
        number: "0.4.31",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Spanish orders with English app names are understood",
            "A click on a greyed-out button no longer counts as done",
        ],
    },
    Version {
        number: "0.4.30",
        date: on(2026, 12, 23),
        new: &[
            always("It can keep 14 days of what you ask"),
            always("It can record your voice for seven days, on your Mac"),
        ],
        better: &[
            "A click that changed nothing no longer counts as done",
            "It says that it listens only once it hears you",
        ],
    },
    Version {
        number: "0.4.29",
        date: on(2026, 12, 23),
        new: &[
            needs("Go to the Budget tab", "By its name", "When you have it open"),
            always("Long requests show a list that is crossed off"),
            always("When something fails, a card says what it tried"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.28",
        date: on(2026, 12, 23),
        new: &[],
        better: &[
            "Your first word is heard from its start",
            "The app opens while Claude is still thinking",
            "It looks at the screen you are at",
        ],
    },
    Version {
        number: "0.4.27",
        date: on(2026, 12, 23),
        new: &[
            always("It says whether your message was sent, or waits"),
        ],
        better: &[
            "“Send it” sends at once",
        ],
    },
    Version {
        number: "0.4.26",
        date: on(2026, 12, 23),
        new: &[
            always("“Ultra fast” does everything without a countdown"),
        ],
        better: &[
            "It finds your wireless headphones again after unmuting",
        ],
    },
    Version {
        number: "0.4.25",
        date: on(2026, 12, 22),
        new: &[
            always("The menu shows today’s tokens"),
        ],
        better: &[
            "Dragging works in busy apps too",
        ],
    },
    Version {
        number: "0.4.24",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Long jobs have no limit of steps or time",
        ],
    },
    Version {
        number: "0.4.23",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "It notices sooner that you have finished speaking",
            "It no longer says “sent” when it was not",
            "Nothing goes by itself while the screen is locked",
        ],
    },
    Version {
        number: "0.4.22",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Messages to a busy terminal are really sent",
        ],
    },
    Version {
        number: "0.4.21",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Your AirPods stay connected",
            "What you ask now goes before a long job",
            "Dictated text stays put until you say “send it”",
        ],
    },
    Version {
        number: "0.4.19",
        date: on(2026, 12, 22),
        new: &[
            always("It tells you when it cannot hear you"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.18",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "“Go on” is a yes, and “thanks” stops nothing",
        ],
    },
    Version {
        number: "0.4.17",
        date: on(2026, 12, 22),
        new: &[
            always("A private diary on your Mac of what went wrong"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.16",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "A “no” at the last moment still counts",
        ],
    },
    Version {
        number: "0.4.15",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "You can stop to think in the middle of a sentence",
            "Whatever you say stops the countdown, unless it is a yes",
        ],
    },
    Version {
        number: "0.4.14",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "Dictate for up to two minutes",
            "Your own words are heard far more often",
            "VoiceOver reads the answers on cards",
        ],
    },
    Version {
        number: "0.4.13",
        date: on(2026, 12, 22),
        new: &[
            always("Control twice mutes it, and twice again unmutes it"),
            always("Keep Control down to say one thing while it is muted"),
        ],
        better: &[
            "Updates come sooner, when you are not talking to it",
            "Simple orders take about half the time",
        ],
    },
    Version {
        number: "0.4.12",
        date: on(2026, 12, 22),
        new: &[
            needs("Learn Siobhan", "Words of your own, such as names", "With a name that you use"),
        ],
        better: &[
            "What you dictate is never lost",
            "VoiceOver says the answer beside the pointer",
        ],
    },
    Version {
        number: "0.4.11",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "It opens without a warning from macOS",
            "It says in plain words what it is about to do",
        ],
    },
    Version {
        number: "0.4.10",
        date: on(2026, 12, 22),
        new: &[
            always("It goes through your tabs, some seconds each"),
            needs("Go to the part about prices", "Any part, by its name", "On a page with parts"),
        ],
        better: &[
            "It hears every language your Mac is set to",
        ],
    },
    Version {
        number: "0.4.9",
        date: on(2026, 12, 22),
        new: &[
            always("Larger letters for its answers, if you like"),
        ],
        better: &[
            "Ask something before a payment, and it answers and waits",
        ],
    },
    Version {
        number: "0.4.8",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "It listens at once after an update",
        ],
    },
    Version {
        number: "0.4.7",
        date: on(2026, 12, 22),
        new: &[],
        better: &[
            "“Not yet” holds back a payment, too",
            "What matters in an answer is in bold",
        ],
    },
    Version {
        number: "0.4.6",
        date: on(2026, 12, 22),
        new: &[
            always("It counts down before what you did not ask for"),
            needs("Ask me first", "When you want to decide", "With anything you ask for"),
        ],
        better: &[
            "“Press enter” works at once",
        ],
    },
    Version {
        number: "0.4.5",
        date: on(2026, 12, 22),
        new: &[
            always("It installs Claude Code for you"),
        ],
        better: &[
            "A broken download goes on where it stopped",
        ],
    },
    Version {
        number: "0.4.4",
        date: on(2026, 12, 22),
        new: &[
            always("It hears you, with nothing to choose first"),
            always("The history can be deleted"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.3",
        date: on(2026, 12, 22),
        new: &[
            always("A new menu and new windows"),
        ],
        better: &[
            "“Open Music” opens the app, not the folder",
        ],
    },
    Version {
        number: "0.4.2",
        date: on(2026, 12, 22),
        new: &[
            always("It keeps itself up to date"),
            needs("Stop listening", "Turns its microphone off", "Said out loud"),
            always("The first start is one page with one button"),
        ],
        better: &[],
    },
    Version {
        number: "0.4.1",
        date: on(2026, 12, 22),
        new: &[
            always("Mute it with one tap"),
            needs("Go to the next part", "Moves on through a page", "On a page with parts"),
        ],
        better: &[
            "It never locks your Mac or forces an app to quit",
        ],
    },
    Version {
        number: "0.4.0",
        date: on(2026, 12, 22),
        new: &[
            always("It listens from the start"),
            always("It does what you ask without a question"),
            always("Answer its questions aloud"),
            tried("Scroll down", "At once, as “take a screenshot”"),
        ],
        better: &[
            "A new look",
        ],
    },
];
