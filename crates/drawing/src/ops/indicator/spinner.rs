use smearor_commons_color::Color;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;

/// An indeterminate arc sweeping a ring — the consumer drives
/// `angle` forward each frame (typically off a
/// [`TimedAnimation`](smearor_commons_timed_animation::TimedAnimation)
/// clock), the spec carries the current rotation snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spinner {
    /// The ring the arc rides on.
    pub circle: Circle<Pixels>,
    /// The arc's leading angle at this frame.
    pub angle: RotationRad,
    /// Arc length as a fraction of the turn — `Fraction::FULL`
    /// renders a full ring.
    pub head: Fraction,
    /// Arc color.
    pub color: Color<f64>,
    /// Optional full-ring track behind the arc, drawn in
    /// [`Arc::FULL`].
    pub track: Option<Color<f64>>,
    /// Arc stroke width.
    pub line_width: Pixels<f32>,
}

impl Spinner {
    pub fn new(circle: Circle<Pixels>, angle: RotationRad, head: Fraction, color: Color<f64>, line_width: Pixels<f32>) -> Self {
        Self {
            circle,
            angle,
            head,
            color,
            track: None,
            line_width,
        }
    }

    /// Draws a faint full-ring track the arc rides on.
    pub fn with_track(mut self, color: Color<f64>) -> Self {
        self.track = Some(color);
        self
    }

    /// The rendered arc — `head` fraction of the turn starting at `angle`.
    pub fn arc(&self) -> Arc {
        Arc::new(self.angle, RotationRad::new(self.head.clamped().as_f64() * std::f64::consts::TAU))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Vec2;
    use std::f64::consts::TAU;

    #[test]
    fn arc_spans_head_fraction_of_turn() {
        let spinner = Spinner::new(
            Circle::new(Vec2::<Pixels>::new(10.0, 10.0), 5.0),
            RotationRad::new(1.0),
            Fraction::new(0.25),
            Color::<f64>::new(1.0, 1.0, 1.0),
            Pixels::new(2.0),
        );
        let arc = spinner.arc();
        assert_eq!(arc.start, RotationRad::new(1.0));
        assert!((arc.width.as_f64() - TAU * 0.25).abs() < 1e-9);
    }

    #[test]
    fn head_clamps_to_full_turn() {
        let spinner = Spinner::new(
            Circle::new(Vec2::<Pixels>::new(10.0, 10.0), 5.0),
            RotationRad::ZERO,
            Fraction::new(2.0),
            Color::<f64>::new(1.0, 1.0, 1.0),
            Pixels::new(2.0),
        );
        assert!((spinner.arc().width.as_f64() - TAU).abs() < 1e-9);
    }
}
