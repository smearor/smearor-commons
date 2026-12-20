use crate::Change;
use smearor_commons_color::Color;
use std::cell::Cell;

/// The shared pedal state the draw callback and gestures read.
pub(super) struct PedalState {
    /// Whether the pedal is currently down.
    pub down: Cell<bool>,
    /// Whether taps toggle instead of holding.
    pub latching: bool,
    /// The accent color when engaged.
    pub accent: Color<f64>,
    /// The label inside the pad.
    pub label: String,
    /// The change callback (`true` = engaged).
    pub callback: Change<bool>,
}
