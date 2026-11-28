//! The [`BlitOps`] capability trait — drawing a rastered buffer into
//! a target.
//!
//! The write-side mirror of [`SnapshotOps`](crate::ops::SnapshotOps):
//! `SnapshotOps` reads pixels out, `BlitOps` composites a
//! [`PixelBuffer`] back in — bitmap art, consumer-side offscreen
//! caches, embedded glyphs. Deliberately outside
//! [`DrawOps`](crate::ops::DrawOps): no widget default needs it.

use crate::ops::DrawBackend;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// Draws a [`PixelBuffer`] into the target, scaled to `dest`.
///
/// Raster backends nearest-neighbor-scale and source-over blend;
/// cairo maps to `set_source_surface` + a scale paint. When the
/// destination size equals the source size the blit is a 1:1 copy.
pub trait BlitOps: DrawBackend {
    /// Composites `source` into `dest`, scaling when the extents
    /// differ.
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Self::Error>;
}

impl<T: BlitOps + ?Sized> BlitOps for &mut T {
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Self::Error> {
        (**self).draw_buffer(source, dest)
    }
}
