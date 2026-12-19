//! Clipping on the cairo backend — the [`ClipOps`](crate::ops::ClipOps)
//! implementation for [`CairoTarget`](crate::cairo::CairoTarget), mapped
//! to cairo's native `save`/`clip`/`restore` stack, plus the
//! [`ClipSizeOps`] `Context` query.

mod ops;
mod size;

pub use size::ClipSizeOps;
