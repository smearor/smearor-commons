//! The `RasterOps` implementation for `BufferViewMut`.

use crate::buffer::raster::RasterOps;
use crate::buffer::raster::blend_pixel;
use crate::ops::DrawTarget;
use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::Glyph;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelFormat;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

impl RasterOps for BufferViewMut<'_, Rgba> {
    /// Draw a single glyph onto the view with alpha blending.
    fn draw_glyph(&mut self, font: &FontVec, glyph: &Glyph, color: Color<u8>) {
        let size = self.size();
        let stride = self.stride().as_usize();
        let clip = Rect::new(Vec2::<Pixels, i32>::default(), size.to_i32().with_unit());
        let pixels = self.data_mut();
        if let Some(outline) = font.outline_glyph(glyph.clone()) {
            let bounds: Rect<Pixels, f32> = outline.px_bounds().into();
            let pos: Vec2<Pixels, i32> = bounds.min.to_i32_round();

            outline.draw(|gx, gy, coverage| {
                let p = pos + Vec2::<Pixels, i32>::new(gx as i32, gy as i32);
                if clip.contains(&p) {
                    let idx = p.y as usize * stride + p.x as usize * Rgba::BYTES_PER_PIXEL;
                    blend_pixel(pixels, idx, color, Alpha::new(f64::from(coverage)));
                }
            });
        }
    }

    /// Simple bitmap text renderer used when no font is available.
    fn draw_text_bitmap(&mut self, text: &str, is_active: bool) {
        let size = self.size();
        let color = self.default_text_color(is_active);
        let stride = self.stride().as_usize();
        let pixels = self.data_mut();
        let char_w = 6u32;
        let char_h = 8u32;
        let text_size = Vec2::new(text.len() as u32 * char_w, char_h);
        let start = size.saturating_sub(text_size) / 2;

        for (i, _ch) in text.chars().enumerate() {
            let x = start.x + i as u32 * char_w;
            for dy in 0..char_h {
                for dx in 0..char_w {
                    if x + dx < size.x && start.y + dy < size.y {
                        let idx = (start.y + dy) as usize * stride + (x + dx) as usize * Rgba::BYTES_PER_PIXEL;
                        Rgba::write_pixel(&mut pixels[idx..idx + Rgba::BYTES_PER_PIXEL], color.r, color.g, color.b, color.a);
                    }
                }
            }
        }
    }
    /// Blend `color` at `alpha` onto every pixel whose center lies in
    /// `bounds ∩ shape`, sampled at pixel centers like the other raster ops.
    fn blend_scanned(&mut self, bounds: Rect<Pixels, i32>, color: Color<f64>, alpha: impl Into<Alpha>, shape: impl Fn(&Vec2<Pixels, f64>) -> bool) {
        let size = self.size();
        let stride = self.stride().as_usize();
        // The scissor stack narrows the scan window — pixel-level, so
        // arbitrary shapes clip correctly.
        let bounds = match self.clip_bounds() {
            Some(clip) => bounds.intersection(&clip).unwrap_or_default(),
            None => bounds,
        };
        let pixels = self.data_mut();
        let color: Color<u8> = color.into();
        let alpha = alpha.into();
        let (x0, y0) = (bounds.min.x.max(0), bounds.min.y.max(0));
        let (x1, y1) = (bounds.max().x.min(size.x as i32), bounds.max().y.min(size.y as i32));

        for y in y0..y1 {
            for x in x0..x1 {
                if shape(&Vec2::<Pixels>::new(x as f64 + 0.5, y as f64 + 0.5)) {
                    let idx = y as usize * stride + x as usize * Rgba::BYTES_PER_PIXEL;
                    blend_pixel(pixels, idx, color, alpha);
                }
            }
        }
    }

    /// Even-odd scanline polygon fill: per scanline the edge/scanline
    /// crossings sort into x spans, so each covered pixel costs a span
    /// write instead of a full point-in-polygon walk — the dominant cost
    /// of `blend_scanned` on large polygons. Matches
    /// `Polygon::contains`' pixel-center, strictly-right-crossing
    /// semantics: a pixel `x` is inside iff `x + 0.5` falls in a
    /// `[crossing_2k, crossing_2k+1)` interval.
    fn blend_spans(&mut self, bounds: Rect<Pixels, i32>, polygon: &Polygon<Pixels>, color: Color<f64>, alpha: impl Into<Alpha>) {
        let bounds = match self.clip_bounds() {
            Some(clip) => match bounds.intersection(&clip) {
                Some(b) => b,
                None => return,
            },
            None => bounds,
        };
        let color: Color<u8> = color.into();
        let alpha: Alpha = alpha.into();
        let effective = Alpha::from(color.a) * f64::from(alpha);
        if effective.is_transparent() {
            return;
        }
        let size = self.size();
        let (x0, y0) = (bounds.min.x.max(0), bounds.min.y.max(0));
        let (x1, y1) = (bounds.max().x.min(size.x as i32), bounds.max().y.min(size.y as i32));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let stride = self.stride().as_usize();
        let pixels = self.data_mut();
        let opaque = effective.is_opaque();
        let mut crossings: Vec<f64> = Vec::new();
        for y in y0..y1 {
            let y_center = y as f64 + 0.5;
            crossings.clear();
            for edge in polygon.segments() {
                let (a, b) = (edge.from, edge.to);
                if (a.y > y_center) != (b.y > y_center) {
                    crossings.push(a.x + (b.x - a.x) * (y_center - a.y) / (b.y - a.y));
                }
            }
            crossings.sort_unstable_by(|l, r| l.partial_cmp(r).unwrap_or(std::cmp::Ordering::Equal));
            let row = y as usize * stride;
            for pair in crossings.as_chunks::<2>().0 {
                let span0 = ((pair[0] - 0.5).ceil() as i32).max(x0);
                let span1 = ((pair[1] - 0.5).ceil() as i32).min(x1);
                if span1 <= span0 {
                    continue;
                }
                if opaque {
                    let span = &mut pixels[row + span0 as usize * Rgba::BYTES_PER_PIXEL..row + span1 as usize * Rgba::BYTES_PER_PIXEL];
                    for chunk in span.as_chunks_mut::<{ Rgba::BYTES_PER_PIXEL }>().0 {
                        Rgba::write_pixel(chunk, color.r, color.g, color.b, color.a);
                    }
                } else {
                    for x in span0..span1 {
                        blend_pixel(pixels, row + x as usize * Rgba::BYTES_PER_PIXEL, color, alpha);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_geometry::Size;

    #[test]
    fn draw_text_bitmap_renders_pixels() {
        let mut buf = PixelBuffer::<Rgba>::new(Size::new(64, 16));
        buf.view_mut().draw_text_bitmap("AB", false);

        let non_zero = buf.pixels().as_chunks::<4>().0.iter().filter(|px| px.iter().any(|&b| b != 0)).count();
        assert!(non_zero > 0, "bitmap text should render some pixels");
    }

    #[test]
    fn draw_text_bitmap_empty_string_does_not_render() {
        let mut buf = PixelBuffer::<Rgba>::new(Size::new(32, 16));
        buf.view_mut().draw_text_bitmap("", false);

        assert!(buf.pixels().iter().all(|&p| p == 0), "no pixels should be rendered for empty string");
    }
}
