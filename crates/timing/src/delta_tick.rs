//! `DeltaTick` — one [`crate::DeltaClock::tick`] result.

use std::time::Duration;

/// The raw and the EMA-smoothed frame delta of one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeltaTick {
    /// Wall time since the previous tick.
    pub dt: Duration,
    /// Exponentially-smoothed `dt` — for jitter-tolerant integration.
    /// The first tick seeds the EMA with the raw `dt`.
    pub smoothed: Duration,
}
