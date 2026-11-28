//! The [`SnapshotOps`] implementation for [`PixelBuffer`].
//!
//! The owned buffer is always packed — `pixels()` encodes directly.

use crate::buffer::snapshot_ops::encode_rgba_png;
use crate::ops::SnapshotOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::PixelFormatId;

impl<F: AlphaPixels> SnapshotOps for PixelBuffer<F> {
    /// Encodes the packed frame as straight-alpha RGBA PNG — `Rgba`
    /// buffers copy raw, other formats convert through `read_pixel`.
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        if F::ID == PixelFormatId::Rgba {
            return Ok(encode_rgba_png(self.size(), self.pixels()));
        }
        let mut packed = Vec::with_capacity(self.pixels().len());
        for px in self.pixels().chunks_exact(F::BYTES_PER_PIXEL) {
            packed.extend_from_slice(&F::read_pixel(px));
        }
        Ok(encode_rgba_png(self.size(), &packed))
    }
}
