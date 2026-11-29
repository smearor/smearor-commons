//! [`JointSeed`] — a joint's accumulated row impulses, persisted as
//! solver state so the next step can re-apply them before iterating
//! (warm starting, the [`crate::solver::WarmSeed`] pattern).

use crate::JointId;
use crate::solver::AccumulatedImpulse;
use crate::solver::JointRows;
use crate::solver::RowFeature;
use serde::Deserialize;
use serde::Serialize;

/// The warm-start seed of one joint: last step's accumulated impulse
/// per constraint row, keyed by the row's stable [`RowFeature`].
/// Serialized with the `World` — joint impulses steer the following
/// steps' dynamics, so dropping them would break the snapshot's
/// bit-identical replay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct JointSeed {
    /// The joint this seed belongs to — sort key of the store.
    pub(crate) joint: JointId,
    /// `(feature, accumulated impulse)` per solved row — valid for
    /// `count` entries.
    pub(crate) impulses: [(RowFeature, AccumulatedImpulse); 3],
    /// The solved-row count.
    pub(crate) count: usize,
}

impl JointSeed {
    /// Harvests a constraint's present rows into next step's seed —
    /// the feature/impulse pairs in slot order (normal, tangent,
    /// angular).
    pub(crate) fn from_rows<U>(joint: JointId, rows: &JointRows<U>) -> Self {
        let mut seed = Self {
            joint,
            impulses: [(RowFeature::Normal, AccumulatedImpulse::ZERO); 3],
            count: 0,
        };
        for row in rows.iter() {
            seed.impulses[seed.count] = (row.feature, row.accumulated);
            seed.count += 1;
        }
        seed
    }
}

/// The stored warm-start impulse for `feature` of `joint` — `0.0`
/// when the joint is unknown or the feature unmatched (a cold
/// constraint starts at zero either way; `Distance` rows whose
/// violation side flipped find no seed by feature and cold-start on
/// purpose).
pub(crate) fn seed_j(seeds: &[JointSeed], joint: JointId, feature: RowFeature) -> f64 {
    let Ok(slot) = seeds.binary_search_by_key(&joint, |seed| seed.joint) else {
        return 0.0;
    };
    seeds[slot].impulses[..seeds[slot].count]
        .iter()
        .find(|(stored, _)| *stored == feature)
        .map_or(0.0, |(_, j)| j.as_f64())
}
