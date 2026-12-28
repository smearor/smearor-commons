use crate::ops::DrawPrimitiveOps;
use crate::ops::icon::GlyphCanvas;
use crate::ops::icon::GlyphLayer;

/// A hand-drawn picker glyph: the domain paints its variant's cue into
/// the swatch face; the chrome (face fill, rim stroke) and the widget
/// glue live in [`DrawIconOps::draw_glyph_icon`] and the `gtk` module's
/// `GlyphExt`.
///
/// `T` is the render target the glyph paints into: implementing
/// `Glyph<CairoTarget>` gives a widget glyph; the trait itself stays
/// backend-agnostic.
pub trait Glyph<T: DrawPrimitiveOps + ?Sized> {
    /// Where the glyph's output lands relative to the rim stroke.
    const LAYER: GlyphLayer;

    /// Paint the glyph through `canvas` - the `T` dereffed target
    /// ops plus the swatch face and the icon helpers.
    fn draw(&self, canvas: &mut GlyphCanvas<'_, T>) -> Result<(), T::Error>;
}
