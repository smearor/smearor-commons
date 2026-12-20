//! The pitch-bend wheel: bipolar `-1.0..=1.0`, springs back to
//! center when released.

use crate::Change;
use crate::WheelCore;
use gtk4::DrawingArea;
use smearor_commons_color::Color;
use std::cell::RefCell;
use std::rc::Rc;

/// A spring-loaded pitch wheel. The callback domain is
/// `-1.0..=1.0` where `0.0` is the center detent.
#[derive(Clone)]
pub struct PitchWheel {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The wheel mechanics.
    core: WheelCore,
    /// The outward-facing change callback (`-1.0..=1.0`).
    callback: Rc<Change<f64>>,
}

impl PitchWheel {
    /// Creates a pitch wheel with an accent color.
    pub fn new(accent: Color<f64>) -> Self {
        let core = WheelCore::new(true, true, accent);
        let wheel = Self {
            widget: core.widget.clone(),
            core,
            callback: Rc::new(RefCell::new(None)),
        };
        let callback = wheel.callback.clone();
        wheel.core.connect_change(move |normalized| {
            if let Some(callback) = callback.borrow().as_ref() {
                callback(normalized * 2.0 - 1.0);
            }
        });
        wheel
    }

    /// The current value `-1.0..=1.0`.
    pub fn value(&self) -> f64 {
        self.core.value() * 2.0 - 1.0
    }

    /// Sets the value without invoking the callback.
    pub fn set_value(&self, value: f64) {
        self.core.set_value((value.clamp(-1.0, 1.0) + 1.0) / 2.0);
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(f64) + 'static) {
        *self.callback.borrow_mut() = Some(Box::new(callback));
    }
}
