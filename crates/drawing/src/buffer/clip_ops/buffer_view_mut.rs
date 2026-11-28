use crate::ops::ClipOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use std::convert::Infallible;

impl<F: AlphaPixels> ClipOps for BufferViewMut<'_, F> {
    /// Ceils `bounds` to integer pixels and pushes it intersected
    /// with the effective clip — the stack lives on the view.
    fn push_clip(&mut self, bounds: Rect<Pixels>) -> Result<(), Infallible> {
        self.push_clip(bounds.to_i32_ceil());
        Ok(())
    }

    fn pop_clip(&mut self) -> Result<(), Infallible> {
        self.pop_clip();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::DrawPrimitiveOps;
    use crate::ops::FillRect;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    #[test]
    fn push_clip_confines_drawing() {
        let mut buffer = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        buffer.push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(2.0, 2.0), Vec2::<Pixels>::new(4.0, 4.0)).to_i32_ceil());
        buffer
            .view_mut()
            .fill_rect(FillRect::new(
                Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)),
                Color::<f64>::new(1.0, 1.0, 1.0),
                1.0,
            ))
            .unwrap();
        let lit = |x: usize, y: usize| buffer.pixels()[(y * 8 + x) * 4 + 3] != 0;
        assert!(lit(3, 3));
        assert!(lit(5, 5));
        assert!(!lit(0, 0));
        assert!(!lit(6, 6)); // clip max is exclusive
        assert!(!lit(7, 7));
    }

    #[test]
    fn nested_clips_intersect_and_pop_restores() {
        let mut buffer = PixelBuffer::<Rgba>::new(Size::new(8, 8));
        buffer.push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(6.0, 6.0)).to_i32_ceil());
        buffer.push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(4.0, 0.0), Vec2::<Pixels>::new(4.0, 8.0)).to_i32_ceil());
        buffer
            .view_mut()
            .fill_rect(FillRect::new(
                Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)),
                Color::<f64>::new(1.0, 1.0, 1.0),
                1.0,
            ))
            .unwrap();
        let lit = |x: usize, y: usize| buffer.pixels()[(y * 8 + x) * 4 + 3] != 0;
        assert!(lit(5, 5)); // inside the 4..6 ∩ 0..6 intersection
        assert!(!lit(2, 2)); // outside the second clip
        assert!(!lit(6, 6)); // outside the first clip

        buffer.pop_clip();
        buffer.push_clip(Rect::<Pixels>::new(Vec2::<Pixels>::new(7.0, 7.0), Vec2::<Pixels>::new(1.0, 1.0)).to_i32_ceil());
        // After the pop the first clip (0..6) is effective again — a
        // fresh push at 7..8 intersects to nothing.
        buffer
            .view_mut()
            .fill_rect(FillRect::new(
                Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(8.0, 8.0)),
                Color::<f64>::new(1.0, 1.0, 1.0),
                1.0,
            ))
            .unwrap();
        let lit = |x: usize, y: usize| buffer.pixels()[(y * 8 + x) * 4 + 3] != 0;
        assert!(!lit(7, 7));
    }
}
