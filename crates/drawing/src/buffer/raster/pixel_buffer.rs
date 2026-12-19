//! The `RasterOps` delegation impl for `PixelBuffer<Rgba>` — an owned
//! packed buffer delegates to its packed view.

use crate::buffer::raster::RasterOps;
use ab_glyph::FontVec;
use ab_glyph::Glyph;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

impl<F: AlphaPixels> RasterOps for PixelBuffer<F> {
    fn draw_glyph(&mut self, font: &FontVec, glyph: &Glyph, color: Color<u8>) {
        self.view_mut().draw_glyph(font, glyph, color);
    }

    fn draw_text_bitmap(&mut self, text: &str, is_active: bool) {
        self.view_mut().draw_text_bitmap(text, is_active);
    }

    fn blend_scanned(&mut self, bounds: Rect<Pixels, i32>, color: Color<f64>, alpha: impl Into<Alpha>, shape: impl Fn(&Vec2<Pixels, f64>) -> bool + Sync) {
        self.view_mut().blend_scanned(bounds, color, alpha, shape);
    }

    fn blend_spans(&mut self, bounds: Rect<Pixels, i32>, polygon: &Polygon<Pixels>, color: Color<f64>, alpha: impl Into<Alpha>) {
        self.view_mut().blend_spans(bounds, polygon, color, alpha);
    }

    fn blend_sector(&mut self, bounds: Rect<Pixels, i32>, annulus: &Annulus<Pixels>, arc: Arc, color: Color<f64>, alpha: impl Into<Alpha>) {
        self.view_mut().blend_sector(bounds, annulus, arc, color, alpha);
    }

    fn blend_band(&mut self, bounds: Rect<Pixels, i32>, segment: &Segment<Pixels>, half: Pixels<f64>, caps: bool, color: Color<f64>, alpha: impl Into<Alpha>) {
        self.view_mut().blend_band(bounds, segment, half, caps, color, alpha);
    }
}
