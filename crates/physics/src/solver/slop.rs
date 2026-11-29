//! [`Slop`] — the rest-penetration tolerance newtype.

use serde::Deserialize;
use serde::Serialize;

/// Tolerated rest penetration in units `U` — the jitter threshold.
/// Penetrations below `slop` are left alone by positional correction
/// so resting bodies do not micro-jitter; `≈ 0.5` covers board units.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Slop(pub f64);

impl Slop {
    /// Creates a slop value.
    pub const fn new(slop: f64) -> Self {
        Self(slop)
    }

    /// The numeric tolerance.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
