//! The [`TileIcon`] slot spec — a status tile's resolved glyph slot.

use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;

/// A status tile's icon slot: a resolved glyph codepoint plus
/// optional color, size and anchor overrides.
#[derive(Clone, Copy)]
pub struct TileIcon<'a> {
    /// Unicode codepoint, resolved by the consumer.
    pub codepoint: char,
    /// Icon font; `None` falls back to the backend's icon placeholder.
    pub font: Option<&'a FontVec>,
    /// Fill color override; `None` uses the active-state default.
    pub color: Option<Color<f64>>,
    /// Icon size override; `None` derives `min(w, h) * 0.5` capped at
    /// [`crate::ops::STATUS_TILE_ICON_MAX`].
    pub size: Option<Pixels<f32>>,
    /// Vertical center anchor as a fraction of the tile height;
    /// `None` uses [`crate::ops::STATUS_TILE_ICON_ANCHOR`].
    pub anchor: Option<Fraction>,
}

impl<'a> TileIcon<'a> {
    /// Creates an icon slot for `codepoint`.
    pub fn new(codepoint: char) -> Self {
        Self {
            codepoint,
            font: None,
            color: None,
            size: None,
            anchor: None,
        }
    }

    /// Sets the icon font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the fill color override.
    pub fn with_color(mut self, color: impl Into<Color<f64>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the icon size override.
    pub fn with_size(mut self, size: Pixels<f32>) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the vertical center anchor (height fraction).
    pub fn with_anchor(mut self, anchor: Fraction) -> Self {
        self.anchor = Some(anchor);
        self
    }
}
