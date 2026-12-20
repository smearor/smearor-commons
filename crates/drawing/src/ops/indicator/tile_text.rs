//! The [`TileText`] slot spec — a status tile's text line.

use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;

/// A status tile's text slot: content plus optional font, size and
/// anchor overrides. Empty text renders nothing.
#[derive(Clone, Copy)]
pub struct TileText<'a> {
    /// Text content.
    pub text: &'a str,
    /// Text font; `None` falls back to the backend's bitmap renderer.
    pub font: Option<&'a FontVec>,
    /// Fill color.
    pub color: Color<f64>,
    /// Font size override; `None` derives the slot kind's default.
    pub size: Option<Pixels<f32>>,
    /// Baseline anchor as a fraction of the tile height; `None` uses
    /// the slot kind's default.
    pub anchor: Option<Fraction>,
}

impl<'a> TileText<'a> {
    /// Creates a text slot for `text` in `color`.
    pub fn new(text: &'a str, color: impl Into<Color<f64>>) -> Self {
        Self {
            text,
            font: None,
            color: color.into(),
            size: None,
            anchor: None,
        }
    }

    /// Sets the text font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the font size override.
    pub fn with_size(mut self, size: Pixels<f32>) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the baseline anchor (height fraction).
    pub fn with_anchor(mut self, anchor: Fraction) -> Self {
        self.anchor = Some(anchor);
        self
    }
}
