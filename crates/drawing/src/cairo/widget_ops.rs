//! The [`DrawControlOps`] implementation for [`CairoTarget`].
//!
//! Empty impl — the trait's default compositions over the primitive
//! ops do all the work; cairo may later override individual methods
//! for a vector-fidelity pass.

use crate::cairo::CairoTarget;
use crate::ops::DrawControlOps;

impl DrawControlOps for CairoTarget {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::Button;
    use crate::ops::ButtonShape;
    use crate::ops::Callout;
    use crate::ops::Checkbox;
    use crate::ops::ControlState;
    use crate::ops::Dial;
    use crate::ops::IconButton;
    use crate::ops::IconInput;
    use crate::ops::Orientation;
    use crate::ops::Panel;
    use crate::ops::ScrollBar;
    use crate::ops::SectorButton;
    use crate::ops::SegmentedControl;
    use crate::ops::Slider;
    use crate::ops::Stepper;
    use crate::ops::Toggle;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Annulus;
    use smearor_commons_geometry::Arc;
    use smearor_commons_geometry::Circle;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    fn accent() -> Color<f64> {
        Color::<f64>::new(0.2, 0.5, 0.9)
    }

    fn bounds(x: f64, y: f64, w: f64, h: f64) -> Rect<Pixels> {
        Rect::new(Vec2::<Pixels>::new(x, y), Vec2::<Pixels>::new(w, h))
    }

    /// Renders `draw` on a fresh surface and counts non-zero bytes —
    /// the cairo analogue of the buffer-side `painted` smoke tests.
    fn painted_on_cairo(draw: impl FnOnce(&mut CairoTarget)) -> usize {
        let surface = ImageSurface::create(Format::ARgb32, 60, 60).unwrap();
        let context = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&context, Size::new(60, 60));
            draw(&mut target);
        }
        drop(context); // release the borrow before pixel readback
        let mut surface = surface;
        crate::cairo::pixel_buffer_from_surface(&mut surface)
            .unwrap()
            .pixels()
            .iter()
            .filter(|byte| **byte != 0)
            .count()
    }

    #[test]
    fn draw_panel_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_panel(Panel::new(bounds(4.0, 4.0, 52.0, 52.0), accent().fade(0.2)).with_border(accent(), Pixels::new(1.5)))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_button_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_button(Button::new(bounds(4.0, 14.0, 52.0, 32.0), "OK", ControlState::Normal, accent()))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_toggle_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_toggle(Toggle::new(
                        bounds(8.0, 16.0, 44.0, 28.0),
                        Fraction::new(0.7),
                        ControlState::Normal,
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_slider_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_slider(Slider::new(
                        bounds(4.0, 24.0, 52.0, 12.0),
                        Orientation::Horizontal,
                        Fraction::new(0.6),
                        ControlState::Normal,
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_dial_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_dial(Dial::new(
                        Circle::new(Vec2::<Pixels>::new(30.0, 30.0), 20.0),
                        Arc::new(RotationRad::new(-2.4), RotationRad::new(4.8)),
                        Fraction::new(0.5),
                        ControlState::Normal,
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                        Pixels::new(3.0),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_sector_button_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_sector_button(SectorButton::new(
                        Annulus::new(Vec2::<Pixels>::new(30.0, 30.0), 10.0, 26.0),
                        Arc::new(RotationRad::new(-1.9), RotationRad::new(2.6)),
                        "A",
                        ControlState::Normal,
                        accent(),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_checkbox_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_checkbox(Checkbox::new(bounds(14.0, 14.0, 32.0, 32.0), Fraction::ONE, ControlState::Normal, accent()))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_segmented_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_segmented(SegmentedControl::new(
                        bounds(4.0, 16.0, 52.0, 28.0),
                        Orientation::Horizontal,
                        &["A", "B"],
                        0,
                        ControlState::Normal,
                        accent(),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_stepper_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_stepper(Stepper::new(bounds(4.0, 16.0, 52.0, 28.0), 3, ControlState::Normal, accent()))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_callout_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_callout(Callout::new(
                        bounds(4.0, 4.0, 40.0, 28.0),
                        Vec2::<Pixels>::new(52.0, 52.0),
                        "Hi",
                        ControlState::Normal,
                        accent(),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_scrollbar_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_scrollbar(ScrollBar::new(
                        bounds(4.0, 24.0, 52.0, 12.0),
                        Orientation::Horizontal,
                        Fraction::new(0.4),
                        Fraction::new(0.3),
                        ControlState::Normal,
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_icon_button_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_icon_button(IconButton::new(
                        bounds(8.0, 8.0, 44.0, 44.0),
                        ButtonShape::Circle,
                        IconInput::Codepoint('*'),
                        ControlState::Normal,
                        accent(),
                    ))
                    .unwrap();
            }) > 0
        );
    }
}
