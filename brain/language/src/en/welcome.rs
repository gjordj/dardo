use crate::welcome::Texts;

pub const TEXTS: Texts = Texts {
    open: "Say “open Notes”",
    write: "Say “write a shopping list”",
    mute_with_control: "Mute me with Control twice, and twice again",
    mute: |keys| format!("Mute me with {keys}, and once again"),
    report: "If something fails, say “report this”",

    loads: |percent| format!("Getting ready to hear you, {percent:.0}%"),
    not_yet: "Dim: I can’t hear you yet",
    click_here: "Turn on Dardo",

    home: "I live up here.",
    home_with_keys: ["I live up here. ", " mutes me."],
    no_home: "My icon does not show in the menu bar.",
    no_home_with_keys: ["My icon does not show in the menu bar. ", " opens my menu."],
};
