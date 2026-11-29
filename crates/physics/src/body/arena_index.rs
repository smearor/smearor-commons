//! [`ArenaIndex`] — the slot index into the `World` body arena.

use serde::Deserialize;
use serde::Serialize;

/// The slot index of a body in the [`crate::World`] arena — the
/// stable half of a [`crate::BodyId`] and the iteration order of
/// [`crate::World::bodies`]. Pairs with
/// [`crate::GenerationCounter`], which distinguishes stale ids from
/// reused slots. Minted by `World` only — consumers receive indices
/// via [`crate::BodyId::index`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct ArenaIndex(usize);

impl ArenaIndex {
    /// An index for an arena slot — minted by `World` only.
    pub(crate) const fn new(index: usize) -> Self {
        Self(index)
    }

    /// The numeric slot index.
    pub const fn as_usize(self) -> usize {
        self.0
    }
}
