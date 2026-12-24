//! The noise of a room. What is well above it is a voice.

/// Speech is this far above the noise of the room, and never below this level.
const ABOVE_NOISE_DB: f64 = 12.0;
const FAINTEST_DB: f64 = -45.0;
/// What a room sounds like until it is heard.
pub const UNHEARD: Room = Room { noise_db: -60.0 };

#[derive(Debug, Clone, Copy)]
pub struct Room {
    pub noise_db: f64,
}

impl Room {
    pub fn is_voice(&self, db: f64) -> bool {
        db > FAINTEST_DB.max(self.noise_db + ABOVE_NOISE_DB)
    }

    /// How loud it was in one more moment without a voice.
    pub fn sounds(&mut self, db: f64) {
        self.noise_db = 0.95 * self.noise_db + 0.05 * db;
    }
}
