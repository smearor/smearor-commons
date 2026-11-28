//! The [`SnapshotOps`] read-side capability: PNG capture of the
//! current target contents.
//!
//! `SnapshotOps` is deliberately not part of the [`crate::ops::DrawOps`]
//! umbrella: a backend without PNG support still implements the full
//! draw vocabulary, and capturing is a `&self` read where the draw
//! capabilities are `&mut self` writes. There is no default
//! composition to provide — each backend encodes natively (the `png`
//! crate over the raster targets' pixels, `cairo_surface_write_to_png`
//! for the cairo target).

use crate::ops::DrawBackend;
use std::path::Path;

/// Captures the current target contents as a PNG-encoded frame.
///
/// The raster targets (`PixelBuffer`, `BufferViewMut`) encode their
/// RGBA pixels with the `png` crate — a `BufferViewMut` captures only
/// its viewed region, padding excluded. `CairoTarget` uses
/// `cairo_surface_write_to_png`, which reports a
/// `SurfaceTypeMismatch` error on non-image surfaces.
///
/// Implemented for `&T` and `&mut T` where `T` implements it, so
/// references compose transparently like the draw capabilities do.
pub trait SnapshotOps: DrawBackend {
    /// Encodes the current target contents as a PNG image. An empty
    /// target yields an empty `Vec` — zero-dimension frames are not
    /// representable in PNG.
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error>;

    /// Writes [`snapshot_png`](Self::snapshot_png) to `path` —
    /// debugging and golden-test convenience. The filesystem step
    /// reports a plain [`std::io::Error`]; the encode step's
    /// `Self::Error` is converted into one, so dumping never requires
    /// a backend-specific I/O variant.
    fn dump_png(&self, path: impl AsRef<Path>) -> std::io::Result<()>
    where
        Self::Error: std::error::Error + Send + Sync + 'static,
    {
        let bytes = self.snapshot_png().map_err(std::io::Error::other)?;
        std::fs::write(path, bytes)
    }
}

impl<T: SnapshotOps + ?Sized> SnapshotOps for &T {
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        (**self).snapshot_png()
    }
}

impl<T: SnapshotOps + ?Sized> SnapshotOps for &mut T {
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        (**self).snapshot_png()
    }
}
