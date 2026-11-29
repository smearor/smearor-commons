//! [`RestSteps`] — the settle-step threshold newtype.

use serde::Deserialize;
use serde::Serialize;

/// Steps a `Dynamic` body must stay under the rest thresholds before
/// `resting` is set and its id lands in [`crate::World::rested`] — the
/// debounce against flicker settles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct RestSteps(pub u32);

impl RestSteps {
    /// Creates a rest-step threshold.
    pub const fn new(steps: u32) -> Self {
        Self(steps)
    }

    /// The numeric count.
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}
