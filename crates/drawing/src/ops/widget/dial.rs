//! The [`Dial`] spec — a value knob sweeping an angular range.

use crate::ops::ControlState;
use smearor_commons_color::Color;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A rotary value control: `value` sweeps along `arc` — e.g. a
/// `270°` arc starting at `-225°` gives the classic potentiometer
/// throw (dead zone at the bottom). Angles follow the same
/// y-down-clockwise convention as [`StrokeArc`](crate::ops::StrokeArc).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    /// Knob face geometry — the rim the arc ring sits on.
    pub circle: Circle<Pixels>,
    /// Angular range the value sweeps (`start` = value `0`).
    pub arc: Arc,
    /// Fill fraction — unclamped, backends clamp to `[0, 1]`.
    pub value: Fraction,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — value arc and tick.
    pub accent: Color<f64>,
    /// Unfilled arc color.
    pub track: Color<f64>,
    /// Ring stroke width in pixels.
    pub line_width: Pixels<f32>,
}

impl Dial {
    /// Creates a dial.
    pub fn new(circle: Circle<Pixels>, arc: Arc, value: Fraction, state: ControlState, accent: Color<f64>, track: Color<f64>, line_width: Pixels<f32>) -> Self {
        Self {
            circle,
            arc,
            value,
            state,
            accent,
            track,
            line_width,
        }
    }

    /// The direction `value` points at — `arc.start` plus
    /// `value * arc.width`.
    pub fn angle_for(&self, value: Fraction) -> RotationRad {
        self.arc.start + RotationRad::new(self.arc.width.as_f64() * value.clamped().as_f64())
    }

    /// The value a pointer direction maps to — the inverse of
    /// [`angle_for`](Self::angle_for), clamped to `[0, 1]`.
    /// `point` is in surface coordinates; its direction around the
    /// dial center decides.
    pub fn value_at(&self, point: Vec2<Pixels>) -> Fraction {
        let direction = RotationRad::new((point.y - self.circle.center.y).atan2(point.x - self.circle.center.x));
        let fraction = (direction - self.arc.start).normalized().as_f64() / self.arc.width.as_f64().max(f64::EPSILON);
        Fraction::new(fraction.clamp(0.0, 1.0))
    }

    /// Whether `point` lies inside the knob face.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.circle.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn dial() -> Dial {
        Dial::new(
            Circle::new(Vec2::<Pixels>::new(50.0, 50.0), 40.0),
            Arc::new(RotationRad::new(-FRAC_PI_2), RotationRad::new(std::f64::consts::PI)),
            Fraction::HALF,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
            Pixels::new(4.0),
        )
    }

    #[test]
    fn angle_for_maps_value_onto_arc() {
        let dial = dial();
        assert_eq!(dial.angle_for(Fraction::ZERO), RotationRad::new(-FRAC_PI_2));
        assert_eq!(dial.angle_for(Fraction::ONE), RotationRad::new(FRAC_PI_2));
    }

    #[test]
    fn value_at_inverts_angle_for() {
        let dial = dial();
        for value in [0.0, 0.25, 0.5, 1.0] {
            let angle = dial.angle_for(Fraction::new(value));
            let point = Vec2::<Pixels>::new(50.0 + 30.0 * angle.as_f64().cos(), 50.0 + 30.0 * angle.as_f64().sin());
            let roundtrip = dial.value_at(point);
            assert!((roundtrip.as_f64() - value).abs() < 1e-9, "value {value} round-tripped to {}", roundtrip.as_f64());
        }
    }

    #[test]
    fn hit_respects_circle() {
        let dial = dial();
        assert!(dial.hit(Vec2::<Pixels>::new(50.0, 50.0)));
        assert!(dial.hit(Vec2::<Pixels>::new(85.0, 50.0)));
        assert!(!dial.hit(Vec2::<Pixels>::new(95.0, 50.0)));
    }
}
