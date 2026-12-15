//! `Triangle` - the simplest closed polygon.

use crate::Barycentric;
use crate::Circle;
use crate::Line;
use crate::Polygon;
use crate::Rect;
use crate::Segment;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;

/// A triangle in unit `U`: three vertices `a`, `b`, `c` in ring
/// order - the primitive Delaunay triangulations, fans and
/// barycentric interpolation are built from.
///
/// `Clone`/`Copy`/`PartialEq` are manual impls like [`Polygon`]'s:
/// the generic `U` only tags the coordinate unit, so `Triangle<U>`
/// must not derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Triangle<U> {
    /// The first vertex.
    pub a: Vec2<U>,
    /// The second vertex.
    pub b: Vec2<U>,
    /// The third vertex.
    pub c: Vec2<U>,
}

impl<U> Clone for Triangle<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for Triangle<U> {}

impl<U> PartialEq for Triangle<U> {
    fn eq(&self, other: &Self) -> bool {
        self.a == other.a && self.b == other.b && self.c == other.c
    }
}

impl<U> Triangle<U> {
    /// A triangle from its three vertices.
    pub const fn new(a: Vec2<U>, b: Vec2<U>, c: Vec2<U>) -> Self {
        Self { a, b, c }
    }
}

impl<U: Copy> Triangle<U> {
    /// The vertex ring as an array - the form
    /// [`Barycentric::from_point`] takes.
    pub fn vertices(&self) -> [Vec2<U>; 3] {
        [self.a, self.b, self.c]
    }

    /// The three edge segments `a→b`, `b→c`, `c→a` - the last
    /// vertex connects back to the first like [`Polygon::segments`].
    pub fn segments(&self) -> impl Iterator<Item = Segment<U>> + '_ {
        let vertices = self.vertices();
        (0..3).map(move |i| Segment::new(vertices[i], vertices[(i + 1) % 3]))
    }

    /// The shoelace signed area (positive = counter-clockwise in
    /// the coordinate frame - the same convention as
    /// `Polygon::signed_area`). The caller picks the product type:
    /// `f64` for unit-free math or a unit type such as
    /// `SquareMillimeters`.
    pub fn signed_area<P: From<f64>>(&self) -> P {
        P::from((self.b - self.a).cross::<f64>(&(self.c - self.a)) / 2.0)
    }

    /// Whether the triangle is degenerate: its three vertices are
    /// (nearly) collinear, so it has no area and no circumcircle.
    pub fn is_degenerate(&self) -> bool {
        self.signed_area::<f64>().abs() <= f64::EPSILON
    }

    /// The triangle with reversed vertex order (`b`/`c` swapped) -
    /// flips the sign of [`Self::signed_area`].
    pub fn reversed(&self) -> Self {
        Self::new(self.a, self.c, self.b)
    }

    /// The vertex centroid (uniform average of `a`, `b`, `c`) - for
    /// triangles identical to the area centroid.
    pub fn centroid(&self) -> Vec2<U> {
        Vec2::new((self.a.x + self.b.x + self.c.x) / 3.0, (self.a.y + self.b.y + self.c.y) / 3.0)
    }

    /// The axis-aligned bounding box of the three vertices.
    pub fn bounding_box(&self) -> Rect<U> {
        let min = Vec2::new(self.a.x.min(self.b.x).min(self.c.x), self.a.y.min(self.b.y).min(self.c.y));
        let max = Vec2::new(self.a.x.max(self.b.x).max(self.c.x), self.a.y.max(self.b.y).max(self.c.y));
        min.rect(max - min)
    }

    /// The perimeter length `|a→b| + |b→c| + |c→a|` as a plain `f64`.
    pub fn perimeter(&self) -> f64 {
        self.a.distance_f64(&self.b) + self.b.distance_f64(&self.c) + self.c.distance_f64(&self.a)
    }

    /// The barycentric weights of `point` in this triangle, or
    /// `None` for a degenerate triangle - delegates to
    /// [`Barycentric::from_point`].
    pub fn barycentric(&self, point: &Vec2<U>) -> Option<Barycentric> {
        Barycentric::from_point(point, &self.vertices())
    }

    /// Whether `point` lies inside the triangle or on its edges -
    /// the barycentric all-weights-non-negative test (boundary
    /// inclusive, unlike [`Polygon::contains`]'s strict ray cast).
    pub fn contains(&self, point: &Vec2<U>) -> bool {
        self.barycentric(point).is_some_and(|weights| weights.is_inside())
    }

    /// The circumcenter - where the perpendicular bisectors of the
    /// edges meet, `None` for a degenerate triangle. This is also
    /// the Voronoi vertex the three sites `a`, `b`, `c` generate.
    pub fn circumcenter(&self) -> Option<Vec2<U>> {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        Line::new(self.a + ab * 0.5, ab.perpendicular()).intersect(&Line::new(self.a + ac * 0.5, ac.perpendicular()))
    }

    /// The circle through all three vertices - `None` for a
    /// degenerate triangle. The empty-circumcircle property is the
    /// defining test of a Delaunay triangle.
    pub fn circumcircle(&self) -> Option<Circle<U>> {
        self.circumcenter().map(|center| Circle::new(center, center.distance_f64(&self.a)))
    }

    /// The triangle as a three-vertex [`Polygon`] ring.
    pub fn to_polygon(&self) -> Polygon<U> {
        Polygon::new(self.vertices().to_vec())
    }
}

