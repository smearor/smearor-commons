//! The [`Stepper`] spec — `− value +` composite control.

use crate::ops::ControlState;
use crate::ops::Orientation;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A `− value +` stepper: two square sub-buttons flanking the value
/// readout. `orientation` picks the reading order — horizontal reads
/// `[-] [value] [+]`, vertical reads `[+] [value] [-]` top to
/// bottom. The buttons live inside `bounds` — `minus_bounds` /
/// `plus_bounds` / `label_bounds` are the single geometry source for
/// both rendering and hit-testing.
#[derive(Debug, Clone, Copy)]
pub struct Stepper<'a> {
    /// Bounding box of the whole control.
    pub bounds: Rect<Pixels>,
    /// Reading order of the sub-buttons.
    pub orientation: Orientation,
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
            orientation: Orientation::default(),
            value,
            font: None,
            state,
            accent,
        }
    }

    /// Sets the reading order of the sub-buttons.
    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the glyph/value font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// The `−` sub-button — horizontal: a square of side
    /// `bounds.height()` at the left edge; vertical: a square of
    /// side `bounds.width()` at the bottom edge.
    pub fn minus_bounds(&self) -> Rect<Pixels> {
        match self.orientation {
            Orientation::Horizontal => Rect::new(self.bounds.min, Vec2::<Pixels>::new(self.bounds.height(), self.bounds.height())),
            Orientation::Vertical => {
                let y = self.bounds.min.y + self.bounds.height() - self.bounds.width();
                Rect::new(Vec2::<Pixels>::new(self.bounds.min.x, y), Vec2::<Pixels>::new(self.bounds.width(), self.bounds.width()))
            }
        }
    }

    /// The `+` sub-button — horizontal: a square of side
    /// `bounds.height()` at the right edge; vertical: a square of
    /// side `bounds.width()` at the top edge.
    pub fn plus_bounds(&self) -> Rect<Pixels> {
        match self.orientation {
            Orientation::Horizontal => {
                let x = self.bounds.min.x + self.bounds.width() - self.bounds.height();
                Rect::new(Vec2::<Pixels>::new(x, self.bounds.min.y), Vec2::<Pixels>::new(self.bounds.height(), self.bounds.height()))
            }
            Orientation::Vertical => Rect::new(self.bounds.min, Vec2::<Pixels>::new(self.bounds.width(), self.bounds.width())),
        }
    }

    /// The value readout area between the sub-buttons.
    pub fn label_bounds(&self) -> Rect<Pixels> {
        match self.orientation {
            Orientation::Horizontal => {
                let side = self.bounds.height();
                let width = (self.bounds.width() - 2.0 * side).max(0.0);
                Rect::new(
                    Vec2::<Pixels>::new(self.bounds.min.x + side, self.bounds.min.y),
                    Vec2::<Pixels>::new(width, self.bounds.height()),
                )
            }
            Orientation::Vertical => {
                let side = self.bounds.width();
                let height = (self.bounds.height() - 2.0 * side).max(0.0);
                Rect::new(
                    Vec2::<Pixels>::new(self.bounds.min.x, self.bounds.min.y + side),
                    Vec2::<Pixels>::new(self.bounds.width(), height),
                )
            }
        }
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
    fn vertical_sub_rects_tile_the_bounds() {
        let stepper = Stepper::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(30.0, 120.0)),
            3,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
        .with_orientation(Orientation::Vertical);
        let (plus, minus, label) = (stepper.plus_bounds(), stepper.minus_bounds(), stepper.label_bounds());
        assert_eq!(plus.size.y, 30.0);
        assert_eq!(plus.min.y, 10.0);
        assert_eq!(minus.min.y, 100.0);
        assert!((label.min.y - 40.0).abs() < 1e-9);
        assert!((label.size.y - 60.0).abs() < 1e-9);
        assert!((plus.size.y + label.size.y + minus.size.y - 120.0).abs() < 1e-9);
    }

    #[test]
    fn hits_route_to_the_right_button() {
        let stepper = stepper();
        assert!(stepper.minus_hit(Vec2::<Pixels>::new(20.0, 25.0)));
        assert!(!stepper.minus_hit(Vec2::<Pixels>::new(70.0, 25.0)));
        assert!(stepper.plus_hit(Vec2::<Pixels>::new(110.0, 25.0)));
        assert!(!stepper.plus_hit(Vec2::<Pixels>::new(70.0, 25.0)));
    }

    #[test]
    fn vertical_hits_route_to_the_right_button() {
        let stepper = Stepper::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(30.0, 120.0)),
            3,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
        .with_orientation(Orientation::Vertical);
        assert!(stepper.plus_hit(Vec2::<Pixels>::new(25.0, 20.0)));
        assert!(stepper.minus_hit(Vec2::<Pixels>::new(25.0, 110.0)));
        assert!(!stepper.plus_hit(Vec2::<Pixels>::new(25.0, 70.0)));
        assert!(!stepper.minus_hit(Vec2::<Pixels>::new(25.0, 70.0)));
    }
}
