//! An ordered Bézier control polygon — see [`ControlPolygon`].

use crate::Polyline;
use crate::Vec2;

use std::ops::Deref;

/// The ordered control points of a Bézier curve: the first and last
/// point interpolate the curve (it starts and ends on them), the
/// interior points shape it from outside. The point order defines
/// the curve — the same points in another order draw another one.
///
/// Sibling of [`crate::Polygon`]/[`Polyline`] with a different
/// meaning: unlike a `Polygon` the chain is open and is not the
/// boundary, and unlike a `Polyline` the points are not the traced
/// path — they are the control cage the curve stays inside. Derefs
/// to the `[Vec2]` slice so every `&[Vec2]` geometry helper keeps
/// working.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ControlPolygon<U>(pub Vec<Vec2<U>>);

impl<U> ControlPolygon<U> {
    /// A control polygon from its points.
    pub fn new(points: Vec<Vec2<U>>) -> Self {
        Self(points)
    }

    /// The control polygon's points.
    pub fn points(&self) -> &[Vec2<U>] {
        &self.0
    }
}

impl<U: Copy> ControlPolygon<U> {
    /// The point on the curve at `t` in `[0, 1]` — de Casteljau
    /// reduction: the control polygon lerps down level by level
    /// (`level[i] = level[i] + (level[i+1] - level[i])·t`) until one
    /// point remains. An empty polygon yields `Vec2::ZERO`.
    pub fn point_at(&self, t: f64) -> Vec2<U> {
        let mut level = self.0.clone();
        if level.is_empty() {
            return Vec2::ZERO;
        }
        while level.len() > 1 {
            level = level.windows(2).map(|pair| pair[0] + (pair[1] - pair[0]) * t).collect();
        }
        level[0]
    }

    /// The curve flattened to a `subdivisions`-segment [`Polyline`] —
    /// `subdivisions + 1` sampled points (a `0` subdivision count
    /// still yields the two endpoints).
    pub fn flatten(&self, subdivisions: usize) -> Polyline<U> {
        let steps = subdivisions.max(1);
        (0..=steps).map(|i| self.point_at(i as f64 / steps as f64)).collect()
    }
}

impl<'a, U> IntoIterator for &'a ControlPolygon<U> {
    type Item = &'a Vec2<U>;
    type IntoIter = std::slice::Iter<'a, Vec2<U>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<U> Deref for ControlPolygon<U> {
    type Target = [Vec2<U>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<U> FromIterator<Vec2<U>> for ControlPolygon<U> {
    fn from_iter<I: IntoIterator<Item = Vec2<U>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<U> From<Vec<Vec2<U>>> for ControlPolygon<U> {
    fn from(points: Vec<Vec2<U>>) -> Self {
        Self(points)
    }
}

impl<U> From<ControlPolygon<U>> for Vec<Vec2<U>> {
    fn from(polygon: ControlPolygon<U>) -> Self {
        polygon.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f64, y: f64) -> Vec2<()> {
        Vec2::new(x, y)
    }

    #[test]
    fn endpoints_interpolate() {
        let curve = ControlPolygon::new(vec![pt(0.0, 0.0), pt(4.0, 8.0), pt(8.0, 0.0)]);
        assert_eq!(curve.point_at(0.0), pt(0.0, 0.0));
        assert_eq!(curve.point_at(1.0), pt(8.0, 0.0));
    }

    #[test]
    fn point_at_reduces_the_polygon() {
        let line = ControlPolygon::new(vec![pt(0.0, 0.0), pt(10.0, 0.0)]);
        assert_eq!(line.point_at(0.5), pt(5.0, 0.0));
        // Quadratic midpoint: 0.25·a + 0.5·b + 0.25·c.
        let quadratic = ControlPolygon::new(vec![pt(0.0, 0.0), pt(4.0, 8.0), pt(8.0, 0.0)]);
        assert_eq!(quadratic.point_at(0.5), pt(4.0, 4.0));
        // Cubic midpoint: 0.125·a + 0.375·b + 0.375·c + 0.125·d.
        let cubic = ControlPolygon::new(vec![pt(0.0, 0.0), pt(0.0, 1.0), pt(1.0, 1.0), pt(1.0, 0.0)]);
        assert_eq!(cubic.point_at(0.5), pt(0.5, 0.75));
    }

    #[test]
    fn flatten_samples_subdivisions_plus_one_points() {
        let curve = ControlPolygon::new(vec![pt(0.0, 0.0), pt(4.0, 8.0), pt(8.0, 0.0)]);
        let flat = curve.flatten(4);
        assert_eq!(flat.points().len(), 5);
        assert_eq!(flat.points().first(), Some(&pt(0.0, 0.0)));
        assert_eq!(flat.points().last(), Some(&pt(8.0, 0.0)));
    }
}
