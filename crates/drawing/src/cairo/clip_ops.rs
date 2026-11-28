//! [`ClipOps`] for [`CairoTarget`] — mapped to cairo's native
//! `save`/`clip`/`restore` stack.

use crate::cairo::CairoTarget;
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
}
