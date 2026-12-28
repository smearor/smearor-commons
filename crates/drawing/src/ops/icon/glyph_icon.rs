use crate::ops::SwatchStyle;

/// A glyph icon spec: `glyph` painted into the swatch chrome `style`
/// describes - [`DrawIconOps::draw_glyph_icon`](crate::DrawIconOps::draw_glyph_icon)'s
/// payload, like [`FillRect`](crate::FillRect) is `fill_rect`'s.
pub struct GlyphIcon<'a, G: ?Sized> {
    /// The glyph painted into the swatch.
    pub glyph: &'a G,
    /// The swatch chrome: palette, rim width, inset.
    pub style: SwatchStyle,
}

impl<'a, G: ?Sized> GlyphIcon<'a, G> {
    /// The spec with the default [`SwatchStyle`].
    pub fn new(glyph: &'a G) -> Self {
        Self {
            glyph,
            style: SwatchStyle::default(),
        }
    }

    /// The spec with a custom `style` - a restyled `SwatchColor`
    /// palette, rim width or inset.
    pub fn styled(glyph: &'a G, style: SwatchStyle) -> Self {
        Self { glyph, style }
    }
}
