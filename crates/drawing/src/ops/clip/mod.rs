//! The [`ClipOps`] capability trait — scissored drawing inside a
//! rectangular clip stack.
//!
//! `ClipOps` is the optional clipping counterpart of the draw
//! families: deliberately outside [`DrawOps`](crate::ops::DrawOps),
//! because no widget default depends on it and not every backend can
//! scissor mid-stream. Stack semantics follow cairo's save/restore:
//! `push_clip` intersects `bounds` with the effective clip,
//! `pop_clip` restores the previous one.

use crate::ops::DrawBackend;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// Rectangular scissoring for draw targets: `push_clip` intersects
/// `bounds` with the current clip and pushes it on the stack,
/// `pop_clip` restores the previous clip. Every draw call issued
/// between the two is confined to the effective clip.
///
/// The raster backends implement this as an integer scissor stack on
/// the view (pixel-level — arbitrary shapes clip correctly); cairo
/// maps it to `ctx.save`/`rect.clip`/`ctx.restore`, inheriting
/// cairo's native stack.
pub trait ClipOps: DrawBackend {
    /// Intersects `bounds` with the effective clip and pushes it.
    fn push_clip(&mut self, bounds: Rect<Pixels>) -> Result<(), Self::Error>;

    /// Restores the clip from before the matching `push_clip`.
    /// Popping an empty stack is a graceful no-op on raster backends;
    /// cairo reports the unbalanced restore as an error.
    fn pop_clip(&mut self) -> Result<(), Self::Error>;
}

impl<T: ClipOps + ?Sized> ClipOps for &mut T {
    fn push_clip(&mut self, bounds: Rect<Pixels>) -> Result<(), Self::Error> {
        (**self).push_clip(bounds)
    }

    fn pop_clip(&mut self) -> Result<(), Self::Error> {
        (**self).pop_clip()
    }
}
