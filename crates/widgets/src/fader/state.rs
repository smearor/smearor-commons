use crate::Change;
use smearor_commons_color::Color;
use std::cell::Cell;

/// The shared fader state the draw callback and gestures read.
pub(super) struct FaderState {
    /// The normalized value `0.0..=1.0` (`1.0` = top).
    pub value: Cell<f64>,
    /// The accent color of the fill below the thumb.
    pub accent: Color<f64>,
    /// The label under the fader.
    pub label: String,
    /// The change callback.
    pub callback: Change<f64>,
}
