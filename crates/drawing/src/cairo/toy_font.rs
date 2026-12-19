//! The [`ToyFont`] font selection.

use cairo::Context;
use cairo::FontSlant;
use cairo::FontWeight;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;

/// A cairo toy-font selection: `face` family at `size` pixels with
/// `slant`/`weight` - the `select_font_face` + `set_font_size`
/// configuration as a value (system font names like `"Sans"`).
#[derive(Debug, Clone, PartialEq)]
pub struct ToyFont {
    /// Font family name as cairo's toy API resolves it (`"Sans"`,
    /// `"Serif"`, `"Monospace"`, ...).
    pub face: String,
    /// Font size in pixels.
    pub size: Pixels<f32>,
    /// Font slant (`FontSlant::Normal`, `Italic`, `Oblique`).
    pub slant: FontSlant,
    /// Font weight (`FontWeight::Normal`, `Bold`).
    pub weight: FontWeight,
}

impl ToyFont {
    /// Creates a toy-font selection.
    pub fn new(face: impl Into<String>, size: Pixels<f32>, slant: FontSlant, weight: FontWeight) -> Self {
        Self {
            face: face.into(),
            size,
            slant,
            weight,
        }
    }

    /// Selects this font on `ctx` - the `select_font_face` +
    /// `set_font_size` pair every toy-API painter shares.
    pub fn apply(&self, ctx: &Context) {
        ctx.select_font_face(&self.face, self.slant, self.weight);
        ctx.set_font_size(self.size.as_f64());
    }

    /// `text`'s horizontal advance under this font - selects the
    /// font on `ctx` first, so the metric never depends on ambient
    /// font state.
    pub fn text_advance(&self, ctx: &Context, text: &str) -> Distance<Pixels> {
        self.apply(ctx);
        ctx.text_extents(text)
            .map(|extents| Distance::new(extents.x_advance()))
            .unwrap_or(Distance::ZERO)
    }
}
