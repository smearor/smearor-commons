//! [`BlitOps`](crate::ops::BlitOps) implementations for the raster
//! backends — nearest-neighbor scale plus source-over blend.

mod buffer_view_mut;
mod pixel_buffer;

use crate::buffer::raster::blend_pixel;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use std::convert::Infallible;

/// Blits `source` into `view` at `dest`, nearest-neighbor-scaled and
/// clipped by the view's effective clip — the shared core both
/// raster impls delegate to.
pub(crate) fn blit_into_view<F: AlphaPixels>(view: &mut BufferViewMut<'_, F>, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Infallible> {
    let mut bounds = dest.to_i32_ceil();
    let view_size = view.size();
    let full = Rect::<Pixels, i32>::new(
        smearor_commons_geometry::Vec2::<Pixels, i32>::new(0, 0),
        smearor_commons_geometry::Vec2::<Pixels, i32>::new(view_size.x as i32, view_size.y as i32),
    );
    bounds = bounds.intersection(&full).unwrap_or_default();
    if let Some(clip) = view.clip_bounds() {
        bounds = bounds.intersection(&clip).unwrap_or_default();
    }
    if bounds.size.x <= 0 || bounds.size.y <= 0 || source.size().x == 0 || source.size().y == 0 || dest.is_degenerate() {
        return Ok(());
    }
    let (src_w, src_h) = (source.size().x as usize, source.size().y as usize);
    let stride = view.stride().as_usize();
    let pixels = view.data_mut();
    for y in bounds.min.y..bounds.max().y {
        for x in bounds.min.x..bounds.max().x {
            // Map back into source space — the point's offset inside
            // dest, scaled to the source extent.
            let sx = ((x as f64 - dest.min.x) / dest.width() * src_w as f64) as usize;
            let sy = ((y as f64 - dest.min.y) / dest.height() * src_h as f64) as usize;
            let offset = (sy.min(src_h - 1) * src_w + sx.min(src_w - 1)) * 4;
            let Some(sample) = source.pixels().get(offset..offset + 4) else {
                continue;
            };
            let color = Color::<u8>::new_rgba(sample[0], sample[1], sample[2], sample[3]);
            let idx = y as usize * stride + x as usize * F::BYTES_PER_PIXEL;
            blend_pixel::<F>(pixels, idx, color, Alpha::OPAQUE);
        }
    }
    Ok(())
}
