//! `HalfPlane` - one side of a line, the region clipping keeps.

use crate::Line;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;

/// A closed half-plane in unit `U`: the set of points on the
/// `normal` side of the boundary line through `origin` -
/// `signed_distance >= 0` means inside, `0` means on the boundary.
///
/// The Voronoi primitive: the bisector half-plane of two sites is
/// the set of points closer to one site than the other, and a
/// Voronoi cell is the intersection of its site's bisector
/// half-planes (see [`crate::VoronoiDiagram`]).
///
/// `Clone`/`Copy`/`PartialEq` are manual impls: the generic `U`
/// only tags the coordinate unit, so `HalfPlane<U>` must not
/// derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HalfPlane<U> {
    /// A point the boundary line runs through.
    pub origin: Vec2<U>,
    /// The inward-pointing unit normal - the kept side.
    pub normal: Vec2<U>,
}

impl<U> Clone for HalfPlane<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for HalfPlane<U> {}

impl<U> PartialEq for HalfPlane<U> {
    fn eq(&self, other: &Self) -> bool {
        self.origin == other.origin && self.normal == other.normal
    }
}

impl<U: Copy> HalfPlane<U> {
    /// A half-plane through `origin` keeping the side `normal`
    /// points to; the normal is normalized so
    /// [`Self::signed_distance`] is a real distance.
    pub fn new(origin: Vec2<U>, normal: Vec2<U>) -> Self {
        Self {
            origin,
            normal: normal.normalized(),
        }
    }

    /// The half-plane of points closer to `nearer` than to
    /// `farther` - bounded by the perpendicular bisector of the
    /// two sites. `None` for (near-)coincident sites.
    pub fn bisector(nearer: &Vec2<U>, farther: &Vec2<U>) -> Option<Self> {
        let direction = *farther - *nearer;
        if direction.magnitude_f64() < 1e-9 {
            return None;
        }
        Some(Self::new(*nearer + direction * 0.5, -direction))
    }

    /// The signed distance from `point` to the boundary line -
    /// positive inside (on the `normal` side), negative outside,
    /// zero on the boundary.
    pub fn signed_distance(&self, point: &Vec2<U>) -> f64 {
        (*point - self.origin).dot::<f64>(&self.normal)
    }

    /// Whether `point` lies in the half-plane - boundary inclusive.
    pub fn contains(&self, point: &Vec2<U>) -> bool {
        self.signed_distance(point) >= 0.0
    }

    /// The boundary as a parametric [`Line`].
    pub fn boundary(&self) -> Line<U> {
        Line::new(self.origin, self.normal.perpendicular())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Millimeters;

    #[test]
    fn bisector_keeps_the_nearer_side() {
        let a = Vec2::<Millimeters>::new(0.0, 0.0);
        let b = Vec2::<Millimeters>::new(10.0, 0.0);
        let half = HalfPlane::bisector(&a, &b).unwrap_or_else(|| panic!("distinct sites"));
        assert!(half.contains(&a));
        assert!(half.contains(&Vec2::new(4.9, 0.0)));
        assert!(!half.contains(&b));
        assert_eq!(half.signed_distance(&Vec2::new(5.0, 7.0)), 0.0, "the boundary is the midline");
    }

    #[test]
    fn bisector_rejects_coincident_sites() {
        let a = Vec2::<Millimeters>::new(3.0, 3.0);
        assert_eq!(HalfPlane::bisector(&a, &a), None);
    }

    #[test]
    fn signed_distance_scales_like_a_distance() {
        let half = HalfPlane::new(Vec2::<()>::new(0.0, 0.0), Vec2::<()>::new(1.0, 0.0));
        assert_eq!(half.signed_distance(&Vec2::new(4.0, 9.0)), 4.0);
        assert_eq!(half.signed_distance(&Vec2::new(-2.0, 0.0)), -2.0);
    }

    #[test]
    fn boundary_line_is_perpendicular_to_the_normal() {
        let half = HalfPlane::bisector(&Vec2::<Millimeters>::new(0.0, 0.0), &Vec2::<Millimeters>::new(4.0, 4.0)).unwrap();
        let line = half.boundary();
        assert_eq!(line.direction.dot::<f64>(&half.normal), 0.0);
        assert_eq!(half.signed_distance(&line.origin), 0.0);
    }
}
