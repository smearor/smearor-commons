//! `BlobsParams` - the typed parameter state of the blobs effect.

use crate::ParamKind;
use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Interval;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`BlobsParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "count",
        label: "Count",
        kind: ParamKind::Int {
            range: Interval::new(1, 32),
            default: 8,
        },
    },
    ParamSpec {
        key: "size",
        label: "Blob Size",
        kind: ParamKind::Float {
            range: Interval::new(0.001, 0.1),
            step: 0.005,
            default: 0.015,
        },
    },
    ParamSpec {
        key: "speed",
        label: "Drift Speed",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 2.0),
            step: 0.05,
            default: 0.15,
        },
    },
    ParamSpec {
        key: "palette",
        label: "Palette",
        kind: ParamKind::Choice {
            options: PALETTE_OPTIONS,
            default: 3,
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
    ParamSpec {
        key: "seed",
        label: "Seed",
        kind: ParamKind::Int {
            range: Interval::new(0, 65536),
            default: 1,
        },
    },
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
