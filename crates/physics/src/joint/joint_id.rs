//! [`JointId`] — the stable generational index into the `World` joint
//! arena.

use crate::ArenaIndex;
use crate::GenerationCounter;
use serde::Deserialize;
use serde::Serialize;

/// A stable generational index into the [`crate::World`] joint arena —
/// the [`crate::BodyId`] shape applied to joints.
///
/// Tombstones keep the [`ArenaIndex`] stable across
/// [`crate::World::remove_joint`]; the [`GenerationCounter`]
/// distinguishes a stale id from a slot that has since been reused.
/// Index-then-generation ordering is deterministic, so ids can key
/// sorted maps without leaking hash order into the sim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct JointId {
    /// The arena slot — also the stable iteration order.
    index: ArenaIndex,
    /// The slot generation the id was issued at.
    generation: GenerationCounter,
}

impl JointId {
    /// An id for `index` at `generation` — minted by `World` only.
    pub(crate) const fn new(index: ArenaIndex, generation: GenerationCounter) -> Self {
        Self { index, generation }
    }

    /// The arena slot index.
    pub const fn index(self) -> ArenaIndex {
        self.index
    }

    /// The slot generation.
    pub const fn generation(self) -> GenerationCounter {
        self.generation
    }
}
