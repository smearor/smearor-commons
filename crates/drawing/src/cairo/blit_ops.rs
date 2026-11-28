//! [`BlitOps`] for [`CairoTarget`] — the buffer becomes an
//! `ImageSurface`, painted at `dest` with a scale.

use crate::cairo::CairoTarget;
use crate::cairo::image_surface_from_buffer;
use crate::ops::BlitOps;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

impl BlitOps for CairoTarget {
    /// Converts `source` via [`image_surface_from_buffer`] (the
    /// established premultiply path) and paints it scaled to `dest`.
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Self::Error> {
        if dest.is_degenerate() || source.size().x == 0 || source.size().y == 0 {
            return Ok(());
        }
        let surface = image_surface_from_buffer(source).map_err(|error| match error {
            crate::cairo::DrawingError::Cairo(error) => error,
            _other => cairo::Error::InvalidFormat, // bridging failures have no status analogue
        })?;
        let (sx, sy) = (dest.width() / f64::from(source.size().x), dest.height() / f64::from(source.size().y));
        self.ctx.save()?;
        self.ctx.translate(dest.min.x, dest.min.y);
        self.ctx.scale(sx, sy);
        self.ctx.set_source_surface(&surface, 0.0, 0.0)?;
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
        source.fill_background(Color::<f64>::new(1.0, 0.0, 0.0)).unwrap();
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).unwrap();
        let ctx = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&ctx, Size::new(8, 8));
            target
                .draw_buffer(&source, Rect::new(Vec2::<Pixels>::new(4.0, 0.0), Vec2::<Pixels>::new(4.0, 4.0)))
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
