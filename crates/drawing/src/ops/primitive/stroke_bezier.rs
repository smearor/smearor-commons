//! The [`StrokeBezier`] draw spec.

use crate::ops::Cap;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Vec2;

/// The segment count [`StrokeBezier::flatten`] subdivides the curve
/// into — picked so a typical widget-sized bezier deviates less than
/// a pixel from the flattened polyline.
pub const BEZIER_SUBDIVISIONS: usize = 32;

/// A bezier stroke's draw specification: the curve through `points`
/// evaluated by recursive de Casteljau interpolation — two points
/// give a line, three a quadratic, four a cubic, more generalize.
/// The default composition flattens to a [`StrokePolyline`]; backends
/// may override for native curve fidelity (cairo strokes quadratic
/// and cubic curves vector-exactly).
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeBezier {
    /// Control points of the curve — at least two, never empty.
    pub points: Vec<Vec2<Pixels>>,
    /// Stroke color.
    pub color: Color<f64>,
    /// Stroke width in pixels, centered on the curve.
    pub line_width: Pixels<f32>,
    /// End style of the open curve (`Cap::Butt` by default).
    pub cap: Cap,
    /// Alpha composited on top of the color's own alpha channel.
    pub alpha: Alpha,
}

impl StrokeBezier {
    /// Creates a bezier stroke spec from its control `points`.
    pub fn new(points: Vec<Vec2<Pixels>>, color: impl Into<Color<f64>>, line_width: Pixels<f32>, alpha: impl Into<Alpha>) -> Self {
        Self {
            points,
            color: color.into(),
            line_width,
            cap: Cap::default(),
            alpha: alpha.into(),
        }
    }

    /// Sets the end style of the open curve (`Cap::Round` for
    /// semicircle endings).
    pub fn with_cap(mut self, cap: Cap) -> Self {
        self.cap = cap;
        self
    }

    /// The point on the curve at parameter `t` in `[0, 1]` —
    /// recursive de Casteljau interpolation over `points`.
    pub fn point_at(&self, t: f64) -> Vec2<Pixels> {
        let mut level = self.points.clone();
        if level.is_empty() {
            return Vec2::ZERO;
        }
        while level.len() > 1 {
            level = level.windows(2).map(|pair| pair[0] + (pair[1] - pair[0]) * t).collect();
        }
        level[0]
    }

    /// The curve as a `subdivisions`-segment [`Polyline`] — the
    /// flattening the default composition (and the raster backend)
    /// strokes; returns an empty polyline for `points.len() < 2`.
    pub fn flatten(&self, subdivisions: usize) -> Polyline<Pixels> {
        let steps = subdivisions.max(1);
        Polyline::new((0..=steps).map(|i| self.point_at(i as f64 / steps as f64)).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_at_anchors_at_endpoints() {
        let bezier = StrokeBezier::new(
            vec![Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(1.0, 2.0), Vec2::<Pixels>::new(2.0, 0.0)],
            Color::<f64>::new(1.0, 1.0, 1.0),
            Pixels::new(1.0),
            1.0,
        );
        assert_eq!(bezier.point_at(0.0), Vec2::<Pixels>::new(0.0, 0.0));
        assert_eq!(bezier.point_at(1.0), Vec2::<Pixels>::new(2.0, 0.0));
    }

    #[test]
    fn quadratic_midpoint_follows_the_curve_not_the_chord() {
        let bezier = StrokeBezier::new(
            vec![Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(1.0, 2.0), Vec2::<Pixels>::new(2.0, 0.0)],
            Color::<f64>::new(1.0, 1.0, 1.0),
            Pixels::new(1.0),
            1.0,
        );
        // Quadratic midpoint: 0.25·a + 0.5·c + 0.25·b.
        assert_eq!(bezier.point_at(0.5), Vec2::<Pixels>::new(1.0, 1.0));
    }

    #[test]
    fn flatten_returns_subdivisions_plus_one_points() {
        let bezier = StrokeBezier::new(
            vec![Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(4.0, 4.0)],
            Color::<f64>::new(1.0, 1.0, 1.0),
            Pixels::new(1.0),
            1.0,
        );
        assert_eq!(bezier.flatten(8).points().len(), 9);
    }
}
