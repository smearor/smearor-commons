use crate::buffer::blit_ops::blit_into_view;
use crate::ops::BlitOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use std::convert::Infallible;

impl<F: AlphaPixels> BlitOps for BufferViewMut<'_, F> {
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Infallible> {
        blit_into_view(self, source, dest)
    }
}
