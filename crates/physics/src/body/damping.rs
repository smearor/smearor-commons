//! [`Damping`] — the exponential velocity-damping newtype.

use serde::Deserialize;
use serde::Serialize;

/// Exponential damping rate per second, applied to linear and angular
/// velocity as `v *= 1 / (1 + dt·d)` — the Box2D form, which stays
/// stable (never reverses or amplifies) at arbitrarily large `dt`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Damping(pub f64);

impl Damping {
    /// No damping — velocity persists until collisions or impulses.
    pub const ZERO: Self = Self(0.0);

    /// Creates a damping rate.
    pub const fn new(damping: f64) -> Self {
        Self(damping)
    }

    /// The numeric rate per second.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// The velocity multiplier for one `dt` slice.
    pub fn decay_factor(self, dt_seconds: f64) -> f64 {
        1.0 / (1.0 + dt_seconds * self.0)
    }
}