impl<U: Copy> From<Triangle<U>> for Polygon<U> {
    fn from(triangle: Triangle<U>) -> Self {
        triangle.to_polygon()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Millimeters;
    use crate::SquareMillimeters;

    /// A right triangle, counter-clockwise (positive signed area).
    fn triangle() -> Triangle<Millimeters> {
        Triangle::new(Vec2::new(0.0, 0.0), Vec2::new(6.0, 0.0), Vec2::new(0.0, 8.0))
    }

    #[test]
    fn signed_area_counts_ccw_positively() {
        assert_eq!(triangle().signed_area::<SquareMillimeters>(), SquareMillimeters::new(24.0));
        assert_eq!(triangle().reversed().signed_area::<f64>(), -24.0);
    }

    #[test]
    fn centroid_averages_the_vertices() {
        assert_eq!(triangle().centroid(), Vec2::new(2.0, 8.0 / 3.0));
    }

    #[test]
    fn segments_close_the_ring() {
        let segments: Vec<Segment<Millimeters>> = triangle().segments().collect();
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[2], Segment::new(Vec2::new(0.0, 8.0), Vec2::new(0.0, 0.0)));
    }

    #[test]
    fn contains_uses_barycentric_weights() {
        assert!(triangle().contains(&Vec2::new(1.0, 1.0)));
        assert!(triangle().contains(&Vec2::new(3.0, 4.0)), "on the hypotenuse counts as inside");
        assert!(!triangle().contains(&Vec2::new(4.0, 5.0)));
        assert!(!triangle().contains(&Vec2::new(-1.0, 0.5)));
    }

    #[test]
    fn barycentric_recovers_the_point() {
        let point = Vec2::new(1.0, 1.0);
        let weights = triangle().barycentric(&point).unwrap_or_else(|| panic!("non-degenerate"));
        assert_eq!(weights.point(&triangle().vertices()), point);
    }

    #[test]
    fn circumcircle_passes_through_all_vertices() {
        let circle = triangle().circumcircle().unwrap_or_else(|| panic!("a right triangle has a circumcircle"));
        for vertex in triangle().vertices() {
            assert!((center_distance(&circle, &vertex) - circle.radius).abs() < 1e-9);
        }
        // Right triangle: circumcenter is the hypotenuse midpoint.
        assert_eq!(circle.center, Vec2::new(3.0, 4.0));
    }

    #[test]
    fn degenerate_triangle_has_no_circumcircle() {
        let flat = Triangle::<Millimeters>::new(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0));
        assert!(flat.is_degenerate());
        assert_eq!(flat.circumcircle(), None);
        assert_eq!(flat.barycentric(&Vec2::new(0.5, 0.0)), None);
    }

    #[test]
    fn bounding_box_and_perimeter_match_the_vertices() {
        assert_eq!(triangle().bounding_box(), Vec2::new(0.0, 0.0).rect(Vec2::new(6.0, 8.0)));
        assert_eq!(triangle().perimeter(), 6.0 + 8.0 + 10.0);
    }

    #[test]
    fn polygon_conversion_keeps_the_ring() {
        let polygon: Polygon<Millimeters> = triangle().into();
        assert_eq!(polygon.len(), 3);
        assert!(polygon.contains(&Vec2::new(1.0, 1.0)));
    }

    fn center_distance(circle: &Circle<Millimeters>, point: &Vec2<Millimeters>) -> f64 {
        circle.center.distance_f64(point)
    }
}
