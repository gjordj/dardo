//! Who else can change a file of Windows, by what its list of rights says. No
//! call of Windows is made here, so any system can test it.

/// Administrators, the system itself and its installer can change any file. By
/// their numbers: their names are in the language of the computer.
const CAN_ANYWAY: [&str; 3] = [
    "S-1-5-32-544",
    "S-1-5-18",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];

/// The kinds of an entry (`ACE_HEADER`). The two that come with a condition
/// count as if it held.
const ALLOWS: [u8; 2] = [0, 9];
const DENIES: [u8; 2] = [1, 10];
/// It is for what will be made in the folder, and not for the folder. What is
/// there has a list of its own.
const FOR_WHAT_IS_IN_IT: u8 = 0x08;
/// To read a file, to run it and to look at its rights, also by the two rights
/// that stand for all of that. Whatever else there is changes something, or lets
/// somebody change it later.
const HARMLESS: u32 = 0x0012_00A9 | 0x8000_0000 | 0x2000_0000;

/// One entry of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: u8,
    pub flags: u8,
    pub rights: u32,
    /// By number. Empty when the entry is of a kind that nobody here can read.
    pub whose: String,
}

/// Whether an entry of this kind has its rights and then a number, as `Entry` does.
pub fn can_be_read(kind: u8) -> bool {
    ALLOWS.contains(&kind) || DENIES.contains(&kind)
}

/// Nobody but `me` and those who can anyway owns it, or may change it. A file
/// without a list (`None`) is anybody's.
pub fn only_ours(me: &str, owner: &str, list: Option<&[Entry]>) -> bool {
    let is_ours = |who: &str| who == me || CAN_ANYWAY.contains(&who);
    let is_harmless = |entry: &Entry| {
        entry.flags & FOR_WHAT_IS_IN_IT != 0
            || DENIES.contains(&entry.kind)
            || ALLOWS.contains(&entry.kind) && (is_ours(&entry.whose) || entry.rights & !HARMLESS == 0)
    };
    is_ours(owner) && list.is_some_and(|list| list.iter().all(is_harmless))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "S-1-5-21-1111111111-2222222222-3333333333-1001";
    const SOMEBODY: &str = "S-1-5-21-1111111111-2222222222-3333333333-1002";
    const ADMINISTRATORS: &str = CAN_ANYWAY[0];
    const SYSTEM: &str = CAN_ANYWAY[1];
    const INSTALLER: &str = CAN_ANYWAY[2];
    const EVERYBODY: &str = "S-1-1-0";
    const USERS: &str = "S-1-5-32-545";
    const APPS: &str = "S-1-15-2-1";
    const WHOEVER_MADE_IT: &str = "S-1-3-0";

    // As `icacls` calls them.
    const FULL: u32 = 0x001F_01FF;
    const MODIFY: u32 = 0x0013_01BF;
    const READ_AND_RUN: u32 = 0x0012_00A9;

    fn allows(whose: &str, rights: u32) -> Entry {
        Entry {
            kind: ALLOWS[0],
            flags: 0,
            rights,
            whose: whose.into(),
        }
    }

    fn for_what_is_in_it(entry: Entry) -> Entry {
        Entry {
            // To files and to folders.
            flags: FOR_WHAT_IS_IN_IT | 0x03,
            ..entry
        }
    }

    /// Of a folder in the profile of the user.
    fn at_home() -> Vec<Entry> {
        [SYSTEM, ADMINISTRATORS, ME].map(|who| allows(who, FULL)).into()
    }

    /// Of a folder in Program Files.
    fn installed() -> Vec<Entry> {
        vec![
            allows(INSTALLER, FULL),
            for_what_is_in_it(allows(INSTALLER, 0x1000_0000)),
            allows(SYSTEM, MODIFY),
            allows(ADMINISTRATORS, MODIFY),
            allows(USERS, READ_AND_RUN),
            for_what_is_in_it(allows(USERS, 0xA000_0000)),
            for_what_is_in_it(allows(WHOEVER_MADE_IT, 0x1000_0000)),
            allows(APPS, READ_AND_RUN),
        ]
    }

    #[test]
    fn what_the_user_or_the_system_put_there_is_ours() {
        for owner in [ME, ADMINISTRATORS, SYSTEM, INSTALLER] {
            assert!(only_ours(ME, owner, Some(&at_home())), "{owner}");
            assert!(only_ours(ME, owner, Some(&installed())), "{owner}");
        }
        // Everybody may look.
        for rights in [READ_AND_RUN, 0x8000_0000, 0xA000_0000, 0] {
            let list = [at_home(), vec![allows(EVERYBODY, rights)]].concat();
            assert!(only_ours(ME, ME, Some(&list)), "{rights:x}");
        }
    }

    #[test]
    fn what_somebody_else_owns_is_not() {
        for owner in [SOMEBODY, USERS, EVERYBODY, WHOEVER_MADE_IT, ""] {
            assert!(!only_ours(ME, owner, Some(&at_home())), "{owner}");
        }
    }

    #[test]
    fn what_somebody_else_may_change_is_not() {
        for who in [SOMEBODY, USERS, EVERYBODY, APPS, WHOEVER_MADE_IT, ""] {
            // Write, add to its end or make a folder, what is written beside it, how
            // it is marked, throw away what is in it, throw it away, its list, its
            // owner, everything, and to write.
            for right in [
                0x2,
                0x4,
                0x10,
                0x100,
                0x40,
                0x1_0000,
                0x4_0000,
                0x8_0000,
                0x1000_0000,
                0x4000_0000,
            ] {
                let list = [at_home(), vec![allows(who, READ_AND_RUN | right)]].concat();
                assert!(!only_ours(ME, ME, Some(&list)), "{who} {right:x}");
            }
        }
        // Whoever may only say so under a condition.
        let mut entry = allows(EVERYBODY, FULL);
        entry.kind = ALLOWS[1];
        assert!(!only_ours(ME, ME, Some(&[entry])));
    }

    #[test]
    fn an_entry_that_takes_a_right_away_gives_none() {
        for kind in DENIES {
            let mut entry = allows(EVERYBODY, FULL);
            entry.kind = kind;
            let list = [vec![entry], at_home()].concat();
            assert!(only_ours(ME, ME, Some(&list)));
        }
    }

    #[test]
    fn what_nobody_can_read_counts_as_open_to_all() {
        assert!(!only_ours(ME, ME, None), "no list");
        // An empty one lets nobody in.
        assert!(only_ours(ME, ME, Some(&[])));
        assert!([ALLOWS, DENIES].concat().into_iter().all(can_be_read));
        // Behind the rights of these is something else, and not whose they are.
        for kind in [4, 5, 11, 21, 255] {
            assert!(!can_be_read(kind), "{kind}");
            let mut entry = allows("", 0);
            entry.kind = kind;
            let list = [at_home(), vec![entry]].concat();
            assert!(!only_ours(ME, ME, Some(&list)), "{kind}");
        }
    }
}
