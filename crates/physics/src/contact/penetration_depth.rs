//! [`PenetrationDepth`] — the overlap-depth newtype of a contact.

use serde::Deserialize;
use serde::Serialize;

/// Penetration depth of a contact in units `U` — how far the two
/// shapes overlap along the contact normal. Compared against
/// [`crate::Slop`] during positional correction; positive by
/// construction (a miss produces no contact at all).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct PenetrationDepth(pub f64);

impl PenetrationDepth {
    /// Creates a penetration depth.
    pub const fn new(depth: f64) -> Self {
        Self(depth)
    }

    /// The numeric depth in units `U`.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
