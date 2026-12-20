use crate::Change;
use gtk4::Orientation;
use gtk4::glib::SourceId;
use smearor_commons_color::Color;
use smearor_commons_geometry::Interval;
use std::cell::Cell;
use std::cell::RefCell;

/// The shared stepper state the draw callback and gestures read.
pub(super) struct StepperState {
    /// The current value, clamped to `range`.
    pub value: Cell<i32>,
    /// The inclusive value range.
    pub range: Interval<i32>,
    /// Horizontal or vertical layout.
    pub orientation: Orientation,
    /// The accent color of the pressed segment and glyphs.
    pub accent: Color<f64>,
    /// Which segment the pointer holds: `-1`, `+1` or `0` = none.
    pub pressed: Cell<i32>,
    /// The active hold-repeat timeout.
    pub hold_source: Cell<Option<SourceId>>,
    /// The value display format.
    pub format: RefCell<Box<dyn Fn(i32) -> String>>,
    /// The change callback.
    pub callback: Change<i32>,
}
