//! Internal raster primitives for the buffer backend.
//!
//! `draw_glyph` rasterizes one `ab_glyph` glyph with alpha blending;
//! `draw_text_bitmap` is the fontless bitmap fallback. Kept private so
//! they stay out of the public API surface — other backends implement
//! the capability traits with their own machinery instead.

mod blend;
mod buffer_view_mut;
mod pixel_buffer;

pub(super) use blend::blend_pixel;
pub(super) use blend::for_each_row;
pub(super) use blend::write_span;

use ab_glyph::FontVec;
use ab_glyph::Glyph;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// Internal raster primitives shared by the buffer implementations of
/// the capability traits.
pub(super) trait RasterOps {
    /// Draw a single glyph onto the view with alpha blending.
    fn draw_glyph(&mut self, font: &FontVec, glyph: &Glyph, color: Color<u8>);
    /// Simple bitmap text renderer used when no font is available.
    fn draw_text_bitmap(&mut self, text: &str, is_active: bool);
    /// Blend `color` into every pixel of `bounds` whose center satisfies
    /// `shape`, clipped to `clip_bounds` and the surface — the generic
    /// scan for fills and strokes whose shape has no cheaper span form.
    fn blend_scanned(&mut self, bounds: Rect<Pixels, i32>, color: Color<f64>, alpha: impl Into<Alpha>, shape: impl Fn(&Vec2<Pixels, f64>) -> bool + Sync);
    /// Even-odd scanline polygon fill: per scanline the edge/scanline
    /// crossings sort into x spans, so each covered pixel costs a span
    /// write instead of a full point-in-polygon walk — matches
    /// `Polygon::contains`' pixel-center, strictly-right-crossing
    /// semantics.
    fn blend_spans(&mut self, bounds: Rect<Pixels, i32>, polygon: &Polygon<Pixels>, color: Color<f64>, alpha: impl Into<Alpha>);
    /// Sector scanline fill: `annulus ∩ arc` resolved per scanline —
    /// the radial span needs `sqrt` once per row and the direction is
    /// monotonic along a scanline, so ray-crossing boundaries plus a
    /// midpoint probe per piece replace a per-pixel `atan2`+`sqrt`.
    /// `Arc::FULL` skips the angular phase, making this the shared
    /// path for circles, ring bands and pie sectors alike.
    fn blend_sector(&mut self, bounds: Rect<Pixels, i32>, annulus: &Annulus<Pixels>, arc: Arc, color: Color<f64>, alpha: impl Into<Alpha>);
    /// Segment stroke band — `caps = true` fills the capsule
    /// `distance ≤ half` (stroke joints), `caps = false` fills only the
    /// perpendicular window `interior_distance ≤ half` (square caps).
    /// Per scanline the band is one x interval solved from linear
    /// inequalities; `sqrt` runs once per row on the caps, not per pixel.
    fn blend_band(&mut self, bounds: Rect<Pixels, i32>, segment: &Segment<Pixels>, half: Pixels<f64>, caps: bool, color: Color<f64>, alpha: impl Into<Alpha>);
}
