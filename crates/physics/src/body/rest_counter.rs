//! [`RestCounter`] — the settle-step counter of a body.

use crate::RestSteps;
use serde::Deserialize;
use serde::Serialize;

/// Counts consecutive steps a `Dynamic` body spent under the rest
/// thresholds — reaching [`crate::SolverConfig::rest_steps`] flips the
/// body to `resting`; a faster step or an impulse resets the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct RestCounter(u32);

impl RestCounter {
    /// A fresh counter — no settle steps seen.
    pub const ZERO: Self = Self(0);

    /// One more settled step — saturates at `u32::MAX`.
    pub fn increment(&mut self) {
        self.0 = self.0.saturating_add(1);
    }

    /// Back to zero — a fast step or an impulse broke the settle
    /// streak.
    pub fn reset(&mut self) {
        *self = Self::ZERO;
    }

    /// Whether the counter reached `steps` — the
    /// [`crate::SolverConfig::rest_steps`] threshold.
    pub const fn reached(self, steps: RestSteps) -> bool {
        self.0 >= steps.as_u32()
    }

    /// The numeric count.
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}

impl Default for RestCounter {
    fn default() -> Self {
        Self::ZERO
    }
}
