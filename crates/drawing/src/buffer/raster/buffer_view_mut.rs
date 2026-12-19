//! The `RasterOps` implementation for `BufferViewMut`.

use crate::buffer::raster::RasterOps;
use crate::buffer::raster::blend_pixel;
use crate::buffer::raster::for_each_row;
use crate::buffer::raster::write_span;
use crate::ops::DrawTarget;
use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::Glyph;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

std::thread_local! {
    /// Per-row edge-crossing scratch for `blend_spans` — thread-local
    /// so the parallel row walk reuses one buffer per worker instead
    /// of sharing (or allocating per row).
    static CROSSINGS: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl<F: AlphaPixels> RasterOps for BufferViewMut<'_, F> {
    /// Draw a single glyph onto the view with alpha blending.
    fn draw_glyph(&mut self, font: &FontVec, glyph: &Glyph, color: Color<u8>) {
        let size = self.size();
        let stride = self.stride().as_usize();
        // Scissor stack ∩ canvas — the scissor alone can reach outside
        // the buffer; half-open like the scanline fills' scan-boxes.
        let canvas = Rect::new(Vec2::<Pixels, i32>::default(), size.to_i32().with_unit());
        let clip = self.clip_bounds().and_then(|c| c.intersection(&canvas)).unwrap_or(canvas);
        let pixels = self.data_mut();
        if let Some(outline) = font.outline_glyph(glyph.clone()) {
            let bounds: Rect<Pixels, f32> = outline.px_bounds().into();
            let pos: Vec2<Pixels, i32> = bounds.min.to_i32_round();
            let bitmap = crate::tech::glyph_bitmap(&outline);
            let (bw, bh) = (bitmap.width as i32, bitmap.height as i32);

            for gy in 0..bh {
                let py = pos.y + gy;
                if py < clip.min.y || py >= clip.max().y {
                    continue;
                }
                for gx in 0..bw {
                    let px = pos.x + gx;
                    let coverage = bitmap.coverage[(gy * bw + gx) as usize];
                    if px >= clip.min.x && px < clip.max().x && coverage > 0.0 {
                        let idx = py as usize * stride + px as usize * F::BYTES_PER_PIXEL;
                        blend_pixel::<F>(pixels, idx, color, Alpha::new(f64::from(coverage)));
                    }
                }
            }
        }
    }

    /// Simple bitmap text renderer used when no font is available.
    fn draw_text_bitmap(&mut self, text: &str, is_active: bool) {
        let size = self.size();
        let color = self.default_text_color(is_active);
        let stride = self.stride().as_usize();
        let canvas = Rect::new(Vec2::<Pixels, i32>::default(), size.to_i32().with_unit());
        let clip = self.clip_bounds().and_then(|c| c.intersection(&canvas)).unwrap_or(canvas);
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
                        let (px, py) = ((x + dx) as i32, (start.y + dy) as i32);
                        if px >= clip.min.x && px < clip.max().x && py >= clip.min.y && py < clip.max().y {
                            let idx = (start.y + dy) as usize * stride + (x + dx) as usize * F::BYTES_PER_PIXEL;
                            F::write_pixel(&mut pixels[idx..idx + F::BYTES_PER_PIXEL], color.r, color.g, color.b, color.a);
                        }
                    }
                }
            }
        }
    }
    /// Blend `color` at `alpha` onto every pixel whose center lies in
    /// `bounds ∩ shape`, sampled at pixel centers like the other raster ops.
    fn blend_scanned(&mut self, bounds: Rect<Pixels, i32>, color: Color<f64>, alpha: impl Into<Alpha>, shape: impl Fn(&Vec2<Pixels, f64>) -> bool + Sync) {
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

        for_each_row(pixels, stride, y0, y1, x1 - x0, |slice, y| {
            for x in x0..x1 {
                if shape(&Vec2::<Pixels>::new(x as f64 + 0.5, y as f64 + 0.5)) {
                    blend_pixel::<F>(slice, x as usize * F::BYTES_PER_PIXEL, color, alpha);
                }
            }
        });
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
        for_each_row(pixels, stride, y0, y1, x1 - x0, |slice, y| {
            let y_center = y as f64 + 0.5;
            CROSSINGS.with(|cell| {
                let mut crossings = cell.borrow_mut();
                crossings.clear();
                for edge in polygon.segments() {
                    let (a, b) = (edge.from, edge.to);
                    if (a.y > y_center) != (b.y > y_center) {
                        crossings.push(a.x + (b.x - a.x) * (y_center - a.y) / (b.y - a.y));
                    }
                }
                crossings.sort_unstable_by(|l, r| l.partial_cmp(r).unwrap_or(std::cmp::Ordering::Equal));
                for pair in crossings.as_chunks::<2>().0 {
                    let span0 = ((pair[0] - 0.5).ceil() as i32).max(x0);
                    let span1 = ((pair[1] - 0.5).ceil() as i32).min(x1);
                    if span1 <= span0 {
                        continue;
                    }
                    write_span::<F>(slice, span0 as usize * F::BYTES_PER_PIXEL, (span1 - span0) as usize, color, alpha);
                }
            });
        });
    }
    /// Sector scanline fill: `annulus ∩ arc` resolved per scanline —
    /// the radial span needs `sqrt` once per row and the direction is
    /// monotonic along a scanline, so ≤ 2 ray-crossing boundaries plus
    /// a midpoint probe per piece replace a per-pixel `atan2`+`sqrt`.
    /// `Arc::FULL` skips the angular phase, making this the shared
    /// path for circles, ring bands and pie sectors alike.
    fn blend_sector(&mut self, bounds: Rect<Pixels, i32>, annulus: &Annulus<Pixels>, arc: Arc, color: Color<f64>, alpha: impl Into<Alpha>) {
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

        let (cx, cy) = (annulus.center.x, annulus.center.y);
        let (outer2, inner2) = (annulus.outer * annulus.outer, annulus.inner * annulus.inner);
        let full = arc.width.as_f64() >= std::f64::consts::TAU;
        let rays = [arc.start.as_f64(), arc.end().as_f64()];
        const EPS: f64 = 1e-9;
        for_each_row(pixels, stride, y0, y1, x1 - x0, |slice, y| {
            let dy = y as f64 + 0.5 - cy;
            let dy2 = dy * dy;
            if dy2 > outer2 {
                return;
            }
            let xo = (outer2 - dy2).sqrt();
            let mut boundaries = [0.0; 3];
            let mut n_boundaries = 0;
            if !full {
                for &a in &rays {
                    let (sin_a, cos_a) = a.sin_cos();
                    // The boundary ray crosses this scanline at
                    // `t = dy / sin(a)` — only when it runs toward it.
                    if sin_a.abs() > EPS && dy * sin_a > 0.0 {
                        boundaries[n_boundaries] = cx + dy / sin_a * cos_a;
                        n_boundaries += 1;
                    }
                }
                if dy.abs() <= EPS {
                    // Direction jumps between 0 and PI across the
                    // center column on the middle scanline.
                    boundaries[n_boundaries] = cx;
                    n_boundaries += 1;
                }
                boundaries[..n_boundaries].sort_unstable_by(|l, r| l.partial_cmp(r).unwrap_or(std::cmp::Ordering::Equal));
            }
            // The annulus hole splits the row into two radial sides.
            let spans: [(f64, f64); 2] = if dy2 < inner2 {
                let xi = (inner2 - dy2).sqrt();
                [(cx - xo, cx - xi), (cx + xi, cx + xo)]
            } else {
                [(cx - xo, cx + xo), (0.0, -1.0)]
            };
            for (span_lo, span_hi) in spans.into_iter().filter(|s| s.1 >= s.0) {
                if full {
                    let (xs, xe) = (((span_lo - 0.5).ceil() as i32).max(x0), ((span_hi - 0.5).floor() as i32 + 1).min(x1));
                    if xe > xs {
                        write_span::<F>(slice, xs as usize * F::BYTES_PER_PIXEL, (xe - xs) as usize, color, alpha);
                    }
                    continue;
                }
                let mut prev = span_lo;
                for &boundary in boundaries[..n_boundaries]
                    .iter()
                    .filter(|&&b| b > span_lo && b < span_hi)
                    .chain(std::iter::once(&span_hi))
                {
                    if boundary <= prev {
                        continue;
                    }
                    let mid = (prev + boundary) * 0.5;
                    if arc.contains(Vec2::<Pixels>::new(mid - cx, dy).direction()) {
                        // Half-open at the shared edge: the boundary
                        // pixel belongs to the right-hand piece, so a
                        // translucent fill never blends a pixel twice.
                        let (xs, xe) = (((prev - 0.5).ceil() as i32).max(x0), ((boundary - 0.5).ceil() as i32).min(x1));
                        if xe > xs {
                            write_span::<F>(slice, xs as usize * F::BYTES_PER_PIXEL, (xe - xs) as usize, color, alpha);
                        }
                    }
                    prev = boundary;
                }
            }
        });
    }
    /// Segment stroke band — `caps = true` fills the capsule
    /// `distance ≤ half` (stroke joints), `caps = false` fills only the
    /// perpendicular window `interior_distance ≤ half` (square caps).
    /// Per scanline the band is one x interval solved from linear
    /// inequalities; `sqrt` runs once per row on the caps, not per pixel.
    fn blend_band(&mut self, bounds: Rect<Pixels, i32>, segment: &Segment<Pixels>, half: Pixels<f64>, caps: bool, color: Color<f64>, alpha: impl Into<Alpha>) {
        let half = half.as_f64();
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

        let (a, b) = (segment.from, segment.to);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len2 = dx * dx + dy * dy;
        let hlen = half * len2.sqrt();
        const EPS: f64 = 1e-9;
        for_each_row(pixels, stride, y0, y1, x1 - x0, |slice, y| {
            let ddy = y as f64 + 0.5 - a.y;
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            if len2 > EPS {
                // Perpendicular window |cross(d, p - a)| <= half * len
                // and projection window t in [0, 1] — both linear in x.
                let c = dx * ddy + dy * a.x;
                let (plo, phi) = if dy.abs() > EPS {
                    let (u, v) = ((c - hlen) / dy, (c + hlen) / dy);
                    (u.min(v), u.max(v))
                } else if c.abs() <= hlen {
                    (f64::NEG_INFINITY, f64::INFINITY)
                } else {
                    (1.0, -1.0)
                };
                let (tlo, thi) = if dx.abs() > EPS {
                    let base = ddy * dy;
                    let (u, v) = ((a.x * dx - base) / dx, (a.x * dx + len2 - base) / dx);
                    (u.min(v), u.max(v))
                } else if ddy * dy >= 0.0 && ddy * dy <= len2 {
                    (f64::NEG_INFINITY, f64::INFINITY)
                } else {
                    (1.0, -1.0)
                };
                let (rlo, rhi) = (plo.max(tlo), phi.min(thi));
                if rhi >= rlo {
                    lo = lo.min(rlo);
                    hi = hi.max(rhi);
                }
            }
            if caps {
                for e in [a, b] {
                    let ey = y as f64 + 0.5 - e.y;
                    if ey.abs() <= half {
                        let xo = (half * half - ey * ey).sqrt();
                        lo = lo.min(e.x - xo);
                        hi = hi.max(e.x + xo);
                    }
                }
            }
            if hi >= lo {
                let (xs, xe) = (((lo - 0.5).ceil() as i32).max(x0), ((hi - 0.5).floor() as i32 + 1).min(x1));
                if xe > xs {
                    write_span::<F>(slice, xs as usize * F::BYTES_PER_PIXEL, (xe - xs) as usize, color, alpha);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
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
