//! [`Speed`] — the scalar velocity-magnitude newtype.

use serde::Deserialize;
use serde::Serialize;

/// Scalar speed in units `U` per second — the magnitude counterpart
/// of the [`crate::Velocity`] vector, e.g. for speed thresholds like
/// [`crate::SolverConfig::rest_threshold`]. Carries `U` in the doc
/// contract only (same convention as [`crate::Slop`]).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Speed(pub f64);

impl Speed {
    /// Standstill.
    pub const ZERO: Self = Self(0.0);

    /// Creates a speed value.
    pub const fn new(speed: f64) -> Self {
        Self(speed)
    }

    /// The numeric speed in `U` per second.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
