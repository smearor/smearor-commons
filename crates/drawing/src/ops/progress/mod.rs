//! Deprecated alias module — the capability moved to
//! [`crate::ops::indicator`] as `DrawIndicatorOps`.
//!
//! Only the trait name changes; `Gauge`/`ProgressBar` re-export
//! undeprecated under [`crate::ops::indicator`].

#[deprecated(since = "0.2.0", note = "use `crate::ops::DrawIndicatorOps` instead")]
pub use crate::ops::indicator::DrawIndicatorOps as DrawProgressOps;
