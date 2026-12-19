//! The [`Slider`] spec — a value knob on a linear track.

use crate::ops::ControlState;
use crate::ops::Orientation;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// A linear value control: `value` maps to the knob position along
/// `orientation`. Interpolating `value` animates the drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slider {
    /// Bounding box of track plus knob travel.
    pub bounds: Rect<Pixels>,
    /// Reading direction of the track.
    pub orientation: Orientation,
    /// Fill fraction — unclamped, backends clamp to `[0, 1]`.
    pub value: Fraction,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — knob fill and value track.
    pub accent: Color<f64>,
    /// Unfilled track color.
    pub track: Color<f64>,
}

impl Slider {
    /// Creates a slider.
    pub fn new(bounds: Rect<Pixels>, orientation: Orientation, value: Fraction, state: ControlState, accent: Color<f64>, track: Color<f64>) -> Self {
        Self {
            bounds,
            orientation,
            value,
            state,
            accent,
            track,
        }
    }

    /// The knob radius - a quarter of the cross-axis extent.
    pub fn knob_radius(&self) -> Pixels<f64> {
        Pixels::new((self.cross_axis() / 4.0).max(2.0))
    }

    fn cross_axis(&self) -> f64 {
        match self.orientation {
            Orientation::Horizontal => self.bounds.height(),
            Orientation::Vertical => self.bounds.width(),
        }
    }

    /// The bounds shrunk by the knob radius along the travel axis -
    /// the rect the knob center can reach.
    fn track(&self) -> Rect<Pixels> {
        let radius = self.knob_radius();
        match self.orientation {
            Orientation::Horizontal => self.bounds.inset_xy(radius, Pixels::ZERO),
            Orientation::Vertical => self.bounds.inset_xy(Pixels::ZERO, radius),
        }
    }

    /// Center of the knob at `value` — render position and drag
    /// handle, one source of truth.
    pub fn knob_center(&self) -> Vec2<Pixels> {
        let track = self.track();
        match self.orientation {
            Orientation::Horizontal => Segment::new(track.mid_left(), track.mid_right()).point_at(self.value.clamped()),
            Orientation::Vertical => Segment::new(track.mid_top(), track.mid_bottom()).point_at(self.value.clamped()),
        }
    }

    /// The value a pointer at `point` maps to — the inverse of
    /// [`knob_center`](Self::knob_center), clamped to `[0, 1]`.
    pub fn fraction_at(&self, point: Vec2<Pixels>) -> Fraction {
        let track = self.track();
        let fraction = match self.orientation {
            Orientation::Horizontal => (point.x - track.min.x) / track.width().max(f64::EPSILON),
            Orientation::Vertical => (point.y - track.min.y) / track.height().max(f64::EPSILON),
        };
        Fraction::new(fraction.clamp(0.0, 1.0))
    }

    /// Whether `point` lies inside the track bounds.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slider() -> Slider {
        Slider::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 20.0), Vec2::<Pixels>::new(200.0, 20.0)),
            Orientation::Horizontal,
            Fraction::HALF,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn fraction_at_inverts_knob_center() {
        let slider = slider();
        for value in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let slider = Slider {
                value: Fraction::new(value),
                ..slider
            };
            let roundtrip = slider.fraction_at(slider.knob_center());
            assert!((roundtrip.as_f64() - value).abs() < 1e-9, "value {value} round-tripped to {}", roundtrip.as_f64());
        }
    }

    #[test]
    fn fraction_at_inverts_knob_center_vertical() {
        let slider = Slider {
            bounds: Rect::new(Vec2::<Pixels>::y_axis(10.0), Vec2::<Pixels>::new(20.0, 200.0)),
            orientation: Orientation::Vertical,
            value: Fraction::new(0.3),
            ..slider()
        };
        let roundtrip = slider.fraction_at(slider.knob_center());
        assert!((roundtrip.as_f64() - 0.3).abs() < 1e-9);
    }

    #[test]
    fn fraction_at_clamps_outside_track() {
        let slider = slider();
        assert_eq!(slider.fraction_at(Vec2::<Pixels>::new(-100.0, 30.0)), Fraction::ZERO);
        assert_eq!(slider.fraction_at(Vec2::<Pixels>::new(1000.0, 30.0)), Fraction::ONE);
    }

    #[test]
    fn hit_respects_bounds() {
        let slider = slider();
        assert!(slider.hit(Vec2::<Pixels>::new(100.0, 30.0)));
        assert!(!slider.hit(Vec2::<Pixels>::new(5.0, 30.0)));
        assert!(!slider.hit(Vec2::<Pixels>::new(100.0, 50.0)));
    }
}
