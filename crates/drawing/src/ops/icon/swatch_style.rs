use crate::ops::icon::SwatchColor;
use crate::ops::icon::swatch_color::default_swatch_color;
use crate::ops::icon::swatch_color::default_swatch_palette;
use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_geometry::Pixels;

/// The glyph icon's chrome: the `SwatchColor` palette plus the rim's
/// stroke width and the swatch's inset inside the icon bounds.
///
/// `SwatchStyle::default()` renders the built-in palette; a custom
/// `StaticPalette<SwatchColor, f64>` restyles the icon while slots the
/// palette leaves empty fall back to the built-in values.
#[derive(Debug, Clone, Copy)]
pub struct SwatchStyle {
    /// The palette resolving [`SwatchColor`] slots.
    pub palette: StaticPalette<SwatchColor, f64>,
    /// The rim's stroke width.
    pub rim_width: Pixels<f64>,
    /// The swatch's inset inside the icon bounds.
    pub inset: Pixels<f64>,
}

impl SwatchStyle {
    /// `slot`'s resolved color: this style's palette first, the
    /// built-in palette as fallback for empty slots.
    pub fn color(&self, slot: SwatchColor) -> Color<f64> {
        self.palette.get_or(&slot, default_swatch_color(slot))
    }
}

impl Default for SwatchStyle {
    fn default() -> Self {
        Self {
            palette: default_swatch_palette(),
            rim_width: Pixels::new(1.5),
            inset: Pixels::new(4.0),
        }
    }
}
