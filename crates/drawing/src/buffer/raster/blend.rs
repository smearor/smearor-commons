//! Shared pixel compositing for the raster backend.

use smearor_commons_buffer::PixelFormat;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;

/// Blend `color` onto the pixel at byte `idx` with source-over
/// compositing; `alpha` composes with the color's own alpha channel.
/// Shared by the primitive-shape scans in `primitive_ops`/`progress_ops`.
pub(in crate::buffer) fn blend_pixel(pixels: &mut [u8], idx: usize, color: Color<u8>, alpha: Alpha) {
    let alpha = Alpha::from(color.a) * f64::from(alpha);
    if !alpha.is_transparent() {
        let pixel = &mut pixels[idx..idx + Rgba::BYTES_PER_PIXEL];
        let [r, g, b, a] = Rgba::read_pixel(pixel);
        let blended = color.alpha_over(&Color::<u8>::new_rgba(r, g, b, a), alpha);
        Rgba::write_pixel(pixel, blended.r, blended.g, blended.b, blended.a);
    }
}

/// Writes `width_px` pixels of `color` at `alpha` starting at byte
/// `at` — direct `write_pixel` per pixel when the composed alpha is
/// fully opaque, `blend_pixel` when translucent. The row-fill shared
/// by the scanline fills (`blend_spans`, `blend_sector`).
pub(in crate::buffer) fn write_span(pixels: &mut [u8], at: usize, width_px: usize, color: Color<u8>, alpha: Alpha) {
    if width_px == 0 {
        return;
    }
    if (Alpha::from(color.a) * f64::from(alpha)).is_opaque() {
        for chunk in pixels[at..at + width_px * Rgba::BYTES_PER_PIXEL].as_chunks_mut::<{ Rgba::BYTES_PER_PIXEL }>().0 {
            Rgba::write_pixel(chunk, color.r, color.g, color.b, color.a);
        }
    } else {
        for x in 0..width_px {
            blend_pixel(pixels, at + x * Rgba::BYTES_PER_PIXEL, color, alpha);
        }
    }
}
