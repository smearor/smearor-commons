//! Rasterized glyph bitmap cache — `OutlinedGlyph::draw` re-rasterizes
//! the same curves every frame; the coverage grid is stable per
//! (glyph, scale, sub-pixel position, font metrics), so it's cached
//! thread-locally and blitted instead of re-rasterized.

use ab_glyph::GlyphId;
use ab_glyph::OutlinedGlyph;
use ahash::AHashMap;
use std::cell::RefCell;
use std::rc::Rc;

/// Maximum cached bitmaps — a `clear()` on overflow keeps the cache
/// bounded; UI glyph sets are small and stable, so eviction is rare.
const GLYPH_BITMAP_CACHE_CAP: usize = 2048;

/// A glyph's rasterized coverage grid — `width × height` row-major
/// cells matching `OutlinedGlyph::draw`'s output. `f32` coverages (not
/// quantized `u8`) keep blends byte-identical to the uncached path.
pub(crate) struct GlyphBitmap {
    /// Grid width in pixels — `px_bounds().width()` truncated like `draw`.
    pub width: u32,
    /// Grid height in pixels.
    pub height: u32,
    /// Row-major coverage cells, `width * height` entries in `0.0..=1.0`.
    pub coverage: Vec<f32>,
}

/// Rasterization identity of a glyph — id + scale + the sub-pixel pen
/// offset (integer pen shifts only move `px_bounds`, not the grid),
/// plus the bounds-derived bearings as a font fingerprint: glyph ids
/// are font-local, so the key must carry font identity.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct GlyphKey {
    id: GlyphId,
    scale_x: u32,
    scale_y: u32,
    pen_fract_x: u32,
    pen_fract_y: u32,
    bearing_x: u32,
    bearing_y: u32,
}

thread_local! {
    /// Coverage grids keyed by [`GlyphKey`] — `Rc` so callers don't
    /// hold the map borrow while blending into the frame.
    static GLYPH_BITMAP_CACHE: RefCell<AHashMap<GlyphKey, Rc<GlyphBitmap>>> = RefCell::new(AHashMap::new());
}

/// Cache key for an outlined glyph — the sub-pixel pen position is
/// what the rasterizer actually sees; bearings (bounds minus pen)
/// fingerprint the font's metrics for the id.
fn key(outline: &OutlinedGlyph) -> GlyphKey {
    let glyph = outline.glyph();
    let bounds = outline.px_bounds();
    let fract = |v: f32| {
        let f = v.fract();
        (if f < 0.0 { f + 1.0 } else { f }).to_bits()
    };
    GlyphKey {
        id: glyph.id,
        scale_x: glyph.scale.x.to_bits(),
        scale_y: glyph.scale.y.to_bits(),
        pen_fract_x: fract(glyph.position.x),
        pen_fract_y: fract(glyph.position.y),
        bearing_x: (bounds.min.x - glyph.position.x).to_bits(),
        bearing_y: (bounds.min.y - glyph.position.y).to_bits(),
    }
}

/// The glyph's coverage grid, rasterized once and cached — repeated
/// draws of the same glyph/scale/sub-pixel position blit the cached
/// bitmap instead of re-walking the outline curves.
pub(crate) fn glyph_bitmap(outline: &OutlinedGlyph) -> Rc<GlyphBitmap> {
    let key = key(outline);
    if let Some(bitmap) = GLYPH_BITMAP_CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return bitmap;
    }

    let bounds = outline.px_bounds();
    let (width, height) = (bounds.width() as u32, bounds.height() as u32);
    let mut coverage = vec![0.0f32; width as usize * height as usize];
    outline.draw(|x, y, cov| {
        let i = y as usize * width as usize + x as usize;
        if i < coverage.len() {
            coverage[i] = cov;
        }
    });
    let bitmap = Rc::new(GlyphBitmap { width, height, coverage });
    GLYPH_BITMAP_CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        if cache.len() >= GLYPH_BITMAP_CACHE_CAP {
            cache.clear();
        }
        cache.insert(key, Rc::clone(&bitmap));
    });
    bitmap
}
