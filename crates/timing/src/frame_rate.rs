//! `FrameRate` — the render-rate cap newtype.

use std::time::Duration;

use serde::Deserialize;
use serde::Serialize;

/// A frame rate in frames per second.
///
/// Wraps `f64` so the budget math lives with the unit: consumers hold a
/// `FrameRate` (a UI slider, a config value) and a
/// [`crate::FrameLimiter`] turns it into render decisions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct FrameRate(pub f64);

impl FrameRate {
    /// Uncapped-as-practical rate for a 60 Hz frame clock.
    pub const DEFAULT: Self = Self(60.0);

    /// A frame rate in frames per second.
    pub const fn new(fps: f64) -> Self {
        Self(fps)
    }

    /// The rate in frames per second.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// Minimum wall time between two frames - `1 / fps`, clamped into
    /// `1..=240 Hz` so degenerate rates (0, negative, infinity) cannot
    /// produce a zero or negative budget.
    pub fn frame_budget(self) -> Duration {
        Duration::from_secs_f64(1.0 / self.0.clamp(1.0, 240.0))
    }

    /// Whether `self` allows a faster cadence than `other`.
    pub fn exceeds(self, other: Self) -> bool {
        self.0 > other.0
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(FrameRate);

#[cfg(test)]
mod tests {
    use super::FrameRate;
    use std::time::Duration;

    #[test]
    fn budget_is_reciprocal_rate() {
        assert_eq!(FrameRate::new(60.0).frame_budget(), Duration::from_secs_f64(1.0 / 60.0));
    }

    #[test]
    fn degenerate_rates_clamp() {
        assert_eq!(FrameRate::new(0.0).frame_budget(), Duration::from_secs(1));
        assert_eq!(FrameRate::new(-3.0).frame_budget(), Duration::from_secs(1));
        assert_eq!(FrameRate::new(f64::INFINITY).frame_budget(), Duration::from_secs_f64(1.0 / 240.0));
    }
}
