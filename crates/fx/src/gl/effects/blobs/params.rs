//! `BlobsParams` - the typed parameter state of the blobs effect.

use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Step;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`BlobsParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec::int("count", "Count", Interval::new(1, 32), 8),
    ParamSpec::float("size", "Blob Size", Interval::new(0.001, 0.1), Step::new(0.005), 0.015),
    ParamSpec::float("speed", "Drift Speed", Interval::new(0.0, 2.0), Step::new(0.05), 0.15),
    ParamSpec::choice("palette", "Palette", PALETTE_OPTIONS, 3),
    ParamSpec::float("max_fps", "Max FPS", Interval::new(1.0, 240.0), Step::new(5.0), 30.0),
    ParamSpec::int("seed", "Seed", Interval::new(0, 65536), 1),
];

/// Tunables of [`crate::gl::Blobs`]; keys and defaults live in
/// `PARAMS` - this struct is the typed storage `values()` and
/// `set_values()` read and write.
#[derive(Debug, Clone)]
pub struct BlobsParams {
    /// Number of metaball attractors (capped at 32 - the shader's
    /// uniform array size).
    pub count: u32,
    /// Metaball field strength per blob.
    pub size: f64,
    /// Attractor drift speed (units of the short edge per second).
    pub speed: f64,
    /// Color ramp.
    pub palette: Palette,
    /// Frame-rate cap for the render loop.
    pub max_fps: FrameRate,
    /// RNG seed for deterministic attractor paths.
    pub seed: u64,
}

impl Default for BlobsParams {
    fn default() -> Self {
        Self {
            count: 8,
            size: 0.015,
            speed: 0.15,
            palette: Palette::Nebula,
            seed: 1,
            max_fps: FrameRate::new(30.0),
        }
    }
}
