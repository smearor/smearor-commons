//! The [`Badge`] spec — a counter disc attached to another element.

use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;

/// A small counter disc — the "3 unread" bubble anchored to an icon
/// or tile corner. `label` renders centered; an empty label draws
/// the plain disc.
#[derive(Debug, Clone, Copy)]
pub struct Badge<'a> {
    /// The badge disc.
    pub circle: Circle<Pixels>,
    /// Counter text — typically a short number; empty renders the
    /// bare disc.
    pub label: &'a str,
    /// Label font; `None` falls back to the backend's built-in font.
    pub font: Option<&'a FontVec>,
    /// Disc color.
    pub color: Color<f64>,
    /// Label color.
    pub ink: Color<f64>,
}

impl<'a> Badge<'a> {
    /// Creates a badge disc.
    pub fn new(circle: Circle<Pixels>, label: &'a str, color: Color<f64>, ink: Color<f64>) -> Self {
        Self {
            circle,
            label,
            font: None,
            color,
            ink,
        }
    }

    /// Sets the label font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Label size — half the disc diameter, minimum 6 px.
    pub fn font_size(&self) -> Pixels<f32> {
        Pixels::new((self.circle.radius as f32).max(6.0))
    }
}
