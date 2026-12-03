//! `GlyphAtlas` - the glyph texture `matrix.frag` samples.
//!
//! Rasterizes the configured `GlyphSet` into an 8x8-cell grayscale
//! atlas via `ab_glyph` (commons-font helpers position each glyph).
//! When no usable font file is available (param `font` unset and no
//! system match), a procedural 5x7-pixelmark fallback still yields
//! legible "glyph" cells.

use crate::gl::effects::matrix::GlyphSet;
use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::PxScale;
use ab_glyph::ScaleFont;
use smearor_commons_font::centered_glyph;
use smearor_commons_font::glyph_fit_scale;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// Atlas grid: 8x8 = 64 glyph cells.
pub const ATLAS_CELLS: u32 = 8;

/// One cell's edge in pixels.
pub const CELL_PX: u32 = 64;

/// Candidate monospace fonts probed when `font` is empty.
const FALLBACK_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
];

/// The characters `ascii`/`katakana` rasterize (exactly 64 cells
/// each - the katakana set pads with digits and operators).
const ASCII_SET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$";
const KATAKANA_SET: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝﾞﾟﾠ0123456789<>*+=ﾟ";

/// CPU-side grayscale atlas; `init_gl` uploads it as an R8 texture.
pub struct GlyphAtlas {
    /// Row-major luminance, `CELL_PX * ATLAS_CELLS` squared.
    pub pixels: Vec<u8>,
}

impl GlyphAtlas {
    /// Rasterizes `glyph_set`; `font_path` empty probes
    /// [`FALLBACK_FONTS`], and any load failure falls back to the
    /// procedural mark set so the effect never dies on a missing
    /// font.
    pub fn build(glyph_set: GlyphSet, font_path: &str) -> Self {
        let side = (CELL_PX * ATLAS_CELLS) as usize;
        let mut pixels = vec![0u8; side * side];
        let glyphs: Vec<char> = match glyph_set {
            GlyphSet::Ascii => ASCII_SET.chars().collect(),
            GlyphSet::Katakana => KATAKANA_SET.chars().collect(),
        };
        match load_font(font_path) {
            Some(font) => rasterize(&font, &glyphs, &mut pixels),
            None => procedural(&glyphs, &mut pixels),
        }
        Self { pixels }
    }
}

/// Loads the first usable font file (`font_path` first, then the
/// [`FALLBACK_FONTS`] probe list).
fn load_font(font_path: &str) -> Option<FontVec> {
    let paths: Vec<&str> = if font_path.is_empty() { FALLBACK_FONTS.to_vec() } else { vec![font_path] };
    for path in paths {
        if let Ok(bytes) = std::fs::read(path)
            && let Ok(font) = FontVec::try_from_vec(bytes)
        {
            return Some(font);
        }
    }
    None
}

/// Rasterizes `glyphs` into the atlas, one `CELL_PX` cell each.
/// Per glyph, `glyph_fit_scale` solves the em scale for 80% of the
/// cell edge and `centered_glyph` lands its bounds center on the
/// cell center.
fn rasterize(font: &FontVec, glyphs: &[char], pixels: &mut [u8]) {
    let side = (CELL_PX * ATLAS_CELLS) as usize;
    let scaled = font.as_scaled(PxScale::from(16.0));
    for (index, ch) in glyphs.iter().enumerate() {
        let cell_x = (index as u32 % ATLAS_CELLS) * CELL_PX;
        let cell_y = (index as u32 / ATLAS_CELLS) * CELL_PX;
        let glyph_id = scaled.glyph_id(*ch);
        let scale = PxScale::from(glyph_fit_scale(font, glyph_id, Pixels::new(CELL_PX as f32 * 0.8)).as_raw());
        let center = Vec2::<Pixels, f32>::new(cell_x as f32 + CELL_PX as f32 / 2.0, cell_y as f32 + CELL_PX as f32 / 2.0);
        let Some(outlined) = font.outline_glyph(centered_glyph(font, glyph_id, scale, center)) else {
            continue;
        };
        let bounds = outlined.px_bounds();
        outlined.draw(|x, y, coverage| {
            let px = bounds.min.x as i32 + x as i32;
            let py = bounds.min.y as i32 + y as i32;
            if px >= 0 && py >= 0 && px < side as i32 && py < side as i32 {
                let slot = &mut pixels[py as usize * side + px as usize];
                *slot = (*slot).max((coverage * 255.0) as u8);
            }
        });
    }
}

/// Procedural fallback: 5x7 block patterns derived from the
/// character index (no font needed, still reads as "glyphs").
fn procedural(glyphs: &[char], pixels: &mut [u8]) {
    let side = (CELL_PX * ATLAS_CELLS) as usize;
    for (index, _ch) in glyphs.iter().enumerate() {
        let cell_x = (index as u32 % ATLAS_CELLS) * CELL_PX;
        let cell_y = (index as u32 / ATLAS_CELLS) * CELL_PX;
        let mut bits: u64 = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for row in 0..7u32 {
            for col in 0..5u32 {
                bits ^= bits << 13;
                bits ^= bits >> 7;
                bits ^= bits << 17;
                let on = (bits >> 63) & 1 == 1;
                if !on {
                    continue;
                }
                let bx = cell_x + 6 + col * 10;
                let by = cell_y + 4 + row * 8;
                for dy in 0..7u32 {
                    for dx in 0..9u32 {
                        let px = bx + dx;
                        let py = by + dy;
                        pixels[py as usize * side + px as usize] = 220;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Total lit pixels per glyph cell.
    fn cell_fill(pixels: &[u8], index: usize) -> usize {
        let side = (CELL_PX * ATLAS_CELLS) as usize;
        let cell_x = (index as u32 % ATLAS_CELLS) * CELL_PX;
        let cell_y = (index as u32 / ATLAS_CELLS) * CELL_PX;
        let mut lit = 0;
        for y in 0..CELL_PX {
            for x in 0..CELL_PX {
                if pixels[(cell_y + y) as usize * side + (cell_x + x) as usize] > 0 {
                    lit += 1;
                }
            }
        }
        lit
    }

    #[test]
    fn every_cell_has_ink() {
        let atlas = GlyphAtlas::build(GlyphSet::Ascii, "");
        // All 64 cells rasterize - via font when found, procedural
        // otherwise; either way no cell stays empty.
        for index in 0..64 {
            assert!(cell_fill(&atlas.pixels, index) > 0, "cell {index} empty");
        }
    }

    #[test]
    fn cells_are_distinct() {
        let atlas = GlyphAtlas::build(GlyphSet::Ascii, "");
        assert_ne!(cell_fill(&atlas.pixels, 10), cell_fill(&atlas.pixels, 11));
    }
}
