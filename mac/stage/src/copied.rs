//! A picture of the screen that went into the clipboard: macOS shows only those
//! that it saves.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::life::Life;

/// As long as macOS shows its own, with the time in which it fades.
const LASTS: Duration = Duration::from_millis(5800);

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Copied {
    /// The file: a PNG or a JPEG.
    pub picture: Arc<[u8]>,
    pub life: Life,
}

impl Copied {
    pub fn new(picture: &[u8], now: Instant) -> Copied {
        Copied {
            picture: picture.into(),
            life: Life::brief(now, LASTS),
        }
    }
}
