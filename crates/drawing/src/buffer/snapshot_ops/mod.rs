//! The [`SnapshotOps`] implementations for the buffer targets.
//!
//! The `png` crate encodes the RGBA frame — [`buffer_view_mut`]
//! repacks strided views row by row, [`pixel_buffer`] encodes its
//! packed pixels directly. Encoding into a `Vec` cannot fail for
//! well-formed input, matching the infallible backend contract.

mod buffer_view_mut;
mod pixel_buffer;

use smearor_commons_geometry::Size;

/// Encodes `data` (`w*h*4` RGBA bytes, row-major, no padding) as a PNG
/// image. Returns an empty `Vec` for empty sizes and is otherwise
/// infallible — a `Vec` writer cannot fail and callers guarantee the
/// data covers exactly one frame.
pub(super) fn encode_rgba_png(size: Size<u32>, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if size.x == 0 || size.y == 0 {
        return out;
    }
    let mut encoder = png::Encoder::new(&mut out, size.x, size.y);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    if let Ok(mut writer) = encoder.write_header() {
        let _ = writer.write_image_data(data);
    }
    out
}
