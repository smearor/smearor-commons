use crate::ops::ClipOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use std::convert::Infallible;

impl<F: AlphaPixels> ClipOps for PixelBuffer<F> {
    /// Pushes `bounds` onto the buffer's scissor stack — the next
    /// [`PixelBuffer::view_mut`] inherits it, so the draw-ops impls
    /// (which draw through fresh views) clip correctly.
    fn push_clip(&mut self, bounds: Rect<Pixels>) -> Result<(), Infallible> {
        PixelBuffer::push_clip(self, bounds.to_i32_ceil());
        Ok(())
    }

    fn pop_clip(&mut self) -> Result<(), Infallible> {
        PixelBuffer::pop_clip(self);
        Ok(())
    }
}
