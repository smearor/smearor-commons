//! The [`Panel`] container spec — filled rounded surface with
//! optional border and title band, the base chrome controls compose
//! over.

use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// A container surface: filled `bounds` with an optional accent-free
/// border and a title band. `Panel` carries no [`ControlState`] —
/// it is chrome, not an interactive element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    /// Bounding box of the surface.
    pub bounds: Rect<Pixels>,
    /// Surface fill color.
    pub fill: Color<f64>,
    /// Border color, `None` for a borderless panel.
    pub border_color: Option<Color<f64>>,
    /// Border stroke width in pixels.
    pub border_width: Pixels<f32>,
    /// Corner radius in pixels; `0` draws a sharp rectangle — on the
    /// raster backend corners facet as polygon edges (documented
    /// approximation).
    pub corner_radius: Pixels<f32>,
    /// Height of the lightened title band at the top; `0` disables it.
    pub title_height: Pixels<f32>,
}

impl Panel {
    /// Creates a filled panel over `bounds`.
    pub fn new(bounds: Rect<Pixels>, fill: Color<f64>) -> Self {
        Self {
            bounds,
            fill,
            border_color: None,
            border_width: Pixels::new(1.5),
            corner_radius: Pixels::new(0.0),
            title_height: Pixels::new(0.0),
        }
    }

    /// Adds a border stroke.
    pub fn with_border(mut self, color: Color<f64>, line_width: Pixels<f32>) -> Self {
        self.border_color = Some(color);
        self.border_width = line_width;
        self
    }

    /// Rounds the corners to `radius` pixels.
    pub fn with_corner_radius(mut self, radius: Pixels<f32>) -> Self {
        self.corner_radius = radius;
        self
    }

    /// Adds a lightened title band `height` pixels tall at the top.
    pub fn with_title_height(mut self, height: Pixels<f32>) -> Self {
        self.title_height = height;
        self
    }
}
