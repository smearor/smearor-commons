//! [`AccumulatedImpulse`] — the warm-startable impulse a row carries.

use serde::Deserialize;
use serde::Serialize;
use std::ops::AddAssign;
use std::ops::Sub;

/// The impulse a [`JointRow`] accumulated over this step's passes —
/// seeded by warm start, grown by the iterations, stored as the next
/// step's [`JointSeed`] entry. Scalar: the row's axis direction is
/// sampled per pass, the accumulator keeps only the magnitude.
///
/// [`JointSeed`]: crate::solver::JointSeed
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct AccumulatedImpulse(pub f64);

impl AccumulatedImpulse {
    /// No impulse — a cold-started row.
    pub(crate) const ZERO: Self = Self(0.0);

    /// Wraps an impulse magnitude.
    pub(crate) fn new(value: f64) -> Self {
        Self(value)
    }

    /// The raw magnitude — for clamping and seed lookups.
    pub(crate) fn as_f64(self) -> f64 {
        self.0
    }
}

impl AddAssign<f64> for AccumulatedImpulse {
    fn add_assign(&mut self, rhs: f64) {
        self.0 += rhs;
    }
}

impl Sub for AccumulatedImpulse {
    type Output = f64;

    fn sub(self, rhs: Self) -> f64 {
        self.0 - rhs.0
    }
}
