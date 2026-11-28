use crate::buffer::blit_ops::blit_into_view;
use crate::ops::BlitOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use std::convert::Infallible;

impl<F: AlphaPixels> BlitOps for PixelBuffer<F> {
    fn draw_buffer(&mut self, source: &PixelBuffer<Rgba>, dest: Rect<Pixels>) -> Result<(), Infallible> {
        blit_into_view(&mut self.view_mut(), source, dest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::DrawPrimitiveOps;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    #[test]
    fn draw_buffer_copies_pixels_one_to_one() {
        let mut source = PixelBuffer::<Rgba>::new(Size::new(4, 4));
        source.fill_background(Color::<f64>::new(1.0, 0.0, 0.0)).unwrap();
        let mut target = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        target
            .draw_buffer(&source, Rect::new(Vec2::<Pixels>::new(2.0, 2.0), Vec2::<Pixels>::new(4.0, 4.0)))
            .unwrap();
        let red_at = |x: usize, y: usize| target.pixels()[(y * 8 + x) * 4] == 255;
        assert!(red_at(3, 3));
        assert!(red_at(5, 5));
        assert!(!red_at(1, 1));
        assert!(!red_at(6, 6));
    }

    #[test]
    fn draw_buffer_scales_up() {
        let mut source = PixelBuffer::<Rgba>::new(Size::new(2, 2));
        source.fill_background(Color::<f64>::new(0.0, 1.0, 0.0)).unwrap();
        let mut target = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        target
            .draw_buffer(&source, Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)))
            .unwrap();
        // Nearest-neighbor 4x — every pixel green.
        assert!(target.pixels().as_chunks::<4>().0.iter().all(|px| px[1] == 255));
    }

    #[test]
    fn draw_buffer_respects_clip() {
        let mut source = PixelBuffer::<Rgba>::new(Size::new(4, 4));
        source.fill_background(Color::<f64>::new(0.0, 0.0, 1.0)).unwrap();
        let mut target = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        target.push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(4.0, 8.0)).to_i32_ceil());
        target
            .draw_buffer(&source, Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)))
            .unwrap();
        let blue_at = |x: usize, y: usize| target.pixels()[(y * 8 + x) * 4 + 2] == 255;
        assert!(blue_at(2, 4));
        assert!(!blue_at(6, 4)); // outside clip
    }
}
