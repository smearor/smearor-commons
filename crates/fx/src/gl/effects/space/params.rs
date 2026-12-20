//! `SpaceParams` - the typed parameter state of the space effect.

use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Step;
use smearor_commons_timing::FrameRate;

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`SpaceParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec::float("star_density", "Star Density", Interval::new(0.0, 1.0), Step::new(0.05), 0.5),
    ParamSpec::float("parallax", "Parallax", Interval::new(0.0, 1.0), Step::new(0.05), 0.4),
    ParamSpec::int("planets", "Planets", Interval::new(0, 4), 2),
    ParamSpec::choice("palette", "Palette", PALETTE_OPTIONS, 3),
    ParamSpec::float("max_fps", "Max FPS", Interval::new(1.0, 240.0), Step::new(5.0), 30.0),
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
