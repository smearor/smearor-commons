use crate::Change;
use smearor_commons_color::Color;
use std::cell::Cell;

/// The shared wheel state the draw callback and gestures read.
pub(super) struct WheelState {
    /// The normalized value `0.0..=1.0` (top = `1.0`).
    pub value: Cell<f64>,
    /// Whether the wheel snaps back to the rest position on release.
    pub spring: bool,
    /// Whether a center detent is drawn (bipolar wheels).
    pub detent: bool,
    /// The accent color of the wheel's active side.
    pub accent: Color<f64>,
    /// Whether a spring-back animation is running.
    pub springing: Cell<bool>,
    /// The change callback.
    pub callback: Change<f64>,
}
