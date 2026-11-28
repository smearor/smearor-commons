//! The [`IconButton`] spec — a glyph on chrome, circular or
//! rectangular.

use crate::ops::ButtonShape;
use crate::ops::ControlState;
use crate::ops::IconInput;
use crate::ops::IconResolver;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// An icon-only button: `shape` picks the chrome (disc or rect),
/// `icon` picks the glyph (name through `resolve` or raw codepoint).
/// `state`/`accent` derive the same `ControlColors` the labeled
/// [`Button`](crate::Button) paints with.
#[derive(Clone, Copy)]
pub struct IconButton<'a> {
    /// Bounding box of the button chrome.
    pub bounds: Rect<Pixels>,
    /// Chrome geometry.
    pub shape: ButtonShape,
    /// How the glyph is addressed.
    pub icon: IconInput<'a>,
    /// Icon font; `None` falls back to the backend's placeholder for
    /// named icons, no-op for codepoints.
    pub font: Option<&'a FontVec>,
    /// Name → codepoint resolver for `IconInput::Named` — forwarded
    /// to [`DrawIconOps::draw_icon`](crate::ops::DrawIconOps::draw_icon).
    pub resolve: Option<&'a IconResolver<'a>>,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — chrome and glyph derive from
    /// it.
    pub accent: Color<f64>,
    /// Corner radius for `ButtonShape::Rect`; `0` draws sharp
    /// corners, ignored for `Circle`.
    pub corner_radius: Pixels<f32>,
}

impl<'a> IconButton<'a> {
    /// Creates an icon button.
    pub fn new(bounds: Rect<Pixels>, shape: ButtonShape, icon: IconInput<'a>, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            shape,
            icon,
            font: None,
            resolve: None,
            state,
            accent,
            corner_radius: Pixels::new(0.0),
        }
    }

    /// Sets the icon font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the name resolver for `IconInput::Named`.
    pub fn with_resolver(mut self, resolve: &'a IconResolver<'a>) -> Self {
        self.resolve = Some(resolve);
        self
    }

    /// Rounds the corners — `ButtonShape::Rect` only.
    pub fn with_corner_radius(mut self, radius: Pixels<f32>) -> Self {
        self.corner_radius = radius;
        self
    }

    /// The chrome disc for `ButtonShape::Circle` — inscribed into
    /// `bounds`.
    pub fn circle(&self) -> Circle<Pixels> {
        Circle::inscribed_in(&self.bounds)
    }

    /// Whether `point` hits the chrome — the disc for `Circle`, the
    /// rect for `Rect`.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        match self.shape {
            ButtonShape::Circle => self.circle().contains(&point),
            ButtonShape::Rect => self.bounds.contains(&point),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button() -> IconButton<'static> {
        IconButton::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(40.0, 40.0)),
            ButtonShape::Circle,
            IconInput::Codepoint('★'),
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
    }

    #[test]
    fn hit_respects_shape() {
        let circle = button();
        assert!(circle.hit(Vec2::<Pixels>::new(30.0, 30.0)));
        // Corner of bounds is outside the inscribed circle.
        assert!(!circle.hit(Vec2::<Pixels>::new(11.0, 11.0)));
        let rect = IconButton {
            shape: ButtonShape::Rect,
            ..button()
        };
        assert!(rect.hit(Vec2::<Pixels>::new(11.0, 11.0)));
        assert!(!rect.hit(Vec2::<Pixels>::new(55.0, 30.0)));
    }
}
