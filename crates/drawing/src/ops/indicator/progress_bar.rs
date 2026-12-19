//! The [`ProgressBar`] draw spec and its shared bottom margin.

use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// Bottom-edge clearance under the progress bar — part of the
/// shared visual contract so both backends render the strip at the
/// same position.
pub const PROGRESS_BAR_BOTTOM_MARGIN: Pixels<f32> = Pixels::new(2.0);

/// A progress bar's draw specification: fill fraction, color and
/// strip height. The backends anchor the strip at the target's
/// bottom edge, raised by [`PROGRESS_BAR_BOTTOM_MARGIN`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressBar {
    /// Fill fraction — the backends clamp it to `[0.0, 1.0]`.
    pub value: Fraction,
    /// Fill color; the unfilled rest of the strip is darkened to a
    /// third of it.
    pub color: Color<f64>,
    /// Strip height in pixels.
    pub height: Pixels<f32>,
}

impl ProgressBar {
    /// Creates a progress bar spec.
    pub fn new(value: Fraction, color: impl Into<Color<f64>>, height: Pixels<f32>) -> Self {
        Self {
            value,
            color: color.into(),
            height,
        }
    }

    /// The strip geometry on a `size`-pixel target as `(fill, rest)` -
    /// the shared visual contract: the bar's `height` raised
    /// [`PROGRESS_BAR_BOTTOM_MARGIN`] off the bottom edge, split at
    /// the clamped fill fraction's width.
    pub fn strips(&self, size: impl Into<Vec2<(), f64>>) -> (Rect<Pixels>, Rect<Pixels>) {
        let size = size.into();
        let height = self.height.as_f64().max(0.0);
        let y = (size.y - height - PROGRESS_BAR_BOTTOM_MARGIN.as_f64()).max(0.0);
        let track = Rect::new(Vec2::<Pixels>::y_axis(y), Vec2::<Pixels>::new(size.x, height));
        track.split_at_x(size.x * self.value.clamped().as_f64())
    }
}
