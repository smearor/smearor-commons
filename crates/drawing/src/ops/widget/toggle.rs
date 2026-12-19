//! The [`Toggle`] spec — a sliding knob on a pill track.

use crate::ops::ControlState;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// A two-state slide control: `position` is the animatable knob
/// placement — `0` fully left, `1` fully right. Interpolating
/// `position` animates the flip frame by frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Toggle {
    /// Bounding box of the pill track.
    pub bounds: Rect<Pixels>,
    /// Knob position — unclamped, backends clamp to `[0, 1]`.
    pub position: Fraction,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — knob fill and on-tint.
    pub accent: Color<f64>,
    /// Unfilled track color.
    pub track: Color<f64>,
}

impl Toggle {
    /// Creates a toggle.
    pub fn new(bounds: Rect<Pixels>, position: Fraction, state: ControlState, accent: Color<f64>, track: Color<f64>) -> Self {
        Self {
            bounds,
            position,
            state,
            accent,
            track,
        }
    }

    /// The knob radius - half the track height minus a small inset.
    pub fn knob_radius(&self) -> Pixels<f64> {
        Pixels::new((self.bounds.height() / 2.0 - 2.0).max(1.0))
    }

    /// Center of the knob at `position` — the render position and the
    /// drag handle for hit-testing, one source of truth.
    pub fn knob_center(&self) -> Vec2<Pixels> {
        let track = self.bounds.inset_xy(self.knob_radius(), Pixels::ZERO);
        Segment::new(track.mid_left(), track.mid_right()).point_at(self.position.clamped())
    }

    /// Whether `point` lies inside the track.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toggle() -> Toggle {
        Toggle::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(60.0, 24.0)),
            Fraction::HALF,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn knob_center_travels_full_track() {
        let left = Toggle {
            position: Fraction::ZERO,
            ..toggle()
        }
        .knob_center();
        let right = Toggle {
            position: Fraction::ONE,
            ..toggle()
        }
        .knob_center();
        let radius = toggle().knob_radius().as_f64();
        assert!((left.x - (10.0 + radius)).abs() < 1e-9);
        assert!((right.x - (70.0 - radius)).abs() < 1e-9);
        assert_eq!(left.y, right.y);
    }

    #[test]
    fn knob_center_at_half_is_midway() {
        let center = toggle().knob_center();
        assert!((center.x - 40.0).abs() < 1e-9);
    }
}
