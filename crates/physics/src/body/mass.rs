//! [`Mass`] — the body-mass newtype, validated `> 0` at
//! [`crate::Body::dynamic`].

use crate::InverseMass;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;

/// Body mass. Only mass *ratios* matter to the impulse solver, so the
/// absolute scale is free — pick whatever the consumer's domain uses.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Mass(pub f64);

impl Mass {
    /// Creates a mass value.
    pub const fn new(mass: f64) -> Self {
        Self(mass)
    }

    /// The numeric mass value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// `1/m` — the solver's [`InverseMass`] weight for impulse and
    /// positional-correction math.
    pub fn inverse(self) -> InverseMass {
        InverseMass::new(1.0 / self.0)
    }
}

impl Display for Mass {
    /// The numeric mass value.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
