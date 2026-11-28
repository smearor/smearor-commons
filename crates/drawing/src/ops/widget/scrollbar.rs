//! The [`ScrollBar`] spec — a track with a sized thumb over a
//! scrollable range.

use crate::ops::ControlState;
use crate::ops::Orientation;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A minimal scroll indicator/drag strip: `position` is the scroll
/// offset, `visible` the viewport fraction — the thumb's main-axis
/// length is `visible · track`. [`ScrollBar::thumb_bounds`] and
/// [`ScrollBar::offset_at`] invert each other, so drag math and
/// rendering share one source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollBar {
    /// Bounding box of the track.
    pub bounds: Rect<Pixels>,
    /// Direction the track runs in.
    pub orientation: Orientation,
    /// Scroll offset — unclamped, backends clamp to `0..=1`.
    pub position: Fraction,
    /// Viewport fraction of the content — `1` covers the track, `0`
    /// collapses the thumb to a degenerate nub.
    pub visible: Fraction,
    /// Interaction state driving the thumb's colors.
    pub state: ControlState,
    /// Thumb color slot — derived colors come from it.
    pub accent: Color<f64>,
    /// Track color drawn underneath.
    pub track: Color<f64>,
}

impl ScrollBar {
    /// Creates a scrollbar over `bounds`.
    pub fn new(
        bounds: Rect<Pixels>,
        orientation: Orientation,
        position: Fraction,
        visible: Fraction,
        state: ControlState,
        accent: Color<f64>,
        track: Color<f64>,
    ) -> Self {
        Self {
            bounds,
            orientation,
            position,
            visible,
            state,
            accent,
            track,
        }
    }

    /// The thumb rect at `position`: main-axis length
    /// `visible·track` clamped to a 4 px minimum, slid along the
    /// remaining travel.
    pub fn thumb_bounds(&self) -> Rect<Pixels> {
        let clamped = self.position.clamped().as_f64();
        let visible = self.visible.clamped().as_f64();
        match self.orientation {
            Orientation::Horizontal => {
                let length = (self.bounds.width() * visible).max(4.0).min(self.bounds.width());
                let travel = (self.bounds.width() - length).max(0.0);
                Rect::new(
                    self.bounds.min + Vec2::<Pixels>::new(travel * clamped, 0.0),
                    Vec2::<Pixels>::new(length, self.bounds.height()),
                )
            }
            Orientation::Vertical => {
                let length = (self.bounds.height() * visible).max(4.0).min(self.bounds.height());
                let travel = (self.bounds.height() - length).max(0.0);
                Rect::new(self.bounds.min + Vec2::<Pixels>::new(0.0, travel * clamped), Vec2::<Pixels>::new(self.bounds.width(), length))
            }
        }
    }

    /// The `position` a pointer at `point` maps to — the inverse of
    /// [`thumb_bounds`](Self::thumb_bounds)' travel, clamped to
    /// `0..=1`.
    pub fn offset_at(&self, point: Vec2<Pixels>) -> Fraction {
        let thumb = self.thumb_bounds();
        let fraction = match self.orientation {
            Orientation::Horizontal => {
                let travel = (self.bounds.width() - thumb.width()).max(0.0);
                if travel <= 0.0 {
                    0.0
                } else {
                    (point.x - self.bounds.min.x - thumb.width() / 2.0) / travel
                }
            }
            Orientation::Vertical => {
                let travel = (self.bounds.height() - thumb.height()).max(0.0);
                if travel <= 0.0 {
                    0.0
                } else {
                    (point.y - self.bounds.min.y - thumb.height() / 2.0) / travel
                }
            }
        };
        Fraction::new(fraction).clamped()
    }

    /// Whether `point` lies on the track.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scrollbar(position: f64) -> ScrollBar {
        ScrollBar::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 20.0), Vec2::<Pixels>::new(200.0, 12.0)),
            Orientation::Horizontal,
            Fraction::new(position),
            Fraction::new(0.25),
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn thumb_slides_along_the_travel() {
        let at_start = scrollbar(0.0).thumb_bounds();
        let at_end = scrollbar(1.0).thumb_bounds();
        assert_eq!(at_start.min.x, 10.0);
        assert!((at_end.min.x + at_end.size.x - 210.0).abs() < 1e-9);
        assert!((at_start.size.x - 50.0).abs() < 1e-9); // 0.25 · 200
    }

    #[test]
    fn offset_at_inverts_thumb_center() {
        for position in [0.0, 0.3, 0.7, 1.0] {
            let bar = scrollbar(position);
            let thumb = bar.thumb_bounds();
            let roundtrip = bar.offset_at(thumb.center());
            assert!((roundtrip.as_f64() - position).abs() < 1e-9, "position {position} → {roundtrip:?}");
        }
    }
}
