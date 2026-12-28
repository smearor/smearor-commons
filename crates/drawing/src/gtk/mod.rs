//! GTK widget glue: factories that hand draw callbacks a typed
//! [`Size`] instead of two raw extents, and [`CachedScene`] - the
//! cached-content widget with a per-frame transform.

mod cached_scene;
mod drawing_area;
mod glyph_icon;

pub use cached_scene::CachedScene;
pub use drawing_area::drawing_area;
pub use drawing_area::drawing_target;
pub use glyph_icon::GlyphExt;
