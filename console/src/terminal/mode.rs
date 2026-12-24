//! The input mode of a console of Windows, as `GetConsoleMode` tells it.

const MOUSE_INPUT: u32 = 0x10;
const INSERT: u32 = 0x20;
const QUICK_EDIT: u32 = 0x40;
const EXTENDED: u32 = 0x80;
const AUTO_POSITION: u32 = 0x100;

/// All of it. Three of the settings are told only once a program has set them, and
/// whoever sets one sets the others with it: until then they are as Windows has them
/// for everybody.
pub fn whole(mode: u32) -> u32 {
    match mode & EXTENDED {
        0 => mode | EXTENDED | QUICK_EDIT | INSERT | AUTO_POSITION,
        _ => mode,
    }
}

/// The same, but a click selects nothing. It is not for the program either: else
/// Windows Terminal and others give it the clicks with which the user selects there.
pub fn without_clicks(whole: u32) -> u32 {
    whole & !(QUICK_EDIT | MOUSE_INPUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys as they are typed, lines, and what is typed is shown.
    const KEYS: u32 = 0x7;

    #[test]
    fn only_the_clicks_are_taken_and_all_of_it_is_known_to_give_it_back() {
        let usual = 0x1F7;
        assert_eq!(whole(usual), usual);
        assert_eq!(without_clicks(usual), KEYS | INSERT | EXTENDED | AUTO_POSITION);
        // Nobody has set them yet.
        assert_eq!(whole(KEYS | MOUSE_INPUT), usual);
        // The user has switched it off.
        let off = KEYS | MOUSE_INPUT | EXTENDED | INSERT;
        assert_eq!(whole(off), off);
        assert_eq!(without_clicks(off), KEYS | EXTENDED | INSERT);
    }
}
