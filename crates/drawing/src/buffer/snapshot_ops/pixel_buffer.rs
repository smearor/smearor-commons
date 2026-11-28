//! The [`SnapshotOps`] implementation for [`PixelBuffer`].
//!
//! The owned buffer is always packed — `pixels()` encodes directly.

use crate::buffer::snapshot_ops::encode_rgba_png;
use crate::ops::SnapshotOps;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;

impl SnapshotOps for PixelBuffer<Rgba> {
    /// Encodes the packed RGBA frame as PNG.
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        Ok(encode_rgba_png(self.size(), self.pixels()))
    }
}
