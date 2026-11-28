//! The [`Checkbox`] spec — a togglable box with an animatable check
//! mark.

use crate::ops::ControlState;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A toggle box: `checked` drives the check mark's alpha so a
/// `TimedAnimation` can blend between states frame-wise — there is no
/// boolean field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checkbox {
    /// Bounding box of the square box.
    pub bounds: Rect<Pixels>,
    /// Check visibility — unclamped, backends clamp to `0..=1`.
    pub checked: Fraction,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — box, border and check derive
    /// from it.
    pub accent: Color<f64>,
    /// Optional check-mark color override; `None` uses the
    /// state-derived ink.
    pub ink: Option<Color<f64>>,
}

impl Checkbox {
    /// Creates a checkbox over `bounds`.
    pub fn new(bounds: Rect<Pixels>, checked: Fraction, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            checked,
            state,
            accent,
            ink: None,
        }
    }

    /// Overrides the check-mark color instead of the derived ink.
    pub fn with_ink(mut self, color: Color<f64>) -> Self {
        self.ink = Some(color);
        self
    }

    /// The check mark as a three-point polyline inset into the box —
    /// render geometry and the single source of truth for its shape.
    pub fn check_mark(&self) -> Polyline<Pixels> {
        let (min, size) = (self.bounds.min, self.bounds.size);
        Polyline::new(vec![
            min + Vec2::<Pixels>::new(size.x * 0.22, size.y * 0.55),
            min + Vec2::<Pixels>::new(size.x * 0.44, size.y * 0.74),
            min + Vec2::<Pixels>::new(size.x * 0.80, size.y * 0.28),
        ])
    }

    /// Whether `point` lies inside the box.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_mark_stays_inside_bounds() {
        let checkbox = Checkbox::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(24.0, 24.0)),
            Fraction::ONE,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        );
        for point in checkbox.check_mark().points() {
            assert!(checkbox.bounds.contains(point), "{point:?} outside box");
        }
    }

    #[test]
    fn hit_respects_bounds() {
        let checkbox = Checkbox::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(24.0, 24.0)),
            Fraction::ONE,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        );
        assert!(checkbox.hit(Vec2::<Pixels>::new(20.0, 20.0)));
        assert!(!checkbox.hit(Vec2::<Pixels>::new(40.0, 20.0)));
    }
}
