use crate::learn::{Group, Texts, always, mutes, needs, pressed, tried};

pub const TEXTS: Texts = Texts {
    try_it: "Try it",
    none: "Nothing has these words",
    quoted: |words| format!("“{words}”"),
    groups: GROUPS,
};

#[rustfmt::skip] // One thing in each line.
const GROUPS: &[Group] = &[
    Group {
        title: "Talk to it",
        things: &[
            always("Just talk: it listens from the start"),
            tried("What’s on my screen?", "Tells you in a few words"),
            needs("And tomorrow?", "It knows what you talked about", "After another question"),
            mutes("Control twice", "Turns its microphone off, or on again"),
            always("Hold the keys that mute it to say just one thing"),
            needs("Stop listening", "Mutes it, and ends what it is doing", "Said out loud"),
            needs("Stop", "Ends everything, as Esc twice does", "While it works"),
            always("It hears nothing while you are on a call"),
            always("It understands 14 languages, and answers in yours"),
        ],
    },
    Group {
        title: "Apps and tabs",
        things: &[
            tried("Open Notes", "Goes to it if it is open"),
            tried("Open the Downloads folder", "Or any other folder"),
            tried("Open wikipedia.org", "In its tab, if it is open already"),
            needs("Go to the Budget tab", "Whichever app has it", "When you have it open"),
            needs("Next tab", "“Previous tab” goes back", "In an app with tabs"),
            needs("New tab", "“Close this tab” closes it", "In a browser or the terminal"),
            needs("Close the other tabs", "Only this one stays", "In a browser"),
            needs("Move this tab to the end", "Drags it, and looks if it is there", "In a browser"),
            needs("Go to the other window", "Of the same app", "With two windows of an app"),
        ],
    },
    Group {
        title: "On a page",
        things: &[
            tried("Scroll down", "“A bit more”, or “back to the top”"),
            needs("Go to the part about prices", "“Next section” goes on", "On a page with parts"),
            needs("Go back", "“Reload” loads the page again", "In a browser"),
            needs("Click the first link", "Or any button, by its name", "Where there is one"),
            needs("Again", "Repeats the last scroll, volume or brightness", "Right after it"),
        ],
    },
    Group {
        title: "Messages and texts",
        things: &[
            needs("Tell Ana I’m late", "", "Where you have a chat with Ana"),
            needs("Type I’ll be late", "Word for word, up to two minutes", "Where you can write"),
            needs("Send it", "Sends what you dictated, at once", "After you dictated something"),
            needs("Add that I’ll call you", "Goes after what you wrote", "Where you wrote something"),
            needs("Write a shopping list", "Writes the text for you", "Where you can write"),
            needs("Undo", "“Copy this” and “paste”, too", "Where you can write"),
            needs("Press enter", "Or any other key", "Where you can write"),
        ],
    },
    Group {
        title: "The terminal and Claude Code",
        things: &[
            needs("Three", "The third tab", "With the terminal open"),
            needs("Go to the last tab", "", "In the terminal or a browser"),
            needs("Tell it yes", "Answers its question", "When Claude Code asks you"),
            needs("Tell it to run the tests", "Writes it there, and sends it", "With Claude Code in front"),
            always("It tells you once Claude Code has your message"),
            always("Claude Code can ask it for things, if you allow it in General"),
        ],
    },
    Group {
        title: "Screen and sound",
        things: &[
            tried("Show me where the clock is", "Points at it, and clicks nothing"),
            tried("Take a screenshot", "Saves a picture of the screen"),
            tried("Copy the screen", "A picture of it, ready to paste"),
            always("Dardo is in your screenshots, until you turn that off in General"),
            needs("Go through my tabs, three seconds each", "", "With some open"),
            needs("Close the cards", "Clears what Dardo put on the screen", "When there is one"),
            always("Point at a card: it stays, and you can copy it"),
            tried("Louder", "“Quieter”, or “mute the sound”"),
            needs("Pause the music", "“Next song”, or “previous song”", "While it plays"),
            needs("More brightness", "“Less brightness” dims it", "On the screen of the Mac itself"),
            tried("Turn on Night Shift", "Or any other setting of your Mac"),
        ],
    },
    Group {
        title: "Your list and your words",
        things: &[
            tried("Put milk on my list", "On your own to-do list"),
            tried("What’s on my list?", ""),
            needs("I have the milk", "Takes it off your list", "With milk on your list"),
            needs("Remember that I use Safari", "It goes by that from then on", "With what it should know"),
            tried("What do you remember about me?", "It can forget any of it, too"),
            needs("When I say mail, open Gmail", "After that, just say mail", "With your own words"),
            needs("Learn Siobhan", "Hears that name, and spells it right", "With a name that you use"),
            needs("I want to mute you with Option and Space", "Changes the keys", "With any keys"),
        ],
    },
    Group {
        title: "Longer jobs",
        things: &[
            always("Ask for three things or more, and a list shows how far it is"),
            always("What you ask for meanwhile waits its turn"),
            needs("Do what this note says", "Step by step, to its end", "With a note of steps in front"),
            needs("Write to each of these people", "One yes for all of them", "With three people or more"),
            needs("Go on", "Takes up its list where it was", "After you stopped it"),
            needs("Tidy Downloads in the background", "You keep the mouse", "With anything you ask for"),
            needs("Work behind my windows", "From now on, the mouse is yours", "When you need your mouse"),
            always("It closes the pages that it opened to look something up"),
            always("Without internet it waits, and goes on when it is back"),
            needs("Report this", "Writes a report, for you to send", "After something failed"),
        ],
    },
    Group {
        title: "You decide",
        things: &[
            always("Before it does what you did not ask for, it waits"),
            needs("Cancel", "Stops it, and says no to questions", "While it works or asks"),
            needs("Yes", "“Go on” works, too", "When it asks you"),
            needs("Yes to all", "It asks no more about that request", "When it asks too much"),
            needs("Yes, pay", "For money, a yes alone is not enough", "When it asks whether to pay"),
            needs("Write to Ana, but ask me first", "Waits for your yes", "With anything you ask for"),
            always("Touch the mouse or the keyboard, and it stops"),
        ],
    },
    Group {
        title: "Dardo itself",
        things: &[
            tried("Open Dardo’s settings", ""),
            tried("Open Dardo’s history", "Your last 200 requests, step by step"),
            tried("What’s new?", "The newest things to try"),
            tried("How much have you used today?", "Tokens, and what they cost"),
            needs("Hide the arrow beside my mouse", "Or change any other setting", "When it is in your way"),
            pressed("Shift, Command and Space", "Opens its menu, in any app"),
            always("It keeps itself up to date, while you are not using it"),
            always("It can keep your requests for 14 days, on your Mac"),
            always("It can record your voice, to find out what it misheard"),
            always("VoiceOver reads its answers and its buttons"),
        ],
    },
];
