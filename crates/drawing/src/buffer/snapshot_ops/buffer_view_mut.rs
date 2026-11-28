//! The [`SnapshotOps`] implementation for [`BufferViewMut`].
//!
//! The view may be strided — rows are repacked without padding so the
//! snapshot covers exactly the viewed region.

use crate::buffer::snapshot_ops::encode_rgba_png;
use crate::ops::SnapshotOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelFormat;
use smearor_commons_buffer::PixelFormatId;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;

impl<F: AlphaPixels> SnapshotOps for BufferViewMut<'_, F> {
    /// Packs the rows as straight-alpha RGBA — `Rgba` buffers copy
    /// raw, other formats convert through `read_pixel` — and encodes
    /// the frame as PNG.
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        let size = self.size();
        let mut packed = Vec::with_capacity(size.x as usize * size.y as usize * Rgba::BYTES_PER_PIXEL);
        for y in 0..size.y {
            if let Some(row) = self.row(Pixels::new(y)) {
                if F::ID == PixelFormatId::Rgba {
                    packed.extend_from_slice(row);
                } else {
                    for px in row.chunks_exact(F::BYTES_PER_PIXEL) {
                        packed.extend_from_slice(&F::read_pixel(px));
                    }
                }
            }
        }
        Ok(encode_rgba_png(size, &packed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::DrawPrimitiveOps;
    use smearor_commons_buffer::BufferMetadata;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_buffer::Stride;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;

    const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    fn decode_rgba(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
        let mut reader = decoder.read_info().unwrap();
        let mut out = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut out).unwrap();
        (info.width, info.height, out)
    }

    #[test]
    fn snapshot_png_starts_with_magic_header() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        assert!(buffer.snapshot_png().unwrap().starts_with(&PNG_MAGIC));
    }

    #[test]
    fn snapshot_png_roundtrips_pixels() {
        let mut buffer = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        buffer.fill_background(Color::<u8>::new_rgba(10, 200, 30, 255)).unwrap();
        let (width, height, rgba) = decode_rgba(&buffer.snapshot_png().unwrap());
        assert_eq!((width, height), (8, 8));
        assert_eq!(&rgba[0..4], &[10, 200, 30, 255]);
    }

    #[test]
    fn snapshot_png_on_strided_view_skips_padding() {
        // A 4-byte-wide pixel row stride with 8 bytes padding, viewed
        // as a 2px-wide region.
        let mut data = vec![0u8; 32];
        let metadata = BufferMetadata::new(Pixels::new(2), Pixels::new(2), Stride::new(16));
        let mut view = BufferViewMut::<Rgba>::from_raw(&mut data, metadata).unwrap();
        view.fill_background(Color::<u8>::new_rgba(255, 0, 0, 255)).unwrap();
        let (width, height, rgba) = decode_rgba(&view.snapshot_png().unwrap());
        assert_eq!((width, height), (2, 2));
        assert_eq!(rgba.len(), 2 * 2 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().all(|&px| px == [255, 0, 0, 255]));
    }

    #[test]
    fn snapshot_png_empty_target_yields_empty_vec() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(0, 0));
        assert_eq!(buffer.snapshot_png().unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn dump_png_writes_decodable_file() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(4, 4));
        let path = std::env::temp_dir().join(format!("smearor-snapshot-{}.png", std::process::id()));
        buffer.dump_png(&path).unwrap();
        let (width, height, _) = decode_rgba(&std::fs::read(&path).unwrap());
        assert_eq!((width, height), (4, 4));
        let _ = std::fs::remove_file(&path);
    }
}
