//! Shared pixel compositing for the raster backend.

use smearor_commons_buffer::PixelFormat;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;

/// Blend `color` onto the pixel at byte `idx` with source-over
/// compositing; `alpha` composes with the color's own alpha channel.
/// Shared by the primitive-shape scans in `primitive_ops`/`progress_ops`.
pub(in crate::buffer) fn blend_pixel<F: PixelFormat>(pixels: &mut [u8], idx: usize, color: Color<u8>, alpha: Alpha) {
    let alpha = Alpha::from(color.a) * f64::from(alpha);
    if !alpha.is_transparent() {
        let pixel = &mut pixels[idx..idx + F::BYTES_PER_PIXEL];
        let [r, g, b, a] = F::read_pixel(pixel);
        let blended = color.alpha_over(&Color::<u8>::new_rgba(r, g, b, a), alpha);
        F::write_pixel(pixel, blended.r, blended.g, blended.b, blended.a);
    }
}

/// Writes `width_px` pixels of `color` at `alpha` starting at byte
/// `at` — direct `write_pixel` per pixel when the composed alpha is
/// fully opaque, `blend_pixel` when translucent. The row-fill shared
/// by the scanline fills (`blend_spans`, `blend_sector`).
pub(in crate::buffer) fn write_span<F: PixelFormat>(pixels: &mut [u8], at: usize, width_px: usize, color: Color<u8>, alpha: Alpha) {
    if width_px == 0 {
        return;
    }
    if (Alpha::from(color.a) * f64::from(alpha)).is_opaque() {
        for chunk in pixels[at..at + width_px * F::BYTES_PER_PIXEL].chunks_exact_mut(F::BYTES_PER_PIXEL) {
            F::write_pixel(chunk, color.r, color.g, color.b, color.a);
        }
    } else {
        for x in 0..width_px {
            blend_pixel::<F>(pixels, at + x * F::BYTES_PER_PIXEL, color, alpha);
        }
    }
}

/// Runs `row` once per scanline `y0..y1`, each call on that row's own
/// `&mut [u8]` — rows are independent spans of the buffer, so with the
/// `rayon` feature they fan out onto the work-stealing pool. The row
/// math is identical either way, so output stays byte-identical.
/// `cols` is the scan window's pixel width — parallelism pays off only
/// when the estimated pixel work beats the pool's dispatch cost, so
/// small damage-union windows stay on the sequential loop.
pub(in crate::buffer) fn for_each_row(pixels: &mut [u8], stride: usize, y0: i32, y1: i32, cols: i32, row: impl Fn(&mut [u8], i32) + Sync) {
    #[cfg(feature = "rayon")]
    {
        use rayon::prelude::IndexedParallelIterator;
        use rayon::prelude::ParallelIterator;
        use rayon::prelude::ParallelSliceMut;
        let rows = (y1 - y0).max(0) as usize;
        // Coarse bands, not per-row tasks — dispatch on a single
        // scanline costs more than the span math on small windows.
        if rows * cols.max(0) as usize >= 1 << 18 {
            let band = (rows / (rayon::current_num_threads() * 4)).clamp(8, 64);
            let end = (y1 as usize * stride).min(pixels.len());
            pixels[y0 as usize * stride..end]
                .par_chunks_mut(stride * band)
                .enumerate()
                .for_each(|(bi, band_slice)| {
                    for (ri, slice) in band_slice.chunks_mut(stride).enumerate() {
                        row(slice, y0 + (bi * band + ri) as i32);
                    }
                });
            return;
        }
    }
    let _ = cols;
    for y in y0..y1 {
        row(&mut pixels[y as usize * stride..], y);
    }
}
