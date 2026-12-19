//! [`ClipSizeOps`] — the `Context` extension that reports the current
//! clip extents as a [`Size`], so raster-path callers can declare a
//! [`CairoTarget`](crate::cairo::CairoTarget) without unpacking
//! `clip_extents` tuples by hand.

use cairo::Context;
use smearor_commons_geometry::Size;

/// The context's clip footprint as a [`Size`].
pub trait ClipSizeOps {
    /// The current clip extents' size — an empty size when cairo
    /// reports no valid clip.
    fn clip_size(&self) -> Size<u32>;
}

impl ClipSizeOps for Context {
    fn clip_size(&self) -> Size<u32> {
        let (min_x, min_y, max_x, max_y) = self.clip_extents().unwrap_or_default();
        Size::new((max_x - min_x).max(0.0) as u32, (max_y - min_y).max(0.0) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::Format;
    use cairo::ImageSurface;

    #[test]
    fn clip_size_reports_the_clip_extents() {
        let surface = ImageSurface::create(Format::ARgb32, 8, 8).unwrap();
        let ctx = Context::new(&surface).unwrap();
        assert_eq!(ctx.clip_size(), Size::new(8, 8));
        ctx.rectangle(2.0, 1.0, 4.0, 5.0);
        ctx.clip();
        assert_eq!(ctx.clip_size(), Size::new(4, 5));
    }
}
