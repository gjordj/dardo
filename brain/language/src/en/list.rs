use crate::list::Texts;

pub const TEXTS: Texts = Texts {
    title: "My list",
    more: |count| format!("{count} more"),
    step: |at, all| format!("{at} of {all}"),
    empty: "Nothing is on your list",

    open: "Show the list",
    hide: "Hide it until something changes",
    close: "Close the list",

    in_corner: "Show my list in the corner",
};
