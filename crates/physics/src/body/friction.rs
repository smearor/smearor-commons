//! [`Friction`] — the Coulomb friction-coefficient newtype.

use serde::Deserialize;
use serde::Serialize;

/// Coulomb friction coefficient `>= 0` — caps the tangential impulse
/// `|j_t| <= μ·j_n` during contact resolution (lands in P2).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Friction(pub f64);

impl Friction {
    /// Frictionless contact.
    pub const ZERO: Self = Self(0.0);

    /// Creates a friction coefficient.
    pub const fn new(friction: f64) -> Self {
        Self(friction)
    }

    /// The numeric coefficient.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
