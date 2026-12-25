//! The signs of the window: what a page is about, or a row, at one glance.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    // Of the pages.
    Spark,
    Gift,
    Words,
    Shortcuts,
    History,
    Microphone,
    Timer,
    Shield,

    // Of what one sets.
    Size,
    Login,
    Plug,
    Arrow,
    List,
    Screen,
    Gauge,
    Globe,
    Ask,
    Bolt,
    Send,
    Pay,
    Key,
    Record,

    Find,
    Tick,
}

impl Sign {
    #[cfg(test)]
    pub const ALL: [Sign; 24] = [
        Sign::Spark,
        Sign::Gift,
        Sign::Words,
        Sign::Shortcuts,
        Sign::History,
        Sign::Microphone,
        Sign::Timer,
        Sign::Shield,
        Sign::Size,
        Sign::Login,
        Sign::Plug,
        Sign::Arrow,
        Sign::List,
        Sign::Screen,
        Sign::Gauge,
        Sign::Globe,
        Sign::Ask,
        Sign::Bolt,
        Sign::Send,
        Sign::Pay,
        Sign::Key,
        Sign::Record,
        Sign::Find,
        Sign::Tick,
    ];
}
