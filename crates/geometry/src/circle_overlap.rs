//! `CircleOverlap` — the geometric facts of a circle-circle
//! intersection: direction, depth and deepest point of the lens.

use crate::Distance;
use crate::Vec2;

/// The overlap of two circles — produced by
/// [`Circle::overlap`](crate::Circle::overlap) when the disks share
/// interior points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircleOverlap<U = ()> {
    /// The unit direction from the first center toward the second —
    /// `(1, 0)` for concentric circles where no direction exists.
    pub normal: Vec2<U>,
    /// The overlap length along `normal` in unit `U`:
    /// `r1 + r2 − distance`.
    pub depth: Distance<U>,
    /// The midpoint of the overlap along `normal` — the deepest
    /// point of the lens between both surfaces.
    pub point: Vec2<U>,
}
