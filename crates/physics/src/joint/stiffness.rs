//! [`Stiffness`] — the spring-constant newtype.

use serde::Deserialize;
use serde::Serialize;

/// Spring constant of a [`crate::JointKind::Spring`] joint — force
/// per unit of extension `dist − rest_length`. A sim-internal scalar
/// in the engine's mass/velocity units (the engine knows no Newtons).
///
/// Stability of the explicit integration: `k·dt/m_eff < 2` — see
/// [`crate::SpringConfig`].
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Stiffness(pub f64);

impl Stiffness {
    /// No spring force — an inert spring.
    pub const ZERO: Self = Self(0.0);

    /// Creates a stiffness value.
    pub const fn new(stiffness: f64) -> Self {
        Self(stiffness)
    }

    /// The numeric spring constant.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
