//! The [`Stepper`] spec — `− value +` composite control.

use crate::ops::ControlState;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A `− value +` stepper: two square sub-buttons flanking the value
/// readout. The buttons live inside `bounds` — `minus_bounds` /
/// `plus_bounds` / `label_bounds` are the single geometry source for
/// both rendering and hit-testing.
#[derive(Debug, Clone, Copy)]
pub struct Stepper<'a> {
    /// Bounding box of the whole control.
    pub bounds: Rect<Pixels>,
    /// The displayed value.
    pub value: i64,
    /// Font for `−`/`+` and the value; `None` falls back to the
    /// backend's built-in font.
    pub font: Option<&'a FontVec>,
    /// Interaction state driving the derived colors — the state
    /// applies to the whole control; which sub-button was pressed is
    /// consumer-side input handling via `minus_hit`/`plus_hit`.
    pub state: ControlState,
    /// The one mandatory color slot — chrome and ink derive from it.
    pub accent: Color<f64>,
}

impl<'a> Stepper<'a> {
    /// Creates a stepper over `bounds`.
    pub fn new(bounds: Rect<Pixels>, value: i64, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            value,
            font: None,
            state,
            accent,
        }
    }

    /// Sets the glyph/value font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// The `−` sub-button — a square of side `bounds.height()` at the
    /// left edge.
    pub fn minus_bounds(&self) -> Rect<Pixels> {
        Rect::new(self.bounds.min, Vec2::<Pixels>::new(self.bounds.height(), self.bounds.height()))
    }

    /// The `+` sub-button — a square of side `bounds.height()` at the
    /// right edge.
    pub fn plus_bounds(&self) -> Rect<Pixels> {
        let x = self.bounds.min.x + self.bounds.width() - self.bounds.height();
        Rect::new(Vec2::<Pixels>::new(x, self.bounds.min.y), Vec2::<Pixels>::new(self.bounds.height(), self.bounds.height()))
    }

    /// The value readout area between the sub-buttons.
    pub fn label_bounds(&self) -> Rect<Pixels> {
        let minus = self.minus_bounds();
        let width = (self.bounds.width() - 2.0 * self.bounds.height()).max(0.0);
        Rect::new(
            Vec2::<Pixels>::new(minus.min.x + self.bounds.height(), self.bounds.min.y),
            Vec2::<Pixels>::new(width, self.bounds.height()),
        )
    }

    /// Whether `point` hits the `−` button.
    pub fn minus_hit(&self, point: Vec2<Pixels>) -> bool {
        self.minus_bounds().contains(&point)
    }

    /// Whether `point` hits the `+` button.
    pub fn plus_hit(&self, point: Vec2<Pixels>) -> bool {
        self.plus_bounds().contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stepper() -> Stepper<'static> {
        Stepper::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(120.0, 30.0)),
            3,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
    }

    #[test]
    fn sub_rects_tile_the_bounds() {
        let stepper = stepper();
        let (minus, plus, label) = (stepper.minus_bounds(), stepper.plus_bounds(), stepper.label_bounds());
        assert_eq!(minus.size.x, 30.0);
        assert_eq!(plus.min.x, 100.0);
        assert!((label.min.x - 40.0).abs() < 1e-9);
        assert!((label.size.x - 60.0).abs() < 1e-9);
        assert!((minus.size.x + label.size.x + plus.size.x - 120.0).abs() < 1e-9);
    }

    #[test]
    fn hits_route_to_the_right_button() {
        let stepper = stepper();
        assert!(stepper.minus_hit(Vec2::<Pixels>::new(20.0, 25.0)));
        assert!(!stepper.minus_hit(Vec2::<Pixels>::new(70.0, 25.0)));
        assert!(stepper.plus_hit(Vec2::<Pixels>::new(110.0, 25.0)));
        assert!(!stepper.plus_hit(Vec2::<Pixels>::new(70.0, 25.0)));
    }
}
