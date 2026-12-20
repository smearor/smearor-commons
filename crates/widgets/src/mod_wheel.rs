//! The modulation wheel: unipolar `0.0..=1.0`, stays where the
//! finger leaves it.

use crate::WheelCore;
use gtk4::DrawingArea;
use smearor_commons_color::Color;

/// A free-running modulation wheel - value `0.0..=1.0`, no spring.
#[derive(Clone)]
pub struct ModWheel {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The wheel mechanics.
    core: WheelCore,
}

impl ModWheel {
    /// Creates a modulation wheel with an accent color.
    pub fn new(accent: Color<f64>) -> Self {
        let core = WheelCore::new(false, false, accent);
        Self {
            widget: core.widget.clone(),
            core,
        }
    }

    /// The current value `0.0..=1.0`.
    pub fn value(&self) -> f64 {
        self.core.value()
    }

    /// Sets the value without invoking the callback.
    pub fn set_value(&self, value: f64) {
        self.core.set_value(value);
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(f64) + 'static) {
        self.core.connect_change(callback);
    }
}
