//! `SpaceParams` - the typed parameter state of the space effect.

use crate::ParamKind;
use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Interval;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`SpaceParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "star_density",
        label: "Star Density",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 1.0),
            step: 0.05,
            default: 0.5,
        },
    },
    ParamSpec {
        key: "parallax",
        label: "Parallax",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 1.0),
            step: 0.05,
            default: 0.4,
        },
    },
    ParamSpec {
        key: "planets",
        label: "Planets",
        kind: ParamKind::Int {
            range: Interval::new(0, 4),
            default: 2,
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
];

/// Tunables of [`crate::gl::Space`]; keys and defaults live in
/// `PARAMS` - this struct is the typed storage `values()` and
/// `set_values()` read and write.
#[derive(Debug, Clone)]
pub struct SpaceParams {
    /// Star spawn threshold per layer (0..1 - higher = more stars).
    pub star_density: Fraction,
    /// Camera-drift factor applied to the seat's view center
    /// (0 = locked, 1 = fully follows).
    pub parallax: Fraction,
    /// Number of SDF planets (0..4; the shader draws two by
    /// default, extra bodies scale their orbits off this).
    pub planets: u32,
    /// Color ramp (`nebula` fits).
    pub palette: Palette,
    /// Frame-rate cap for the render loop.
    pub max_fps: FrameRate,
}

impl Default for SpaceParams {
    fn default() -> Self {
        Self {
            star_density: Fraction::new(0.5),
            parallax: Fraction::new(0.4),
            planets: 2,
            palette: Palette::Nebula,
            max_fps: FrameRate::new(30.0),
        }
    }
}
