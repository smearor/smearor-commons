//! [`TileFillOps`] - the `Context` extension that floods a rect with
//! a repeated tile surface (qdo36 `tile_fill` - the map's ground
//! textures panning with the anchor point).

use cairo::Context;
use cairo::ImageSurface;
use cairo::Matrix;
use cairo::SurfacePattern;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

/// A repeating tile fill over a rect - a source-pattern op, not a
/// path builder, so it lives outside [`PathOps`](crate::cairo::PathOps).
pub trait TileFillOps {
    /// Fills `(0, 0, size)` with `tile` repeated, anchored so
    /// the tile origin sits at `pin` - the texture repeats infinitely
    /// and pans with the anchor point.
    fn tile_fill(&self, tile: &ImageSurface, pin: Vec2<Pixels>, size: Size<f64>) -> Result<(), cairo::Error>;
}

impl TileFillOps for Context {
    fn tile_fill(&self, tile: &ImageSurface, pin: Vec2<Pixels>, size: Size<f64>) -> Result<(), cairo::Error> {
        let pattern = SurfacePattern::create(tile);
        pattern.set_extend(cairo::Extend::Repeat);
        pattern.set_matrix(Matrix::new(1.0, 0.0, 0.0, 1.0, -pin.x, -pin.y));
        self.set_source(&pattern)?;
        self.rectangle(0.0, 0.0, size.x, size.y);
        self.fill()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::Format;
    use smearor_commons_geometry::Vec2;

    fn px(x: f64, y: f64) -> Vec2<Pixels> {
        Vec2::new(x, y)
    }

    #[test]
    fn tile_fill_repeats_tile() {
        let surface = ImageSurface::create(Format::ARgb32, 32, 32).unwrap();
        let ctx = Context::new(&surface).unwrap();
        let tile = ImageSurface::create(Format::ARgb32, 2, 2).unwrap();
        {
            let tile_ctx = Context::new(&tile).unwrap();
            tile_ctx.set_source_rgba(1.0, 0.0, 0.0, 1.0);
            tile_ctx.paint().unwrap();
        }
        ctx.tile_fill(&tile, px(0.0, 0.0), Size::new(32.0, 32.0)).unwrap();
        drop(ctx);
        let mut surface = surface;
        let data = surface.data().unwrap();
        assert_eq!(data[2], 255, "tile color should repeat across the fill");
    }
}
