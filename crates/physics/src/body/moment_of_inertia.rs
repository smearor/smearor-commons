//! [`MomentOfInertia`] — the rotational-inertia newtype, validated
//! `> 0` at [`crate::Body::dynamic`].

use crate::InverseInertia;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;

/// Moment of inertia around the body center — the rotational
/// counterpart of [`crate::Mass`]; only ratios matter to the solver.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct MomentOfInertia(pub f64);

impl MomentOfInertia {
    /// Creates a moment-of-inertia value.
    pub const fn new(inertia: f64) -> Self {
        Self(inertia)
    }

    /// The numeric value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// `1/I` — the solver's [`crate::InverseInertia`] weight for
    /// torque math.
    pub fn inverse(self) -> InverseInertia {
        InverseInertia::new(1.0 / self.0)
    }
}

impl Display for MomentOfInertia {
    /// The numeric value.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
