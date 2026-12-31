//! Text on the cairo backend — the [`Text`] draw spec (`label`), the
//! [`ToyFont`] selection (`toy`), the [`TextRing`] circle (`ring`) and
//! the [`DrawTextOps`](crate::ops::DrawTextOps) implementation plus
//! cairo-only extras on [`CairoTarget`](crate::cairo::CairoTarget)
//! (`ops`).

mod font_key;
mod label;
mod ops;
mod ring;
mod toy;

pub use font_key::FontKey;
pub use label::Text;
pub use label::centered_text_path;
pub use ring::TextRing;
pub use toy::ToyFont;
