//! What the light of the companion means.

use serde::{Deserialize, Serialize};

/// Those that they are told of. Orange and red come with words of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Light {
    Hears,
    Thinks,
    Muted,
    Offline,
}

/// What it says beside each, in English and in Spanish.
pub const HEARS: [&str; 2] = ["Lit: I hear you", "Encendida: te oigo"];
pub const THINKS: [&str; 2] = ["This light: I'm thinking", "Esta luz: estoy pensando"];
pub const OFFLINE: [&str; 2] = [
    "Red wifi: no internet. I'll go on when it's back.",
    "Wifi en rojo: sin internet. Sigo en cuanto vuelva.",
];
/// Before the keys that end it, and after them.
pub const MUTED: [[&str; 2]; 2] = [
    ["Dim: I'm muted. Press ", " to talk."],
    ["Apagada: no te oigo. Pulsa ", " para hablar."],
];
