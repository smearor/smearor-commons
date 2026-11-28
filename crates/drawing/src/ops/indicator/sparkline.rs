//! The [`Sparkline`] spec — a word-sized trend line over a sample
//! series.

use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A compact trend line: `samples` mapped into `bounds`, drawn as a
/// `Polyline` stroke (plus an optional baseline-closed `Polygon`
/// fill underneath). Rendering shares [`Sparkline::points`] so the
/// stroke and the fill agree pixel-for-pixel.
///
/// The value range auto-derives from `samples` unless `with_range`
/// pins it — a flat series centers on the midline rather than
/// collapsing to a degenerate band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sparkline<'a> {
    /// Bounding box the curve is stretched into.
    pub bounds: Rect<Pixels>,
    /// The series; fewer than two points render nothing.
    pub samples: &'a [f64],
    /// Curve color.
    pub color: Color<f64>,
    /// Stroke width in pixels.
    pub line_width: Pixels<f32>,
    /// Explicit `(min, max)` value range overriding auto-derivation.
    pub range: Option<(f64, f64)>,
    /// Optional area fill color under the curve.
    pub fill: Option<Color<f64>>,
}

impl<'a> Sparkline<'a> {
    /// Creates a sparkline over `bounds`.
    pub fn new(bounds: Rect<Pixels>, samples: &'a [f64], color: Color<f64>, line_width: Pixels<f32>) -> Self {
        Self {
            bounds,
            samples,
            color,
            line_width,
            range: None,
            fill: None,
        }
    }

    /// Pins the value range to `(min, max)` instead of deriving it
    /// from `samples`.
    pub fn with_range(mut self, min: f64, max: f64) -> Self {
        self.range = Some((min, max));
        self
    }

    /// Fills the area under the curve down to the baseline.
    pub fn with_fill(mut self, color: Color<f64>) -> Self {
        self.fill = Some(color);
        self
    }

    /// The effective `(min, max)` — `range` if pinned, else derived
    /// from `samples`. A flat or inverted range widens to a unit
    /// band around its center so the curve lands on the midline
    /// (flat guard, never a division by zero).
    pub fn effective_range(&self) -> (f64, f64) {
        let (mut min, mut max) = match self.range {
            Some(range) => range,
            None => (
                self.samples.iter().copied().fold(f64::INFINITY, f64::min),
                self.samples.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ),
        };
        if !min.is_finite() || !max.is_finite() {
            return (0.0, 1.0);
        }
        if (max - min).abs() < f64::EPSILON {
            let center = (min + max) / 2.0;
            (min, max) = (center - 0.5, center + 0.5);
        }
        (min, max)
    }

    /// The curve points mapped into `bounds` — `x` spread evenly,
    /// `y` inverted (higher samples sit higher). Fewer than two
    /// samples yield an empty vec.
    pub fn points(&self) -> Vec<Vec2<Pixels>> {
        let n = self.samples.len();
        if n < 2 || self.bounds.is_degenerate() {
            return Vec::new();
        }
        let (min, max) = self.effective_range();
        let span = max - min;
        self.samples
            .iter()
            .enumerate()
            .map(|(i, &sample)| {
                let t = (sample - min) / span;
                Vec2::<Pixels>::new(
                    self.bounds.min.x + self.bounds.width() * i as f64 / (n - 1) as f64,
                    self.bounds.min.y + self.bounds.height() * (1.0 - t),
                )
            })
            .collect()
    }

    /// The area polygon — `points` closed along the bottom edge.
    pub fn fill_polygon(&self) -> Polygon<Pixels> {
        let mut points = self.points();
        if points.is_empty() {
            return Polygon::new(points);
        }
        let bottom = self.bounds.max().y;
        points.push(Vec2::<Pixels>::new(points[points.len() - 1].x, bottom));
        points.push(Vec2::<Pixels>::new(points[0].x, bottom));
        Polygon::new(points)
    }

    /// The curve as a strokeable polyline.
    pub fn polyline(&self) -> Polyline<Pixels> {
        Polyline::new(self.points())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect<Pixels> {
        Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(100.0, 40.0))
    }

    #[test]
    fn points_map_min_to_bottom_max_to_top() {
        let samples = [1.0, 3.0, 2.0];
        let points = Sparkline::new(bounds(), &samples, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5)).points();
        assert_eq!(points.len(), 3);
        assert!((points[0].y - 40.0).abs() < 1e-9); // min → bottom
        assert!((points[1].y - 0.0).abs() < 1e-9); // max → top
        assert!((points[2].y - 20.0).abs() < 1e-9); // mid → middle
        assert!((points[1].x - 50.0).abs() < 1e-9);
    }

    #[test]
    fn flat_series_lands_on_midline() {
        let samples = [5.0, 5.0, 5.0];
        let points = Sparkline::new(bounds(), &samples, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5)).points();
        for point in &points {
            assert!((point.y - 20.0).abs() < 1e-9, "flat guard off midline: {point:?}");
        }
    }

    #[test]
    fn degenerate_inputs_render_nothing() {
        let sparkline = Sparkline::new(bounds(), &[1.0], Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5));
        assert!(sparkline.points().is_empty());
        let sparkline = Sparkline::new(bounds(), &[], Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5));
        assert!(sparkline.points().is_empty());
    }

    #[test]
    fn with_range_pins_the_mapping() {
        let samples = [0.0, 10.0];
        let sparkline = Sparkline::new(bounds(), &samples, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5)).with_range(-10.0, 10.0);
        let points = sparkline.points();
        assert!((points[0].y - 20.0).abs() < 1e-9); // 0 is mid of -10..10
        assert!((points[1].y - 0.0).abs() < 1e-9);
    }

    #[test]
    fn fill_polygon_closes_along_the_baseline() {
        let samples = [1.0, 2.0, 1.0];
        let sparkline = Sparkline::new(bounds(), &samples, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(1.5));
        let polygon = sparkline.fill_polygon();
        assert_eq!(polygon.len(), 5); // 3 curve + 2 baseline
        assert_eq!(polygon[3].y, 40.0);
        assert_eq!(polygon[4].y, 40.0);
    }
}
