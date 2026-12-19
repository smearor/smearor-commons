//! Shared geometry/text helpers for the widget default compositions.

use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::PxScale;
use ab_glyph::ScaleFont;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// Corner-sample count per rounded corner — a documented faceting
/// approximation; the raster target has no true round joins.
pub(crate) const CORNER_SEGMENTS: usize = 4;

/// Advance-width estimate for `text` at `font_size`: real metrics
/// via `ab_glyph` advances when a font is present, the bitmap
/// fallback's `0.6 * size` cell estimate otherwise — the same
/// heuristic the raster `draw_text` layout uses.
pub(crate) fn text_width_estimate(text: &str, font: Option<&FontVec>, font_size: Pixels<f32>) -> f32 {
    let size = font_size.as_raw();
    match font {
        Some(font) => text.chars().map(|c| font.as_scaled(PxScale::from(size)).h_advance(font.glyph_id(c))).sum(),
        None => text.chars().count() as f32 * size * 0.6,
    }
}

/// Baseline pen position that visually centers `text` horizontally on
/// `center_x`, with the baseline placed a descender-height below the
/// rect's vertical center.
pub(crate) fn centered_pen(center: Vec2<Pixels>, text: &str, font: Option<&FontVec>, font_size: Pixels<f32>) -> Vec2<Pixels, f32> {
    let width = text_width_estimate(text, font, font_size);
    Vec2::<Pixels, f32>::new((center.x - f64::from(width) / 2.0) as f32, (center.y as f32) + font_size.as_raw() * 0.35)
}
