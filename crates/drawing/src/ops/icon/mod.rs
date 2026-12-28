//! The [`DrawIconOps`] capability trait and its draw specs.

mod codepoint;
mod glyph;
mod glyph_canvas;
mod glyph_icon;
mod glyph_layer;
mod icon_grid;
mod named_icon;
mod swatch_color;
mod swatch_style;

pub use codepoint::Codepoint;
pub use glyph::Glyph;
pub use glyph_canvas::GlyphCanvas;
pub use glyph_icon::GlyphIcon;
pub use glyph_layer::GlyphLayer;
pub use icon_grid::IconGrid;
pub use named_icon::Icon;
pub use swatch_color::SwatchColor;
pub use swatch_style::SwatchStyle;

use crate::ops::DrawBackend;
use crate::ops::DrawTarget;
use crate::ops::FillRect;
use crate::ops::StrokeRect;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// Icon drawing operations: named icons resolved through a caller-provided
/// codepoint resolver, raw codepoints, a placeholder and icon grids.
///
/// The icon font is injected per call — [`DrawIconOps::draw_icon`] takes
/// `Option<&FontVec>` and falls back to
/// [`DrawIconOps::draw_icon_placeholder`] on `None`; the other methods
/// take `&FontVec` and are simply not called when no font is available.
pub trait DrawIconOps: DrawBackend {
    /// Draw `icon` by name; a `None` font or an unknown name falls back
    /// to [`DrawIconOps::draw_icon_placeholder`]. The `icon.color`
    /// override applies to the placeholder as well.
    fn draw_icon(&mut self, icon: Icon<'_>) -> Result<(), Self::Error>;
    /// Draw a circular placeholder when the font or icon is unavailable.
    /// `icon_color` overrides the active-state default color when `Some`.
    fn draw_icon_placeholder(&mut self, is_active: bool, icon_color: Option<Color<f64>>) -> Result<(), Self::Error>;
    /// Draw `glyph`: a glyph by Unicode codepoint at a custom position
    /// and size.
    fn draw_codepoint(&mut self, glyph: Codepoint<'_>) -> Result<(), Self::Error>;
    /// Draw `spec`'s icons as a 2x2 or 3x3 grid within the view area.
    fn draw_icon_grid(&mut self, spec: IconGrid<'_>) -> Result<(), Self::Error>;

    /// Draw `spec`'s glyph icon: the swatch's face fill, `spec.glyph`
    /// at its [`Glyph::LAYER`] position and the rim stroke - all
    /// `spec.style`'d chrome. The default spans the whole target, so
    /// `Self` must report its [`DrawTarget::size`].
    fn draw_glyph_icon<G: Glyph<Self> + ?Sized>(&mut self, spec: GlyphIcon<'_, G>) -> Result<(), Self::Error>
    where
        Self: DrawTarget,
    {
        let bounds = Rect::<Pixels>::from_size(self.size().to_f64().with_unit());
        let swatch = bounds.inset(spec.style.inset);
        self.fill_rect(FillRect::new(swatch, spec.style.color(SwatchColor::Face), 1.0))?;
        if G::LAYER == GlyphLayer::UnderRim {
            spec.glyph.draw(&mut GlyphCanvas::new(&mut *self, swatch))?;
        }
        self.stroke_rect(StrokeRect::new(swatch, spec.style.color(SwatchColor::Rim), spec.style.rim_width, 1.0))?;
        if G::LAYER == GlyphLayer::OverRim {
            spec.glyph.draw(&mut GlyphCanvas::new(&mut *self, swatch))?;
        }
        Ok(())
    }
}

impl<T: DrawIconOps + ?Sized> DrawIconOps for &mut T {
    fn draw_icon(&mut self, icon: Icon<'_>) -> Result<(), Self::Error> {
        (**self).draw_icon(icon)
    }

    fn draw_icon_placeholder(&mut self, is_active: bool, icon_color: Option<Color<f64>>) -> Result<(), Self::Error> {
        (**self).draw_icon_placeholder(is_active, icon_color)
    }

    fn draw_codepoint(&mut self, glyph: Codepoint<'_>) -> Result<(), Self::Error> {
        (**self).draw_codepoint(glyph)
    }

    fn draw_icon_grid(&mut self, spec: IconGrid<'_>) -> Result<(), Self::Error> {
        (**self).draw_icon_grid(spec)
    }
}
