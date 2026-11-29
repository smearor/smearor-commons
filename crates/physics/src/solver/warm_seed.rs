//! [`WarmSeed`] — a live contact pair's accumulated normal impulses,
//! persisted as solver state so the next step can re-apply them
//! before iterating (warm starting).

use crate::BodyId;
use serde::Deserialize;
use serde::Serialize;

/// The warm-start seed of one contact pair: last step's accumulated
/// normal impulse per manifold feature. Serialized with the `World`
/// — warm impulses steer the following steps' dynamics, so dropping
/// them would break the snapshot's bit-identical replay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct WarmSeed {
    /// The canonical body pair.
    pub(crate) pair: (BodyId, BodyId),
    /// `(feature id, accumulated normal impulse)` per manifold point.
    /// Valid for `count` entries.
    pub(crate) impulses: [(u32, f64); 2],
    /// The manifold point count.
    pub(crate) count: usize,
}
