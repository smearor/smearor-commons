use crate::Change;
use smearor_commons_color::Color;
use std::cell::Cell;

/// The shared knob state the draw callback and gestures read.
pub(super) struct KnobState {
    /// The normalized value `0.0..=1.0`.
    pub value: Cell<f64>,
    /// The accent color of the value arc and pointer.
    pub accent: Color<f64>,
    /// The label under the knob.
    pub label: String,
    /// The normalized value where the active drag started.
    pub drag_start: Cell<f64>,
    /// The change callback.
    pub callback: Change<f64>,
}
