//! The [`StemSide`] enum — which edge a callout's stem leaves
//! through.

/// The edge of a [`Callout`](crate::Callout)'s bounds the stem
/// polygon sprouts from — derived from the dominant axis delta
/// between the bounds center and the `tip` point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StemSide {
    /// Stem sprouts from the top edge (tip above the panel).
    Top,
    /// Stem sprouts from the bottom edge (tip below the panel).
    Bottom,
    /// Stem sprouts from the left edge (tip left of the panel).
    Left,
    /// Stem sprouts from the right edge (tip right of the panel).
    Right,
}
