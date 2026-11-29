//! [`BaumgarteFactor`] — the positional-correction factor newtype.

use serde::Deserialize;
use serde::Serialize;

/// Baumgarte correction factor `β` in `0..=1` — the fraction of
/// penetration depth resolved per step during positional correction.
/// `≈ 0.2` corrects smoothly without introducing energy.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct BaumgarteFactor(pub f64);

impl BaumgarteFactor {
    /// Creates a Baumgarte factor.
    pub const fn new(beta: f64) -> Self {
        Self(beta)
    }

    /// The numeric factor.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}
