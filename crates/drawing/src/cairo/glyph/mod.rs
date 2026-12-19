//! The `ab_glyph` bridge layer — `path` replays font outlines as
//! cairo vector paths (the shared primitive behind the icon and
//! text capability impls), `style` carries the per-glyph ink and
//! size of a curved text.

pub mod path;
mod style;

pub use style::GlyphStyle;
