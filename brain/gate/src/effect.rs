//! What a line does that cannot be taken back.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// It also publishes, submits a form or runs what is written in a terminal.
    Sends,
    Deletes,
    Pays,
    /// It types a password, or sends one.
    SignsIn,
    /// A list or a plan.
    Leaves,
    /// An app, a window or a tab, and what was not saved there is lost.
    Closes,
    /// It changes something in Dardo itself: a setting, or what it keeps.
    Itself,
}

pub type Effects = BTreeSet<Effect>;

/// What the protocol calls each of them: `does` of a `confirm.request`.
const NAMES: [(Effect, &str); 7] = [
    (Effect::Sends, "sends"),
    (Effect::Deletes, "deletes"),
    (Effect::Pays, "pays"),
    (Effect::SignsIn, "signs in"),
    (Effect::Leaves, "leaves"),
    (Effect::Closes, "closes"),
    (Effect::Itself, "itself"),
];

impl Effect {
    /// What something may do of which nobody knows more.
    pub fn all() -> Effects {
        use Effect::{Closes, Deletes, Itself, Leaves, Pays, Sends, SignsIn};
        [Sends, Deletes, Pays, SignsIn, Leaves, Closes, Itself].into()
    }

    /// The names of all these.
    pub fn names(does: &Effects) -> Vec<String> {
        let named = NAMES.iter().filter(|(effect, _)| does.contains(effect));
        named.map(|(_, name)| name.to_string()).collect()
    }

    /// What these are the names of. One that nobody here knows is left out: the brain may be newer.
    pub fn named(names: &[String]) -> Effects {
        let known = NAMES.iter().filter(|(_, name)| names.iter().any(|one| one == name));
        known.map(|(effect, _)| *effect).collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn an_app_reads_the_names_that_the_protocol_has() {
        let protocol = include_str!("../../../protocol/dardo-protocol.v1.json");
        let protocol: Value = serde_json::from_str(protocol).unwrap();
        let known = &protocol["$defs"]["ConfirmRequest"]["properties"]["does"]["items"]["enum"];
        assert_eq!(*known, json!(Effect::names(&Effect::all())));
    }

    #[test]
    fn each_is_read_from_its_name_and_no_other() {
        for effect in Effect::all() {
            let does = Effects::from([effect]);
            assert_eq!(Effect::named(&Effect::names(&does)), does);
        }
        assert_eq!(Effect::named(&Effect::names(&Effect::all())), Effect::all());
    }

    #[test]
    fn a_name_that_nobody_here_knows_is_left_out() {
        let names = ["prints", "deletes", "Sends"].map(String::from);
        assert_eq!(Effect::named(&names), Effects::from([Effect::Deletes]));
    }
}
