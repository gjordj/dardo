//! The one page before the first task. The box has a line of it too, for as long as
//! something is missing.

#[derive(Debug)]
pub struct Texts {
    pub title: &'static str,

    // What there is to do.
    pub think: &'static str,
    pub hear: &'static str,
    pub act: &'static str,
    pub see: &'static str,
    pub what_is_sent: &'static str,

    // On the buttons.
    pub install: &'static str,
    /// Where it stands alone.
    pub install_claude: &'static str,
    pub sign_in: &'static str,
    pub allow: &'static str,
    pub open_system_settings: &'static str,
    pub restart: &'static str,
}
