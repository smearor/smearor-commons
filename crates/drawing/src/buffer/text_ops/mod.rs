//! The [`DrawTextOps] implementations for the buffer targets.
//!
//! One file per target type: [`buffer_view_mut`] holds the label and centered-text
//! raster logic plus tests, [`pixel_buffer`] the delegation impl for
//! the owned packed buffer.

mod buffer_view_mut;
mod pixel_buffer;

use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::PxScale;
use ab_glyph::ScaleFont;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// `(advance_width, height)` of `text` at `font_size`: real metrics
/// via `ab_glyph` (advance sum + ascent/descent) when a font is
/// present, the bitmap fallback's `0.6 · size` cell estimate
/// otherwise — the same heuristic the raster `draw_text` layout uses.
fn measure_extent(font: Option<&FontVec>, text: &str, font_size: f32) -> Vec2<Pixels> {
    match font {
        Some(font) => {
            let scaled = font.as_scaled(PxScale::from(font_size));
            let width = text.chars().map(|c| scaled.h_advance(font.glyph_id(c))).sum::<f32>();
            let height = scaled.ascent() - scaled.descent();
            Vec2::<Pixels>::new(f64::from(width), f64::from(height))
        }
        None => Vec2::<Pixels>::new(text.chars().count() as f64 * f64::from(font_size) * 0.6, f64::from(font_size)),
    }
}
