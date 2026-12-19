//! The [`StrokeSectors`] draw spec.

use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;

/// A band of `count` equal annulus-sector outlines partitioning
/// `arc` — each sector shrunk symmetrically by `gap` around every
/// boundary and stroked cycling `colors`: the batch counterpart of
/// [`StrokeSector`](crate::ops::StrokeSector) matching
/// [`FillSectors`](crate::ops::FillSectors)'s partition.
/// `colors.is_empty()` paints nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeSectors {
    /// The ring the sectors are cut from.
    pub annulus: Annulus<Pixels>,
    /// The angular interval partitioned into `count` sectors —
    /// `arc.start` is the band's phase.
    pub arc: Arc,
    /// The sector count.
    pub count: usize,
    /// The angular gap around every sector boundary.
    pub gap: RotationRad,
    /// The colors cycled over the sectors.
    pub colors: Vec<Color<f64>>,
    /// Stroke width in pixels, centered on each sector boundary.
    pub line_width: Pixels<f64>,
    /// Alpha composited on top of each color's own alpha channel.
    pub alpha: Alpha,
}

impl StrokeSectors {
    /// Creates a sector-band stroke spec.
    pub fn new(
        annulus: Annulus<Pixels>,
        arc: Arc,
        count: usize,
        gap: RotationRad,
        colors: &[Color<f64>],
        line_width: impl Into<Pixels<f64>>,
        alpha: impl Into<Alpha>,
    ) -> Self {
        Self {
            annulus,
            arc,
            count,
            gap,
            colors: colors.to_vec(),
            line_width: line_width.into(),
            alpha: alpha.into(),
        }
    }
}
