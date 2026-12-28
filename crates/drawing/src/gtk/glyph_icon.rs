use crate::CairoTarget;
use crate::DrawIconOps;
use crate::Glyph;
use crate::GlyphIcon;
use crate::SwatchStyle;
use crate::gtk::drawing_target;
use gtk4::Widget;
use gtk4::prelude::*;
use smearor_commons_geometry::Size;

/// Widget glue for a [`Glyph`]: the swatch-chrome icon as a
/// `DrawingArea`, `edge` x `edge` pixels - the picker-toggle pattern
/// this crate's `drawing_target` wraps into a widget.
pub trait GlyphExt: Glyph<CairoTarget> + Sized + 'static {
    /// The icon widget: `self`'s glyph over the default swatch chrome.
    fn icon(self, edge: i32) -> Widget {
        self.icon_styled(edge, SwatchStyle::default())
    }

    /// The icon widget with a custom [`SwatchStyle`] - a restyled
    /// `SwatchColor` palette, rim width or inset.
    fn icon_styled(self, edge: i32, style: SwatchStyle) -> Widget {
        drawing_target(Some(Size::new(edge, edge)), move |target| {
            let _ = target.draw_glyph_icon(GlyphIcon::styled(&self, style));
        })
        .upcast()
    }
}

impl<G: Glyph<CairoTarget> + 'static> GlyphExt for G {}
