//! The `Matrix` effect - `Matrix`, its params table and
//! the CPU-side [`GlyphAtlas`] the shader samples.

mod effect;
mod glyph_atlas;
mod params;

pub use effect::Matrix;
pub use params::GlyphSet;
pub use params::MatrixParams;
