//! The [`Slider`] spec — a value knob on a linear track.

use crate::ops::ControlState;
use crate::ops::Orientation;
use crate::ops::widget::ThumbShape;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// A linear value control: `value` maps to the knob position along
/// `orientation`. Interpolating `value` animates the drag.
///
/// `inverted` flips the travel direction — a vertical slider reads
/// top→bottom by default (minimum on top, like a scrollbar), so a
/// console-style fader that bottoms out sets `inverted`. The flip is
/// internal: `knob_center`, `fraction_at` and the rendered fill all
/// agree on the direction, so consumers keep passing their domain
/// value and get the domain value back from `fraction_at`.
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
    /// Handle shape — `Round` knob or `Grip` pill.
    pub thumb: ThumbShape,
    /// Whether the travel direction is flipped (see the type docs).
    pub inverted: bool,
    /// Number of notch marks along the track — `0` draws none,
    /// `n >= 2` places marks at `k / (n - 1)`. Stepped controls
    /// (drawbars, detented sliders) snap consumer-side; the marks
    /// are display chrome.
    pub notches: usize,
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
            thumb: ThumbShape::default(),
            inverted: false,
            notches: 0,
        }
    }

    /// Sets the handle shape.
    pub fn with_thumb(mut self, thumb: ThumbShape) -> Self {
        self.thumb = thumb;
        self
    }

    /// Sets whether the travel direction is flipped.
    pub fn with_inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    /// Sets the number of notch marks along the track.
    pub fn with_notches(mut self, notches: usize) -> Self {
        self.notches = notches;
        self
    }

    /// The knob radius - a quarter of the cross-axis extent.
    pub fn knob_radius(&self) -> Pixels<f64> {
        Pixels::new((self.cross_axis() / 4.0).max(2.0))
    }

    /// The grip pill for `ThumbShape::Grip` — a rounded rect
    /// centered on `knob_center`, sized relative to the cross axis
    /// (~`0.57 × 0.4` of the cross extent, matching a 32×22 grip on
    /// a 56px-wide fader).
    pub fn grip_bounds(&self) -> Rect<Pixels> {
        let cross = self.cross_axis();
        let (half_main, half_cross) = (cross * 0.2, cross * 0.285);
        let knob = self.knob_center();
        let (min, size) = match self.orientation {
            Orientation::Horizontal => (
                Vec2::<Pixels>::new(knob.x - half_main, knob.y - half_cross),
                Vec2::<Pixels>::new(2.0 * half_main, 2.0 * half_cross),
            ),
            Orientation::Vertical => (
                Vec2::<Pixels>::new(knob.x - half_cross, knob.y - half_main),
                Vec2::<Pixels>::new(2.0 * half_cross, 2.0 * half_main),
            ),
        };
        Rect::new(min, size)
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

    /// The segment the knob center travels — from the `0` end to
    /// the `1` end in orientation order, before `inverted` applies.
    fn travel(&self) -> Segment<Pixels> {
        let track = self.track();
        match self.orientation {
            Orientation::Horizontal => Segment::new(track.mid_left(), track.mid_right()),
            Orientation::Vertical => Segment::new(track.mid_top(), track.mid_bottom()),
        }
    }

    /// The effective travel fraction — `value` flipped when
    /// `inverted` is set. The single place the direction flip lives.
    fn travel_fraction(&self) -> Fraction {
        let value = self.value.clamped();
        if self.inverted { value.inverse() } else { value }
    }

    /// The track end where `value == 0` sits — the anchor the value
    /// fill grows from.
    pub fn anchor(&self) -> Vec2<Pixels> {
        self.travel().point_at(if self.inverted { Fraction::ONE } else { Fraction::ZERO })
    }

    /// Center of the knob at `value` — render position and drag
    /// handle, one source of truth.
    pub fn knob_center(&self) -> Vec2<Pixels> {
        self.travel().point_at(self.travel_fraction())
    }

    /// The value a pointer at `point` maps to — the inverse of
    /// [`knob_center`](Self::knob_center), clamped to `[0, 1]` and
    /// un-inverted, so consumers read the domain value directly.
    pub fn fraction_at(&self, point: Vec2<Pixels>) -> Fraction {
        let track = self.track();
        let fraction = match self.orientation {
            Orientation::Horizontal => (point.x - track.min.x) / track.width().max(f64::EPSILON),
            Orientation::Vertical => (point.y - track.min.y) / track.height().max(f64::EPSILON),
        };
        let fraction = Fraction::new(fraction.clamp(0.0, 1.0));
        if self.inverted { fraction.inverse() } else { fraction }
    }

    /// Centers of the notch marks — `notches` positions spread over
    /// the travel segment, symmetric in direction.
    pub fn notch_centers(&self) -> Vec<Vec2<Pixels>> {
        if self.notches == 0 {
            return Vec::new();
        }
        let travel = self.travel();
        let steps = (self.notches - 1).max(1) as f64;
        (0..self.notches).map(|k| travel.point_at(Fraction::new(k as f64 / steps))).collect()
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
    fn inverted_knob_and_fraction_agree() {
        let slider = Slider {
            bounds: Rect::new(Vec2::<Pixels>::y_axis(10.0), Vec2::<Pixels>::new(20.0, 200.0)),
            orientation: Orientation::Vertical,
            inverted: true,
            ..slider()
        };
        let bottom = slider.travel().point_at(Fraction::ONE);
        let slider = Slider {
            value: Fraction::ZERO,
            ..slider
        };
        assert_eq!(slider.knob_center(), bottom);
        for value in [0.0, 0.4, 1.0] {
            let slider = Slider {
                value: Fraction::new(value),
                ..slider
            };
            let roundtrip = slider.fraction_at(slider.knob_center());
            assert!((roundtrip.as_f64() - value).abs() < 1e-9);
        }
    }

    #[test]
    fn fraction_at_clamps_outside_track() {
        let slider = slider();
        assert_eq!(slider.fraction_at(Vec2::<Pixels>::new(-100.0, 30.0)), Fraction::ZERO);
        assert_eq!(slider.fraction_at(Vec2::<Pixels>::new(1000.0, 30.0)), Fraction::ONE);
    }

    #[test]
    fn notch_centers_spread_over_travel() {
        let slider = slider().with_notches(9);
        let centers = slider.notch_centers();
        assert_eq!(centers.len(), 9);
        assert_eq!(centers[0], slider.travel().point_at(Fraction::ZERO));
        assert_eq!(centers[8], slider.travel().point_at(Fraction::ONE));
        assert!(slider.with_notches(0).notch_centers().is_empty());
    }

    #[test]
    fn hit_respects_bounds() {
        let slider = slider();
        assert!(slider.hit(Vec2::<Pixels>::new(100.0, 30.0)));
        assert!(!slider.hit(Vec2::<Pixels>::new(5.0, 30.0)));
        assert!(!slider.hit(Vec2::<Pixels>::new(100.0, 50.0)));
    }
}
