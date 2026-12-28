/// Where a [`Glyph`](super::Glyph)'s output lands relative to the
/// swatch's rim stroke - the draw pass
/// [`draw_glyph_icon`](super::draw_glyph_icon) slots it into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphLayer {
    /// The glyph draws between the face fill and the rim stroke -
    /// edge-anchored decoration (caption bands) reads as part of the
    /// swatch surface.
    UnderRim,
    /// The glyph draws after the rim stroke - contents layered on top
    /// of the swatch chrome.
    OverRim,
}
