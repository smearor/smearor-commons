//! [`GlyphStyle`] - the per-glyph ink and size of a curved text.

use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;

/// One glyph's ink and size factor on a curved text run - what
/// [`CairoTarget::draw_ring_text`](../text_ops/struct.CairoTarget)'s
/// `glyph_at` callback returns per character index.
#[derive(Debug, Clone, Copy)]
pub struct GlyphStyle {
    /// The glyph's fill color.
    pub ink: Color<f64>,
    /// The glyph's size factor - `Fraction::ONE` keeps the run's
    /// base size, `> 1.0` pulses the glyph larger (the wordmark's
    /// ARC).
    pub scale: Fraction,
}

impl GlyphStyle {
    /// `ink` at the run's base size.
    pub fn new(ink: Color<f64>) -> Self {
        Self { ink, scale: Fraction::ONE }
    }
}

impl From<Color<f64>> for GlyphStyle {
    fn from(ink: Color<f64>) -> Self {
        Self::new(ink)
    }
}
