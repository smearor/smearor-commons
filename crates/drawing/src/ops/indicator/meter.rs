use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

use crate::ops::widget::Orientation;

/// A linear discrete bar — a VU-meter-style row or column of cells
/// lit up to `value`.
///
/// `value` lights `round(value·segments)` cells — like
/// [`SegmentGauge`](crate::SegmentGauge), the discrete feel wins over
/// a proportionally shortened last cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meter {
    /// Bounding box of all segments including gaps.
    pub bounds: Rect<Pixels>,
    /// Direction the cells run in.
    pub orientation: Orientation,
    /// The cell count.
    pub segments: usize,
    /// Pixel gap between cells.
    pub gap: Pixels<f32>,
    /// Fill fraction — unclamped, backends clamp to `0..=1`.
    pub value: Fraction,
    /// Lit cell color.
    pub color: Color<f64>,
    /// Unlit cell color drawn underneath.
    pub track: Color<f64>,
}

impl Meter {
    pub fn new(
        bounds: Rect<Pixels>,
        orientation: Orientation,
        segments: usize,
        gap: Pixels<f32>,
        value: Fraction,
        color: Color<f64>,
        track: Color<f64>,
    ) -> Self {
        Self {
            bounds,
            orientation,
            segments,
            gap,
            value,
            color,
            track,
        }
    }

    /// Lit cells at `value` — `round(value·segments)`, clamped to
    /// `0..=segments`.
    pub fn filled_segments(&self) -> usize {
        ((self.value.clamped().as_f64() * self.segments as f64).round() as usize).min(self.segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::segments::segment_rects;
    use smearor_commons_geometry::Vec2;

    fn meter(value: f64) -> Meter {
        Meter::new(
            Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(110.0, 10.0)),
            Orientation::Horizontal,
            10,
            Pixels::new(1.0),
            Fraction::new(value),
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn filled_segments_rounds_and_clamps() {
        assert_eq!(meter(0.0).filled_segments(), 0);
        assert_eq!(meter(0.5).filled_segments(), 5);
        assert_eq!(meter(1.0).filled_segments(), 10);
        assert_eq!(meter(1.5).filled_segments(), 10);
    }

    #[test]
    fn segment_rects_tiles_with_gaps() {
        let cells = segment_rects(meter(0.0).bounds, Orientation::Horizontal, 10, Pixels::new(1.0));
        assert_eq!(cells.len(), 10);
        assert!((cells[0].size.x - 10.1).abs() < 1e-9); // (110 - 9*1) / 10
        assert!((cells[1].min.x - 11.1).abs() < 1e-9); // offset = segment + gap
        assert!((cells[9].min.x + cells[9].size.x - 110.0).abs() < 1e-9);
    }

    #[test]
    fn segment_rects_empty_on_degenerate_input() {
        let bounds = Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(110.0, 10.0));
        assert!(segment_rects(bounds, Orientation::Horizontal, 0, Pixels::new(1.0)).is_empty());
        assert!(segment_rects(bounds, Orientation::Horizontal, 200, Pixels::new(1.0)).is_empty());
        let zero = Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(0.0, 10.0));
        assert!(segment_rects(zero, Orientation::Horizontal, 5, Pixels::new(1.0)).is_empty());
    }
}
