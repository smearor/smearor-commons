//! GL-driven background effects (`glow` feature).
//!
//! [`Effect`] is the trait every procedural background implements
//! (`init_gl` / `tick` / `render` / `set_params` / `max_fps`) -
//! stateful shader simulations over [`Program`], [`Quad`] and
//! [`PingPong`], fed [`ContactEvent`]s by the host. Display-free:
//! `init_gl` takes a `glow::Context` the host created (GTK
//! `GLArea` via epoxy, smithay, headless EGL).
//!
//! [`EffectRegistry::stock`] maps the shipped names (`water`,
//! `blobs`, `matrix`, `space`) onto factories; [`Effect::set_params`] maps the
//! free-form JSON `params` object strictly onto the spec table.

mod contact;
mod contact_kind;
mod effect;
mod effects;
mod error;
mod palette;
mod params;
mod ping_pong;
mod program;
mod quad;
mod registry;
mod rng;

pub use contact::ContactEvent;
pub use contact_kind::ContactKind;
pub use effect::Effect;
pub use effects::Blobs;
pub use effects::BlobsParams;
pub use effects::GlyphSet;
pub use effects::Matrix;
pub use effects::MatrixParams;
pub use effects::Space;
pub use effects::SpaceParams;
pub use effects::Water;
pub use effects::WaterParams;
pub use error::GlError;
pub use palette::Palette;
pub use ping_pong::PingPong;
pub use program::Program;
pub use quad::Quad;
pub use registry::EffectFactory;
pub use registry::EffectRegistry;
pub use rng::Rng;
