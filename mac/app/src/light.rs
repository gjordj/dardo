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
