//! Pad palette and the font/icon helpers the scenes share.

use ab_glyph::FontVec;
use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;
use smearor_commons_drawing::TileIcon;
use smearor_commons_drawing::TileText;

palette_definition! {
    /// The semantic color slots of the pad sheet.
    pub enum PadColor {
        /// Key bezel at rest.
        KeyBg => "key bg",
        /// Key bezel while pressed.
        KeyPressBg => "key press bg",
        /// Sheet background between the keys.
        SheetBg => "sheet bg",
        /// Accent for active/enabled elements.
        Accent => "accent",
        /// Primary text/icon color.
        Text => "text",
        /// Secondary/dimmed content.
        Dim => "dim",
        /// Empty track behind fills.
        Track => "track",
        /// Warm accent for the sparkline.
        Warn => "warn",
        /// Ink on the badge disc.
        BadgeInk => "badge ink",
        /// Badge disc fill.
        BadgeBg => "badge bg",
        /// Hover overlay tint.
        Hover => "hover"
    }
}

/// The pad palette — `static_palette!` keeps it allocation-free.
static PALETTE: StaticPalette<PadColor, f64> = static_palette! {
    PadColor::KeyBg => Color::<f64>::new(0.07, 0.07, 0.09),
    PadColor::KeyPressBg => Color::<f64>::new(0.13, 0.14, 0.17),
    PadColor::SheetBg => Color::<f64>::new(0.02, 0.02, 0.03),
    PadColor::Accent => Color::<f64>::new(0.38, 0.68, 0.98),
    PadColor::Text => Color::<f64>::new(0.94, 0.94, 0.94),
    PadColor::Dim => Color::<f64>::new(0.55, 0.55, 0.58),
    PadColor::Track => Color::<f64>::new(0.16, 0.16, 0.18),
    PadColor::Warn => Color::<f64>::new(0.95, 0.55, 0.25),
    PadColor::BadgeInk => Color::<f64>::new(0.98, 0.72, 0.72),
    PadColor::BadgeBg => Color::<f64>::new(0.45, 0.10, 0.14),
    PadColor::Hover => Color::<f64>::new(1.0, 1.0, 1.0),
};

/// Palette lookup — the palette is complete by construction; the
/// fallback keeps `get_or` non-panicking if a slot is ever dropped.
pub fn color(slot: PadColor) -> Color<f64> {
    PALETTE.get_or(&slot, Color::<f64>::BLACK)
}

/// The embedded label font, Nerd-Fallback applied.
pub fn label() -> &'static FontVec {
    label_font().or_else(nerd_font).expect("nerd font embedded")
}

/// Resolves a `nf-*` icon name to its codepoint.
pub fn icon(name: &str) -> char {
    NerdFonts::codepoint(name).map(|c| c.as_char()).unwrap_or('?')
}

/// Icon slot tinted `ACCENT` when `active`, `TEXT` otherwise.
pub fn tile_icon(name: &str, active: bool) -> TileIcon<'static> {
    TileIcon::new(icon(name))
        .with_font(nerd_font().expect("nerd font embedded"))
        .with_color(if active { color(PadColor::Accent) } else { color(PadColor::Text) })
}

/// Primary line slot.
pub fn line(text: &str) -> TileText<'_> {
    TileText::new(text, color(PadColor::Text)).with_font(label())
}

/// Dimmed line slot.
pub fn dim(text: &str) -> TileText<'_> {
    TileText::new(text, color(PadColor::Dim)).with_font(label())
}
