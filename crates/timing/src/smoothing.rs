//! `Smoothing` — the EMA weight newtype, clamped to `0.0..=1.0`.
//!
//! An exponential moving average weighs each new sample by `alpha`:
//! `ema += (sample - ema) * alpha`. `0.0` never adapts (the EMA holds
//! its seed), `1.0` disables smoothing (`ema == sample`). The newtype
//! carries the clamp so consumers cannot construct an out-of-range
//! weight — deserialization is `transparent` like `FrameRate`'s, so
//! config files may hold any f64; [`Smoothing::new`] clamps on use.

use serde::Deserialize;
use serde::Serialize;

/// An EMA weight in `0.0..=1.0` — see the module docs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Smoothing(f64);

impl Smoothing {
    /// `0.0` — never adapts, the EMA holds its first sample forever.
    pub const OFF: Self = Self(0.0);

    /// `1.0` — smoothing disabled, the EMA mirrors each new sample.
    pub const FULL: Self = Self(1.0);

    /// The crate-wide default weight.
    pub const DEFAULT: Self = Self(0.1);

    /// A weight clamped into `0.0..=1.0`.
    pub fn new(alpha: f64) -> Self {
        Self(alpha.clamp(0.0, 1.0))
    }

    /// The weight as the raw multiplier.
    pub fn as_f64(self) -> f64 {
        self.0
    }
}

impl Default for Smoothing {
    /// [`Smoothing::DEFAULT`].
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<f64> for Smoothing {
    /// `Smoothing::new` — clamps.
    fn from(alpha: f64) -> Self {
        Self::new(alpha)
    }
}

impl From<Smoothing> for f64 {
    /// `Smoothing::as_f64`.
    fn from(smoothing: Smoothing) -> Self {
        smoothing.as_f64()
    }
}

#[cfg(test)]
mod tests {
    use super::Smoothing;

    #[test]
    fn new_clamps_into_range() {
        assert_eq!(Smoothing::new(5.0).as_f64(), 1.0);
        assert_eq!(Smoothing::new(-1.0).as_f64(), 0.0);
        assert_eq!(Smoothing::new(0.3).as_f64(), 0.3);
    }

    #[test]
    fn constants_are_range_edges() {
        assert_eq!(Smoothing::OFF.as_f64(), 0.0);
        assert_eq!(Smoothing::FULL.as_f64(), 1.0);
    }
}
