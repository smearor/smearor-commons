//! The [`DrawTextOps`] delegation impl for `PixelBuffer<Rgba>` —
//! an owned packed buffer delegates to its packed view.

use crate::ops::DrawTextOps;
use ab_glyph::FontVec;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

impl<F: AlphaPixels> DrawTextOps for PixelBuffer<F> {
    fn draw_label(&mut self, font: Option<&FontVec>, text: &str, is_active: bool, text_color_override: Option<Color<f64>>) -> Result<(), Self::Error> {
        self.view_mut().draw_label(font, text, is_active, text_color_override)
    }

    fn draw_text_centered(
        &mut self,
        font: Option<&FontVec>,
        text: &str,
        baseline_y: Pixels<f32>,
        font_size: Pixels<f32>,
        color: impl Into<Color<u8>>,
    ) -> Result<(), Self::Error> {
        self.view_mut().draw_text_centered(font, text, baseline_y, font_size, color)
    }

    fn draw_text(
        &mut self,
        font: Option<&FontVec>,
        position: Vec2<Pixels, f32>,
        text: &str,
        font_size: Pixels<f32>,
        color: impl Into<Color<u8>>,
    ) -> Result<(), Self::Error> {
        self.view_mut().draw_text(font, position, text, font_size, color)
    }

    fn text_extent(&self, font: Option<&FontVec>, text: &str, font_size: Pixels<f32>) -> Result<Vec2<Pixels>, Self::Error> {
        Ok(crate::buffer::text_ops::measure_extent(font, text, font_size.as_raw()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_geometry::Size;

    #[test]
    fn text_extent_estimates_bitmap_fallback() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(4, 4));
        let extent = buffer.text_extent(None, "abc", Pixels::new(10.0)).unwrap();
        assert!((extent.x - 18.0).abs() < 1e-9); // 3 chars · 0.6 · 10
        assert!((extent.y - 10.0).abs() < 1e-9);
    }
}
