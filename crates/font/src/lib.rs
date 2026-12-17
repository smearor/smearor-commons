//! Font metric utilities on [`ab_glyph`] fonts.
//!
//! Glyph scale fitting ([`glyph_fit_scale`]), bounds centering
//! ([`centered_glyph`]) and width truncation ([`truncate_text_to_width`]),
//! expressed in `smearor_commons_geometry` units ([`Pixels`], [`Vec2`],
//! [`Rect`]). These are the pure computations — font loading and caching
//! policy stay with the consumer.
//!
//! The `fontconfig` feature adds [`install`]/[`install_dir`]:
//! embedded-font extraction plus app-local fontconfig registration.

mod embedded_font;
mod glyph;
mod group;
#[cfg(feature = "fontconfig")]
mod install;
mod text;

pub use embedded_font::EmbeddedFont;
pub use glyph::centered_glyph;
pub use glyph::glyph_fit_scale;
pub use group::FontFamilyGroup;
pub use group::group_families;
#[cfg(feature = "fontconfig")]
pub use install::install;
#[cfg(feature = "fontconfig")]
pub use install::install_app;
#[cfg(feature = "fontconfig")]
pub use install::install_dir;
pub use text::truncate_text_to_width;
