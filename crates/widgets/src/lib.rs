//! `smearor-commons-widgets` - touch-first GTK4 control widgets for
//! performance surfaces.
//!
//! Every widget is a self-contained [`gtk4::DrawingArea`]-backed
//! control with an accent color, a normalized value and a single
//! change callback. They are designed for fat fingers on a
//! multi-touch table: values follow absolute touch positions for
//! faders and wheels, and relative drags for knobs.
//!
//! The controls render through the `smearor-commons-drawing`
//! control specs ([`Dial`], [`Slider`], [`Wheel`], [`Button`]) -
//! the specs carry both the render parameters and the hit-test
//! geometry, so the same visuals rasterize onto non-GTK surfaces.
//!
//! [`Dial`]: smearor_commons_drawing::Dial
//! [`Slider`]: smearor_commons_drawing::Slider
//! [`Wheel`]: smearor_commons_drawing::Wheel
//! [`Button`]: smearor_commons_drawing::Button

mod draw;
mod drawbar;
mod fader;
mod knob;
mod mod_wheel;
mod pedal;
mod pitch_wheel;
mod stepper;
mod stylesheet;
mod toggle_group;
mod wheel;

/// The boxed change callback every widget stores.
pub(crate) type Change<T> = std::cell::RefCell<Option<std::boxed::Box<dyn Fn(T)>>>;

pub use drawbar::Drawbar;
pub use fader::Fader;
pub use knob::Knob;
pub use mod_wheel::ModWheel;
pub use pedal::Pedal;
pub use pitch_wheel::PitchWheel;
pub use stepper::Stepper;
pub use stylesheet::install_stylesheet;
pub use toggle_group::ToggleGroup;
pub use wheel::WheelCore;

/// The widget library's neutral palette - surfaces and inks are
/// dark, accents come from the caller.
pub(crate) mod palette {
    use smearor_commons_color::Color;
    /// The track / trough fill.
    pub const TRACK: Color<f64> = Color::<f64>::new(0.13, 0.16, 0.21);
    /// The thumb / grip surface.
    pub const GRIP: Color<f64> = Color::<f64>::new(0.22, 0.26, 0.33);
    /// The dim label ink.
    pub const LABEL: Color<f64> = Color::<f64>::new(0.55, 0.60, 0.68);
    /// The highlight ink.
    pub const INK: Color<f64> = Color::<f64>::new(0.93, 0.95, 0.98);
}
