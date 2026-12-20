use crate::Change;
use smearor_commons_color::Color;
use std::cell::Cell;

/// The shared drawbar state the draw callback and gestures read.
pub(super) struct DrawbarState {
    /// The step value `0.0..=8.0`.
    pub value: Cell<f64>,
    /// The accent color of the thumb and notches.
    pub accent: Color<f64>,
    /// The label under the drawbar.
    pub label: String,
    /// The change callback.
    pub callback: Change<f64>,
}
