//! World-anchor math — the body-local → world transform of a joint
//! anchor point.

use crate::Body;
use smearor_commons_geometry::Vec2;

/// The world-space position of `local` — an anchor in `body`'s local
/// (unrotated) frame: `position + rotate(local, angle)`.
pub(crate) fn world_anchor<U: Copy>(body: &Body<U>, local: Vec2<U>) -> Vec2<U> {
    body.position + local.rotated(body.angle)
}
