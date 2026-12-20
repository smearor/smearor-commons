//! The pad model — pointer routing state plus per-key payloads.

use std::time::Duration;

use crate::layout::KEYS;

/// Which keys latch on click — the rest are momentary (press flash).
pub const TOGGLE_KEYS: &[usize] = &[1, 14];

/// mpris key index — click toggles play/pause.
pub const MPRIS_KEY: usize = 2;
/// badge key index — click clears the unread count.
pub const BADGE_KEY: usize = 12;
/// numpad key index — presses resolve to an inner cell.
pub const NUMPAD_KEY: usize = 8;

/// The whole pad model — pressed/hover routing plus per-key payloads.
#[derive(Clone, Copy)]
pub struct Pad {
    /// Key under the pointer right now.
    pub hover: Option<usize>,
    /// Key currently held down.
    pub pressed: Option<usize>,
    /// Latched on/off state for `TOGGLE_KEYS`.
    pub toggled: [bool; KEYS],
    /// mpris key: playback state.
    pub playing: bool,
    /// mpris key: track position in seconds.
    pub track_pos: f64,
    /// badge key: unread count — grows on a tick, clears on click.
    pub unread: u32,
    /// numpad key: inner cell pressed, `Grid::index` of it.
    pub numpad_pressed: Option<u32>,
    /// Last tick — dt for the mpris position.
    pub last_secs: Duration,
}

impl Pad {
    /// Fresh pad with demo defaults.
    pub fn new() -> Self {
        Self {
            hover: None,
            pressed: None,
            toggled: [false; KEYS],
            playing: true,
            track_pos: 84.0,
            unread: 3,
            numpad_pressed: None,
            last_secs: Duration::ZERO,
        }
    }

    /// Advances animations — mpris position, unread growth.
    pub fn tick(&mut self, secs: Duration) {
        let dt = (secs - self.last_secs).as_secs_f64();
        self.last_secs = secs;
        if self.playing {
            self.track_pos = (self.track_pos + dt) % 240.0;
        }
        // Unread grows ~one every four seconds, capped.
        self.unread = (self.unread + u32::from(secs.as_secs().is_multiple_of(4) && secs.subsec_millis() < 30)).min(99);
    }
}
