//! `WaterParams` - the typed parameter state of the water effect.

use crate::ParamKind;
use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Interval;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`WaterParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "ripple_density",
        label: "Ripple Density",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 20.0),
            step: 0.5,
            default: 2.0,
        },
    },
    ParamSpec {
        key: "speed",
        label: "Sim Speed",
        kind: ParamKind::Float {
            range: Interval::new(1.0, 240.0),
            step: 5.0,
            default: 60.0,
        },
    },
    ParamSpec {
        key: "grid",
        label: "Sim Grid",
        kind: ParamKind::Int {
            range: Interval::new(32, 1024),
            default: 256,
        },
    },
    ParamSpec {
        key: "damping",
        label: "Damping",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 1.0),
            step: 0.005,
            default: 0.985,
        },
    },
    ParamSpec {
        key: "palette",
        label: "Palette",
        kind: ParamKind::Choice {
            options: PALETTE_OPTIONS,
            default: 0,
        },
    },
    ParamSpec {
        key: "max_fps",
        label: "Max FPS",
        kind: ParamKind::Float {
            range: Interval::new(1.0, 240.0),
            step: 5.0,
            default: 30.0,
        },
    },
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
