//! The [`FillBezier`] draw spec.

use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Vec2;

/// A filled bezier outline's draw specification: geometry, color
/// and alpha. The outline starts at `start`, chains `segments` and
/// closes implicitly — the fill covers the even-odd interior,
/// matching [`FillPolygon`](crate::FillPolygon) semantics.
#[derive(Debug, Clone, PartialEq)]
pub struct FillBezier {
    /// Outline start point - the path closes back to it.
    pub start: Vec2<Pixels>,
    /// Chained curve segments - each segment's points are its
    /// control points ending with the segment's end point: 1 point
    /// is a line, 2 a quadratic, 3 a cubic, more generalize like
    /// [`StrokeBezier`](crate::StrokeBezier)'s de Casteljau curve.
    pub segments: Vec<Vec<Vec2<Pixels>>>,
    /// Fill color.
    pub color: Color<f64>,
    /// Alpha composited on top of the color's own alpha channel.
    pub alpha: Alpha,
}

impl FillBezier {
    /// Creates a filled bezier outline spec.
    pub fn new(start: Vec2<Pixels>, segments: Vec<Vec<Vec2<Pixels>>>, color: impl Into<Color<f64>>, alpha: impl Into<Alpha>) -> Self {
        Self {
            start,
            segments,
            color: color.into(),
            alpha: alpha.into(),
        }
    }

    /// The outline as a [`Polygon`] - each segment flattens to
    /// `subdivisions` vertices via de Casteljau interpolation over
    /// the previous end point plus the segment's points; returns an
    /// empty polygon when `segments` is empty.
    pub fn flatten(&self, subdivisions: usize) -> Polygon<Pixels> {
        let steps = subdivisions.max(1);
        let mut points = Vec::with_capacity(self.segments.len() * steps + 1);
        let mut from = self.start;
        points.push(from);
        for segment in &self.segments {
            let mut controls = Vec::with_capacity(segment.len() + 1);
            controls.push(from);
            controls.extend_from_slice(segment);
            for i in 1..=steps {
                points.push(point_at(&controls, i as f64 / steps as f64));
            }
            if let Some(&end) = segment.last() {
                from = end;
            }
        }
        Polygon::new(points)
    }
}

/// The point on the de Casteljau curve through `points` at `t` -
/// the same evaluation [`StrokeBezier`](crate::StrokeBezier) uses.
fn point_at(points: &[Vec2<Pixels>], t: f64) -> Vec2<Pixels> {
    let mut level = points.to_vec();
    if level.is_empty() {
        return Vec2::ZERO;
    }
    while level.len() > 1 {
        level = level.windows(2).map(|pair| pair[0] + (pair[1] - pair[0]) * t).collect();
    }
    level[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_chains_segments_into_a_closed_ring() {
        let spec = FillBezier::new(
            Vec2::new(0.0, 0.0),
            vec![
                vec![Vec2::new(10.0, 0.0)],
                vec![Vec2::new(10.0, 5.0), Vec2::new(10.0, 10.0)],
                vec![Vec2::new(5.0, 15.0), Vec2::new(0.0, 15.0), Vec2::new(0.0, 10.0)],
            ],
            Color::<f64>::BLACK,
            Alpha::OPAQUE,
        );
        let polygon = spec.flatten(4);
        assert_eq!(polygon.0.len(), 3 * 4 + 1);
        assert_eq!(polygon.0[0], spec.start);
        assert_eq!(polygon.0[4], Vec2::new(10.0, 0.0));
        assert_eq!(polygon.0[8], Vec2::new(10.0, 10.0));
        assert_eq!(polygon.0[12], Vec2::new(0.0, 10.0));
    }

    #[test]
    fn point_at_evaluates_the_cubic() {
        let points = [Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0)];
        let mid = point_at(&points, 0.5);
        assert!((mid.x - 0.5).abs() < 1e-9);
        assert!((mid.y - 0.75).abs() < 1e-9);
    }
}
