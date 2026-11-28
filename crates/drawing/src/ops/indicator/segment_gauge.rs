use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;

/// A [`Gauge`](crate::Gauge) variant rendering its value as discrete
/// lit segments on a ring band.
///
/// `value` fills `round(value·count)` consecutive segments starting
/// at [`Arc::start`] — the discrete feel is the point, so the last
/// lit segment is not shortened proportionally.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentGauge {
    /// The band the segments are cut from.
    pub annulus: Annulus<Pixels>,
    /// The angular interval partitioned into `count` segments.
    pub arc: Arc,
    /// The segment count partitioning `arc`.
    pub count: usize,
    /// The angular gap around every segment boundary.
    pub gap: RotationRad,
    /// Fill fraction — unclamped, backends clamp to `0..=1`.
    pub value: Fraction,
    /// Lit segment color.
    pub color: Color<f64>,
    /// Unlit band color drawn underneath.
    pub track: Color<f64>,
}

impl SegmentGauge {
    pub fn new(annulus: Annulus<Pixels>, arc: Arc, count: usize, gap: RotationRad, value: Fraction, color: Color<f64>, track: Color<f64>) -> Self {
        Self {
            annulus,
            arc,
            count,
            gap,
            value,
            color,
            track,
        }
    }

    /// Lit segments at `value` — `round(value·count)`, clamped to
    /// `0..=count`.
    pub fn filled_segments(&self) -> usize {
        ((self.value.clamped().as_f64() * self.count as f64).round() as usize).min(self.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Vec2;

    fn gauge(value: f64) -> SegmentGauge {
        SegmentGauge::new(
            Annulus::new(Vec2::<Pixels>::new(50.0, 50.0), 20.0, 40.0),
            Arc::FULL,
            12,
            RotationRad::new(0.05),
            Fraction::new(value),
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn filled_segments_rounds_and_clamps() {
        assert_eq!(gauge(0.0).filled_segments(), 0);
        assert_eq!(gauge(0.04).filled_segments(), 0); // rounds down
        assert_eq!(gauge(0.5).filled_segments(), 6);
        assert_eq!(gauge(1.0).filled_segments(), 12);
        assert_eq!(gauge(1.5).filled_segments(), 12); // clamps
        assert_eq!(gauge(-0.5).filled_segments(), 0);
    }
}
