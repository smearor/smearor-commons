//! GSK render-node ops - the [`gtk4::gsk`]-based counterpart of
//! [`crate::cairo`]'s primitives, for painters that emit scene
//! graphs on a [`gtk4::Snapshot`] instead of rasterizing into a
//! cairo surface.
//!
//! Two pieces share this module:
//!
//! - [`paths`]: building [`gsk::Path`] geometry - replaying cairo
//!   path construction on a recording surface, and the thread-local
//!   path cache. GSK tessellates a `gsk::Path` once per path object,
//!   so re-creating identical geometry every frame forces periodic
//!   re-tessellation stalls; the cached builders return the same
//!   path object and let GSK's own caches hit.
//! - [`shapes`]: the [`AppendPrimitiveOps`] extension trait - the
//!   `append_*` primitives (`arc`/`fill`/`stroke`/texture idioms as
//!   render nodes, translating cached origin paths into place via
//!   the snapshot transform).

mod glyph_advance;
mod paths;
mod quantized;
mod shapes;
mod text;

pub use glyph_advance::GlyphAdvance;
pub use paths::PathShape;
pub use paths::cairo_path;
pub use quantized::Quantized;
pub use shapes::AppendPrimitiveOps;
pub use text::AppendTextOps;
