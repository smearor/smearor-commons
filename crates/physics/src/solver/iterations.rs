//! [`Iterations`] — the sequential-impulse iteration count newtype.

use serde::Deserialize;
use serde::Serialize;

/// Sequential-impulse iterations per [`crate::World::step`] — how
/// often the velocity pass runs over the contact set. `≈ 8` covers
/// board collisions; more improves convergence at linear cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Iterations(pub u32);

impl Iterations {
    /// Creates an iteration count.
    pub const fn new(iterations: u32) -> Self {
        Self(iterations)
    }

    /// The numeric count.
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}
