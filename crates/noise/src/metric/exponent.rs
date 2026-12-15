//! `Exponent` - the `p` of a [`crate::Metric::Minkowski`] distance.

use serde::Deserialize;
use serde::Serialize;

/// The exponent `p` of a Minkowski distance `(|dx|^p + |dy|^p)^(1/p)`.
///
/// `p = 1` is manhattan, `p = 2` euclidean, `p → ∞` chebyshev - the
/// variant interpolates the whole family. `p >= 1` yields a true
/// metric; below `1` the triangle inequality fails, but the star-like
/// look stays usable. The wrapper prevents accidentally feeding a
/// frequency where an exponent belongs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Exponent(pub f64);

impl Default for Exponent {
    /// `p = 2` - the euclidean point of the family.
    fn default() -> Self {
        Self(2.0)
    }
}
