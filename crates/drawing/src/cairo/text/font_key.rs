//! The [`FontKey`] - a [`ToyFont`]'s hashable identity for memo
//! tables.

use cairo::FontSlant;
use cairo::FontWeight;
use std::hash::Hash;
use std::hash::Hasher;

use super::ToyFont;

/// A [`ToyFont`]'s hashable identity - face, slant and weight as
/// a `Hash + Eq` value, for caches keyed per (text, font) like
/// the gsk glyph-path and glyph-advance memo tables. `FontSlant`
/// and `FontWeight` carry no `Hash`, so the implementation hashes
/// their `c_int` discriminants. The size stays out: it varies per
/// glyph while the selection does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontKey {
    /// The font family name.
    face: Box<str>,
    /// The slant - hashed via `cairo::ffi::cairo_font_slant_t`.
    slant: FontSlant,
    /// The weight - hashed via `cairo::ffi::cairo_font_weight_t`.
    weight: FontWeight,
}

impl Hash for FontKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.face.hash(state);
        state.write_i32(cairo::ffi::cairo_font_slant_t::from(self.slant));
        state.write_i32(cairo::ffi::cairo_font_weight_t::from(self.weight));
    }
}

impl From<&ToyFont> for FontKey {
    /// The font's identity - face, slant and weight, without the
    /// size (see the type docs).
    fn from(font: &ToyFont) -> Self {
        Self {
            face: font.face.clone().into_boxed_str(),
            slant: font.slant,
            weight: font.weight,
        }
    }
}
