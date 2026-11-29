//! [`GenerationCounter`] — the generational counter of an arena slot.

use serde::Deserialize;
use serde::Serialize;

/// The generational counter of an arena slot — bumped whenever the
/// slot is freed, so stale [`crate::BodyId`]s keep failing lookups
/// instead of aliasing a reused slot. Wraps around at `u32::MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct GenerationCounter(u32);

impl GenerationCounter {
    /// The first generation of a fresh slot.
    pub const ZERO: Self = Self(0);

    /// The counter after this one — wraps at `u32::MAX`.
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }

    /// The numeric value.
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}

impl Default for GenerationCounter {
    fn default() -> Self {
        Self::ZERO
    }
}
