//! [`BlitOps`] for [`CairoTarget`] — the buffer becomes an
//! `ImageSurface`, painted at `dest` with a scale.

use crate::cairo::CairoTarget;
use crate::cairo::image_surface_from_buffer;
use crate::ops::BlitOps;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

impl BlitOps for CairoTarget {
    /// Converts `source` via [`image_surface_from_buffer`] (the
    /// established premultiply path) and paints it scaled to `dest`.
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Self::Error> {
        if dest.is_degenerate() || source.size().is_degenerate() {
            return Ok(());
        }
        let surface = image_surface_from_buffer(source).map_err(|error| match error {
            crate::cairo::DrawingError::Cairo(error) => error,
            _other => cairo::Error::InvalidFormat, // bridging failures have no status analogue
        })?;
        let source_size = source.size().to_f64();
        self.ctx.save()?;
        self.translate(dest.min);
        self.scale(Vec2::<()>::new(dest.width() / source_size.x, dest.height() / source_size.y));
        self.set_source_surface(&surface, Vec2::ZERO)?;
        self.ctx.paint()?;
        self.ctx.restore()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::DrawPrimitiveOps;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    #[test]
    fn draw_buffer_paints_source_at_dest() {
        let mut source = PixelBuffer::<Rgba>::new(Size::new(4, 4));
        source.fill_background(Color::<f64>::RED).unwrap();
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).unwrap();
        let ctx = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&ctx, Size::new(8, 8));
            target
                .draw_buffer(&source, Rect::new(Vec2::<Pixels>::x_axis(4.0), Vec2::<Pixels>::new(4.0, 4.0)))
                .unwrap();
        }
        drop(ctx); // release the borrow before pixel readback
        let mut surface = surface;
        let pixels = crate::cairo::pixel_buffer_from_surface(&mut surface).unwrap().pixels().to_vec();
        // BgraPremultiplied readback: B,G,R,A — red lands right of x=4.
        assert!(pixels[(2 * 8 + 6) * 4 + 2] > 200);
        assert_eq!(pixels[(2 * 8 + 1) * 4 + 2], 0);
    }
}
