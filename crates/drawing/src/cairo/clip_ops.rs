//! [`ClipOps`] for [`CairoTarget`] — mapped to cairo's native
//! `save`/`clip`/`restore` stack.

use crate::cairo::CairoTarget;
use crate::cairo::path::rounded_rect_path;
use crate::ops::ClipOps;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

impl ClipOps for CairoTarget {
    /// `save` + `rectangle` + `clip` — cairo intersects with the
    /// current clip natively.
    fn push_clip(&mut self, bounds: Rect<Pixels>) -> Result<(), Self::Error> {
        let ctx = &self.ctx;
        ctx.save()?;
        ctx.new_path();
        ctx.rectangle(bounds.min.x, bounds.min.y, bounds.width(), bounds.height());
        ctx.clip();
        // `clip` keeps the rect on the current path — clear it so the
        // next op does not repaint it.
        ctx.new_path();
        Ok(())
    }

    /// `restore` — unbalanced pops surface as cairo's status error.
    fn pop_clip(&mut self) -> Result<(), Self::Error> {
        self.ctx.restore()?;
        Ok(())
    }
}

impl CairoTarget {
    /// Rounded counterpart of [`ClipOps::push_clip`] — cairo-only:
    /// the raster backends scissor on integer rect bounds. Pair with
    /// [`ClipOps::pop_clip`].
    pub fn push_rounded_clip(&mut self, bounds: Rect<Pixels>, radius: Pixels) -> Result<(), cairo::Error> {
        let ctx = &self.ctx;
        ctx.save()?;
        ctx.new_path();
        rounded_rect_path(ctx, bounds, radius);
        ctx.clip();
        ctx.new_path();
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
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    fn readback(surface: &mut ImageSurface) -> Vec<u8> {
        crate::cairo::pixel_buffer_from_surface(surface).unwrap().pixels().to_vec()
    }

    #[test]
    fn push_clip_confines_drawing() {
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).unwrap();
        let ctx = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&ctx, Size::new(8, 8));
            target
                .push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(4.0, 8.0)))
                .unwrap();
            target.fill_background(Color::<f64>::new(1.0, 1.0, 1.0)).unwrap();
            target.pop_clip().unwrap();
        }
        drop(ctx); // release the borrow before pixel readback
        let mut surface = surface;
        let pixels = readback(&mut surface);
        // BgraPremultiplied readback: B at offset 0 — left half lit,
        // right half dark.
        assert!(pixels[(4 * 8 + 2) * 4] > 200);
        assert_eq!(pixels[(4 * 8 + 6) * 4], 0);
    }

    #[test]
    fn push_rounded_clip_cuts_corners() {
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).unwrap();
        let ctx = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&ctx, Size::new(8, 8));
            target
                .push_rounded_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)), Pixels::new(3.0))
                .unwrap();
            target.fill_background(Color::<f64>::new(1.0, 1.0, 1.0)).unwrap();
            target.pop_clip().unwrap();
        }
        drop(ctx); // release the borrow before pixel readback
        let mut surface = surface;
        let pixels = readback(&mut surface);
        // Corner (0,0) sits outside the arc — cairo's clip mask is
        // antialiased, so expect a faint rim value, not exact zero;
        // the center is fully lit.
        assert!(pixels[0] < 64);
        assert!(pixels[(4 * 8 + 4) * 4] > 200);
    }
}
