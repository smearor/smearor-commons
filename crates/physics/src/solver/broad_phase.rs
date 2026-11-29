//! Naive O(n²) pair enumeration — sufficient for `n ≲ 100` bodies on
//! a board; a uniform grid is the documented P4 upgrade.

use crate::ArenaIndex;
use crate::Body;

/// Enumerates candidate arena-index pairs in stable order, skipping
/// pairs of two non-`Dynamic` bodies — two immovable objects have
/// nothing to resolve.
pub(crate) fn pairs<U>(bodies: &[Option<Body<U>>]) -> Vec<(ArenaIndex, ArenaIndex)> {
    let mut pairs = Vec::new();
    for (a_index, a_slot) in bodies.iter().enumerate() {
        let Some(a) = a_slot else { continue };
        for (b_index, b_slot) in bodies.iter().enumerate().skip(a_index + 1) {
            let Some(b) = b_slot else { continue };
            if !a.mobility.is_dynamic() && !b.mobility.is_dynamic() {
                continue;
            }
            pairs.push((ArenaIndex::new(a_index), ArenaIndex::new(b_index)));
        }
    }
    pairs
}
