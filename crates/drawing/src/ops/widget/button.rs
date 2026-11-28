//! The [`Button`] spec — labeled surface with `ControlState` and
//! optional codepoint icon.

use crate::ops::ControlState;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A clickable label surface: `bounds` geometry, `label`/`icon`
/// content, `state`-driven colors derived from `accent`.
#[derive(Debug, Clone, Copy)]
pub struct Button<'a> {
    /// Bounding box of the button surface.
    pub bounds: Rect<Pixels>,
    /// Label text; an empty string renders the icon only.
    pub label: &'a str,
    /// Label (and icon) font; `None` falls back to the backend's
    /// built-in font handling.
    pub font: Option<&'a FontVec>,
    /// Optional codepoint icon drawn at the button's left edge.
    pub icon: Option<char>,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — fill/stroke/ink derive from it.
    pub accent: Color<f64>,
    /// Corner radius in pixels; `0` draws a sharp rectangle.
    pub corner_radius: Pixels<f32>,
}

impl<'a> Button<'a> {
    /// Creates a labeled button.
    pub fn new(bounds: Rect<Pixels>, label: &'a str, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            label,
            font: None,
            icon: None,
            state,
            accent,
            corner_radius: Pixels::new(0.0),
        }
    }

    /// Sets the label/icon font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Adds a codepoint icon at the left edge.
    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Rounds the corners to `radius` pixels.
    pub fn with_corner_radius(mut self, radius: Pixels<f32>) -> Self {
        self.corner_radius = radius;
        self
    }

    /// Whether `point` lies inside the button — the single geometry
    /// source for rendering and hit-testing.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        self.bounds.contains(&point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_respects_bounds() {
        let button = Button::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(80.0, 30.0)),
            "Apply",
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        );
        assert!(button.hit(Vec2::<Pixels>::new(50.0, 25.0)));
        assert!(!button.hit(Vec2::<Pixels>::new(5.0, 25.0)));
        assert!(!button.hit(Vec2::<Pixels>::new(95.0, 25.0)));
    }
}
