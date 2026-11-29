//! Naive O(n²) pair enumeration with an AABB prefilter — sufficient
//! for `n ≲ 100` bodies on a board; a uniform grid is the documented
//! P4 upgrade.

use crate::ArenaIndex;
use crate::Body;
use smearor_commons_geometry::Vec2;

/// Enumerates candidate arena-index pairs in stable order, skipping
/// pairs of two non-`Dynamic` bodies (two immovable objects have
/// nothing to resolve) and pairs whose rotated-bounds AABBs do not
/// overlap — the cheap exclusion before the narrowphase.
pub(crate) fn pairs<U: Copy>(bodies: &[Option<Body<U>>]) -> Vec<(ArenaIndex, ArenaIndex)> {
    let bounds: Vec<Option<(Vec2<U>, Vec2<U>)>> = bodies
        .iter()
        .map(|slot| slot.as_ref().map(|body| body.collider.aabb(body.position, body.angle)))
        .collect();
    let mut pairs = Vec::new();
    for (a_index, a) in bounds.iter().enumerate() {
        let (Some((a_min, a_max)), Some(a_body)) = (a, &bodies[a_index]) else {
            continue;
        };
        for (b_index, b) in bounds.iter().enumerate().skip(a_index + 1) {
            let (Some((b_min, b_max)), Some(b_body)) = (b, &bodies[b_index]) else {
                continue;
            };
            if !a_body.mobility.is_dynamic() && !b_body.mobility.is_dynamic() {
                continue;
            }
            if a_max.x < b_min.x || b_max.x < a_min.x || a_max.y < b_min.y || b_max.y < a_min.y {
                continue;
            }
            pairs.push((ArenaIndex::new(a_index), ArenaIndex::new(b_index)));
        }
    }
    pairs
}
