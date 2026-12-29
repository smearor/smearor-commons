//! `Turn` - a discrete rotation family: the snapped orientations of
//! a regular step raster on the circle.

use crate::RotationDirection;
use crate::RotationRad;
use std::fmt::Debug;

/// A discrete rotation family - positions evenly spaced around the
/// circle, listed by [`ALL`](Self::ALL) in clockwise order starting
/// at the identity turn. `QuarterTurn` snaps displays and boards,
/// `SixthTurn` regular hexagons, `EighthTurn` octagonal layouts.
///
/// All behavior derives from the position list: stepping walks
/// `ALL` cyclically, [`snap_zone`](Self::snap_zone) divides the
/// circle into half-step zones and [`inverse`](Self::inverse)
/// mirrors a position around `Deg0` - a turn family carries no
/// hand-written match for these.
pub trait Turn: Copy + PartialEq + Debug + Default + 'static {
    /// The family's positions in clockwise order, starting at the
    /// identity turn (`Deg0`) - evenly spaced, so position `i` sits
    /// at `i * 360° / ALL.len()`.
    const ALL: &'static [Self];

    /// The position's index in [`ALL`](Self::ALL) - `0` for a value
    /// outside the list (never for a real enum member).
    fn index(self) -> usize {
        Self::ALL.iter().position(|turn| *turn == self).unwrap_or(0)
    }

    /// The angular step between adjacent positions -
    /// `360° / ALL.len()`.
    fn step_angle() -> RotationRad {
        RotationRad::from_degrees(360.0 / Self::ALL.len() as f64)
    }

    /// The position's angle in degrees - `index * step`.
    fn degrees(self) -> f64 {
        self.index() as f64 * Self::step_angle().to_degrees()
    }

    /// The equivalent continuous [`RotationRad`].
    fn to_rotation_rad(self) -> RotationRad {
        RotationRad::from_degrees(self.degrees())
    }

    /// The turn one step clockwise from `self` - wraps at `ALL`'s
    /// end.
    fn clockwise(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// The turn one step counter-clockwise from `self` - wraps at
    /// `ALL`'s start.
    fn counter_clockwise(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// The turn undoing this one - the position mirrored around
    /// `Deg0`; `Deg0` and the half turn are their own inverses, the
    /// other positions swap in pairs.
    fn inverse(self) -> Self {
        Self::ALL[(Self::ALL.len() - self.index()) % Self::ALL.len()]
    }

    /// The turn whose snap zone contains `rotation`.
    ///
    /// Snap gestures divide the circle into zones reaching half a
    /// step to either side of each position's angle; the
    /// wrap-around range past the last zone boundary stays engaged
    /// with the final turn rather than wrapping to `Deg0`
    /// (`315°..360°` belongs to `Deg270` of `QuarterTurn`).
    fn snap_zone(rotation: RotationRad) -> Self {
        let index = (rotation.normalized().as_f64() / Self::step_angle().as_f64()).round() as usize;
        Self::ALL[index.min(Self::ALL.len() - 1)]
    }

    /// The turn a snap gesture starting at `rotation` settles on
    /// when dragged further in `direction`: one step from the turn
    /// whose [`snap_zone`](Self::snap_zone) contains `rotation`.
    fn snap_target(rotation: RotationRad, direction: RotationDirection) -> Self {
        direction.step(Self::snap_zone(rotation))
    }
}
