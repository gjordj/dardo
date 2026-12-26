//! The keys: how each is called, and why they cannot have some of them.

pub use crate::written::keys::{Names, Texts, UsedFor};

/// What macOS and nearly every app do with some keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Spotlight,
    SwitchesTheKeyboard,
    SearchesInFinder,
    Emoji,
    SwitchesTheApp,
    SwitchesTheWindow,
    Quits,
    LogsOut,
    LocksTheScreen,
    ClosesTheWindow,
    Hides,
    HidesTheOthers,
    Minimizes,
    OpensTheSettings,
    FillsTheScreen,
    Copies,
    Pastes,
    Cuts,
    Undoes,
    Redoes,
    SelectsAll,
    Saves,
    Prints,
    MakesANewOne,
    Opens,
    Finds,
    OpensATab,
    TakesAScreenshot,
    Helps,
    MissionControl,
    AppExpose,
    SwitchesTheSpace,
}

impl UsedFor {
    pub fn what(&self, does: Does) -> &'static str {
        match does {
            Does::Spotlight => self.spotlight,
            Does::SwitchesTheKeyboard => self.switching_the_keyboard,
            Does::SearchesInFinder => self.searching_in_finder,
            Does::Emoji => self.emoji,
            Does::SwitchesTheApp => self.switching_the_app,
            Does::SwitchesTheWindow => self.switching_the_window,
            Does::Quits => self.quitting,
            Does::LogsOut => self.logging_out,
            Does::LocksTheScreen => self.locking_the_screen,
            Does::ClosesTheWindow => self.closing_the_window,
            Does::Hides => self.hiding,
            Does::HidesTheOthers => self.hiding_the_others,
            Does::Minimizes => self.minimizing,
            Does::OpensTheSettings => self.opening_the_settings,
            Does::FillsTheScreen => self.filling_the_screen,
            Does::Copies => self.copying,
            Does::Pastes => self.pasting,
            Does::Cuts => self.cutting,
            Does::Undoes => self.undoing,
            Does::Redoes => self.redoing,
            Does::SelectsAll => self.selecting_all,
            Does::Saves => self.saving,
            Does::Prints => self.printing,
            Does::MakesANewOne => self.making_a_new_one,
            Does::Opens => self.opening,
            Does::Finds => self.finding,
            Does::OpensATab => self.opening_a_tab,
            Does::TakesAScreenshot => self.taking_a_screenshot,
            Does::Helps => self.helping,
            Does::MissionControl => self.mission_control,
            Does::AppExpose => self.app_expose,
            Does::SwitchesTheSpace => self.switching_the_space,
        }
    }
}
