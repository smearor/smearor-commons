//! The [`SnapshotOps`] implementation for [`CairoTarget`].
//!
//! `cairo_surface_write_to_png` streams the target's surface — for
//! `ImageSurface`-backed contexts this is a direct RGBA dump; other
//! surface types report [`cairo::Error::SurfaceTypeMismatch`].

use crate::cairo::CairoTarget;
use crate::ops::SnapshotOps;

impl SnapshotOps for CairoTarget {
    /// Flushes pending drawing and streams the target surface through
    /// `cairo_surface_write_to_png`. `IoError::Io` can only originate
    /// in the destination stream — a `Vec` writer is infallible — so
    /// it maps defensively to [`cairo::Error::WriteError`].
    fn snapshot_png(&self) -> Result<Vec<u8>, Self::Error> {
        let surface = self.ctx.target();
        surface.flush();
        let mut bytes = Vec::new();
        surface.write_to_png(&mut bytes).map_err(|error| match error {
            cairo::IoError::Cairo(inner) => inner,
            cairo::IoError::Io(_) => cairo::Error::WriteError,
        })?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::DrawPrimitiveOps;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;

    const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    #[test]
    fn snapshot_png_starts_with_magic_header() {
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).expect("image surface");
        let ctx = Context::new(&surface).expect("context");
        let target = CairoTarget::new(&ctx, Size::new(8, 8));
        assert!(target.snapshot_png().unwrap().starts_with(&PNG_MAGIC));
    }

    #[test]
    fn snapshot_png_decodes_back_to_fill() {
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).expect("image surface");
        let ctx = Context::new(&surface).expect("context");
        let mut target = CairoTarget::new(&ctx, Size::new(8, 8));
        target.fill_background(Color::<u8>::new_rgba(10, 200, 30, 255)).unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(target.snapshot_png().unwrap()));
        let mut reader = decoder.read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        assert_eq!((info.width, info.height), (8, 8));
        // cairo emits an RGB PNG for fully opaque content.
        assert_eq!(&rgba[0..3], &[10, 200, 30]);
    }
}
