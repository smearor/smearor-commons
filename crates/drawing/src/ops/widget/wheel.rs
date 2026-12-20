//! The [`Wheel`] spec — a knurled roller strip.

use crate::ops::ControlState;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// A vertical roller: a rounded body carrying horizontal grip
/// stripes that shift with `value`, like a knurled wheel turning
/// under the finger — the mechanical idiom behind pitch-bend and
/// modulation wheels. `value` reads bottom-up: `0` parks the accent
/// band at the bottom, `1` at the top. `detent` marks the center
/// rest position — spring-back wheels set it, free-running wheels
/// do not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wheel {
    /// The wheel body — the rounded strip the stripes run on.
    pub bounds: Rect<Pixels>,
    /// Band position — unclamped, backends clamp to `[0, 1]`.
    pub value: Fraction,
    /// Whether the center rest position is marked.
    pub detent: bool,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — the accent band at the
    /// current value.
    pub accent: Color<f64>,
    /// Grip stripe color — the knurling.
    pub track: Color<f64>,
}

impl Wheel {
    /// Creates a wheel.
    pub fn new(bounds: Rect<Pixels>, value: Fraction, state: ControlState, accent: Color<f64>, track: Color<f64>) -> Self {
        Self {
            bounds,
            value,
            detent: false,
            state,
            accent,
            track,
        }
    }

    /// Sets whether the center rest position is marked.
    pub fn with_detent(mut self, detent: bool) -> Self {
        self.detent = detent;
        self
    }

    /// The body corner radius — a fifth of the half-width look of
    /// real wheel strips.
    pub fn corner_radius(&self) -> Pixels<f64> {
        Pixels::new(self.bounds.width() / 2.5)
    }

    /// Height of the accent band marking the finger position.
    pub fn band_height(&self) -> Pixels<f64> {
        Pixels::new((self.bounds.height() / 20.0).clamp(3.0, 10.0))
    }

    /// Vertical pitch of the grip stripes.
    pub fn stripe_gap(&self) -> Pixels<f64> {
        Pixels::new((self.bounds.height() / 18.0).max(3.0))
    }

    /// The accent band — render position and the drag handle, one
    /// source of truth. Travels bottom-up.
    pub fn band_rect(&self) -> Rect<Pixels> {
        let inner = self.bounds.inset(Pixels::new(3.0));
        let travel = self.value.clamped().inverse();
        let y = self.bounds.min.y + (self.bounds.height() - self.band_height().as_f64()) * travel.as_f64();
        Rect::new(Vec2::<Pixels>::new(inner.min.x, y), Vec2::<Pixels>::new(inner.width(), self.band_height().as_f64()))
    }

    /// The grip stripes — horizontal segments spaced `stripe_gap`
    /// apart, phase-shifted by `value` so they roll under the
    /// finger. Each stripe's half-width is the rounded body's chord
    /// at that row, so the marks never bleed past the corners.
    pub fn stripes(&self) -> Vec<Segment<Pixels>> {
        let body = self.bounds;
        let radius = self.corner_radius().as_f64();
        let gap = self.stripe_gap().as_f64();
        let center_x = body.center().x;
        let half = body.width() / 2.0;
        let travel = self.value.clamped().inverse().as_f64();
        let phase = (travel * body.height()) % gap;
        let mut stripes = Vec::new();
        let mut y = body.min.y - gap + phase;
        while y < body.bottom() + gap {
            let dy = (y - body.min.y).min(body.bottom() - y);
            let chord = if dy < radius {
                (radius - (radius * radius - (radius - dy) * (radius - dy)).sqrt()).max(0.0)
            } else {
                0.0
            };
            let w = half - chord;
            if w > 0.0 {
                stripes.push(Segment::new(Vec2::<Pixels>::new(center_x - w, y), Vec2::<Pixels>::new(center_x + w, y)));
            }
            y += gap;
        }
        stripes
    }

    /// The value a pointer at `point` maps to — the inverse of
    /// [`band_rect`](Self::band_rect), clamped to `[0, 1]`.
    pub fn value_at(&self, point: Vec2<Pixels>) -> Fraction {
        let travel_range = (self.bounds.height() - self.band_height().as_f64()).max(f64::EPSILON);
        let t = (point.y - self.bounds.min.y) / travel_range;
        Fraction::new(1.0 - t).clamped()
    }

    /// Whether `point` lies inside the wheel body.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel() -> Wheel {
        Wheel::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(40.0, 180.0)),
            Fraction::HALF,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn value_at_inverts_band_rect() {
        let wheel = wheel();
        for value in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let wheel = Wheel {
                value: Fraction::new(value),
                ..wheel
            };
            let band_center = wheel.band_rect().center();
            let roundtrip = wheel.value_at(band_center);
            assert!((roundtrip.as_f64() - value).abs() < 0.05, "value {value} round-tripped to {}", roundtrip.as_f64());
        }
    }

    #[test]
    fn band_travels_bottom_up() {
        let wheel = wheel();
        let low = Wheel {
            value: Fraction::ZERO,
            ..wheel
        }
        .band_rect();
        let high = Wheel { value: Fraction::ONE, ..wheel }.band_rect();
        assert!(low.min.y > high.min.y);
    }

    #[test]
    fn stripes_respect_the_rounded_corners() {
        let wheel = wheel();
        let stripes = wheel.stripes();
        assert!(!stripes.is_empty());
        let half = wheel.bounds.width() / 2.0;
        for stripe in &stripes {
            let chord = (stripe.to.x - stripe.from.x) / 2.0;
            assert!(chord <= half + 1e-9);
            assert_eq!(stripe.from.y, stripe.to.y);
        }
    }

    #[test]
    fn stripes_shift_with_value() {
        let wheel = wheel();
        let low = wheel.stripes().first().map(|s| s.from.y);
        let rolled = Wheel {
            value: Fraction::new(0.75),
            ..wheel
        };
        let high = rolled.stripes().first().map(|s| s.from.y);
        assert!(low.zip(high).map(|(a, b)| (a - b).abs() > 0.1).unwrap_or(true));
    }
}
