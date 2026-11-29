//! [`InverseMass`] — the solver's `1/m` weight: impulse and
//! positional-correction math runs on inverse masses, where `0`
//! represents an infinite mass (immovable body).

use serde::Deserialize;
use serde::Serialize;

/// The inverse mass `1/m` in `1/kg` — the impulse-solver weight.
/// [`InverseMass::ZERO`] is the *infinite* mass of `Kinematic` and
/// `Static` bodies: impulses never move them.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct InverseMass(pub f64);

impl InverseMass {
    /// Zero inverse mass — the infinite mass of an immovable body.
    pub const ZERO: Self = Self(0.0);

    /// An inverse mass of `value` — no positivity check: `0` is the
    /// legitimate infinite-mass weight.
    pub const fn new(value: f64) -> Self {
        Self(value)
    }

    /// The wrapped `1/m` value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}

impl std::ops::Add for InverseMass {
    type Output = Self;

    /// Inverse masses add — the effective inverse mass of a contact
    /// pair is the sum of both weights.
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}
