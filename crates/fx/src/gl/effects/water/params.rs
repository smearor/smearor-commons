//! `WaterParams` - the typed parameter state of the water effect.

use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Step;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`WaterParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec::float("ripple_density", "Ripple Density", Interval::new(0.0, 20.0), Step::new(0.5), 2.0),
    ParamSpec::float("speed", "Sim Speed", Interval::new(1.0, 240.0), Step::new(5.0), 60.0),
    ParamSpec::int("grid", "Sim Grid", Interval::new(32, 1024), 256),
    ParamSpec::float("damping", "Damping", Interval::new(0.0, 1.0), Step::new(0.005), 0.985),
    ParamSpec::choice("palette", "Palette", PALETTE_OPTIONS, 0),
    ParamSpec::float("max_fps", "Max FPS", Interval::new(1.0, 240.0), Step::new(5.0), 30.0),
];

/// Tunables of [`crate::gl::Water`]; keys and defaults live in
/// `PARAMS` - this struct is the typed storage `values()` and
/// `set_values()` read and write.
#[derive(Debug, Clone)]
pub struct WaterParams {
    /// Ambient drop rate (drops per second the RNG seeds into the
    /// field).
    pub ripple_density: f64,
    /// Simulation steps per simulated second.
    pub speed: f64,
    /// Simulation resolution along the short edge (field cells).
    pub grid: u32,
    /// Wave damping per step (0..1 - higher keeps ripples alive).
    pub damping: Fraction,
    /// Color ramp.
    pub palette: Palette,
    /// Frame-rate cap for the render loop.
    pub max_fps: FrameRate,
}

impl Default for WaterParams {
    fn default() -> Self {
        Self {
            ripple_density: 2.0,
            speed: 60.0,
            grid: 256,
            damping: Fraction::new(0.985),
            palette: Palette::default(),
            max_fps: FrameRate::new(30.0),
        }
    }
}
