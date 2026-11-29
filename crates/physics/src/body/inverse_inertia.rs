//! [`InverseInertia`] — the solver's `1/I` weight: torque math runs
//! on inverse moments of inertia, where `0` represents an infinite
//! moment (a body that cannot be spun).

use serde::Deserialize;
use serde::Serialize;

/// The inverse moment of inertia `1/I` — the torque-solver weight.
/// [`InverseInertia::ZERO`] is the *infinite* moment of `Kinematic`
/// and `Static` bodies: impulses never rotate them.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct InverseInertia(pub f64);

impl InverseInertia {
    /// Zero inverse inertia — the infinite moment of an unspinnable
    /// body.
    pub const ZERO: Self = Self(0.0);

    /// An inverse inertia of `value` — no positivity check: `0` is
    /// the legitimate infinite-moment weight.
    pub const fn new(value: f64) -> Self {
        Self(value)
    }

    /// The wrapped `1/I` value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
