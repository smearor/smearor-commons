use crate::ops::DrawPrimitiveOps;
use crate::ops::icon::GlyphLayer;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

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

    /// Paint the glyph into `swatch` - the icon's inner face area,
    /// already inset from the bounds.
    fn draw(&self, target: &mut T, swatch: Rect<Pixels>) -> Result<(), T::Error>;
}
