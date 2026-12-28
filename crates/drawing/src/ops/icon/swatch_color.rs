use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;

palette_definition! {
    /// The glyph icon swatch's named color slots.
    pub enum SwatchColor {
        /// The muted face fill the glyph draws on.
        Face => "face",
        /// The rim stroke around the swatch.
        Rim => "rim"
    }
}

/// The default sRGB values of the [`SwatchColor`] slots - a muted
/// photo-face fill with a dark rim.
static DEFAULT_SWATCH_PALETTE: StaticPalette<SwatchColor, f64> = static_palette! {
    SwatchColor::Face => Color::<f64>::new(0.72, 0.76, 0.8),
    SwatchColor::Rim => Color::<f64>::new(0.1, 0.1, 0.1),
};

/// The default palette itself - [`SwatchStyle`]'s (super::SwatchStyle)
/// `Default::default` palette.
pub(super) fn default_swatch_palette() -> StaticPalette<SwatchColor, f64> {
    DEFAULT_SWATCH_PALETTE
}

/// The default palette's color for `slot` - the fallback
/// [`SwatchStyle::color`](super::SwatchStyle::color) resolves to when a
/// custom palette leaves the slot empty.
pub(super) fn default_swatch_color(slot: SwatchColor) -> Color<f64> {
    DEFAULT_SWATCH_PALETTE.get_or(&slot, Color::<f64>::BLACK)
}
