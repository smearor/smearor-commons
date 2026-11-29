//! [`SpringDamping`] — the spring-damper coefficient newtype.

use serde::Deserialize;
use serde::Serialize;

/// Damping coefficient of a [`crate::JointKind::Spring`] joint —
/// opposing force per unit of relative approach velocity along the
/// anchor line.
///
/// Deliberately distinct from body [`crate::Damping`]: that one is a
/// dimensionless-per-second exponential decay rate applied to a body's
/// whole velocity, while this is a force coefficient acting on the
/// relative velocity of one anchor pair.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct SpringDamping(pub f64);

impl SpringDamping {
    /// No damping — an undamped spring oscillates freely.
    pub const ZERO: Self = Self(0.0);

    /// Creates a damping coefficient.
    pub const fn new(damping: f64) -> Self {
        Self(damping)
    }

    /// The numeric damping coefficient.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
