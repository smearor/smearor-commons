//! Narrowphase dispatch — circle×circle in P1; OBB/Convex SAT lands
//! in P2 (see `concepts/planned/PHYSICS.md`).

use crate::ArenaIndex;
use crate::Body;
use crate::PenetrationDepth;
use smearor_commons_geometry::Vec2;

/// A raw collision between two arena slots — the internal solver
/// currency; `World::step` maps it onto public `Contact`s carrying
/// `BodyId`s.
pub(crate) struct Collision<U> {
    /// Arena index of the first body.
    pub(crate) a: ArenaIndex,
    /// Arena index of the second body.
    pub(crate) b: ArenaIndex,
    /// Contact normal, pointing from `a` toward `b`.
    pub(crate) normal: Vec2<U>,
    /// Penetration depth in units `U`.
    pub(crate) depth: PenetrationDepth,
    /// Contact point — the midpoint of the overlap.
    pub(crate) point: Vec2<U>,
}

/// Computes the collision of a body pair at their current poses.
pub(crate) fn collide<U>(a_index: ArenaIndex, a: &Body<U>, b_index: ArenaIndex, b: &Body<U>) -> Option<Collision<U>> {
    let (Some(circle_a), Some(circle_b)) = (a.collider.as_circle(), b.collider.as_circle()) else {
        return None;
    };
    let delta = b.position - a.position;
    let distance_squared = delta.x * delta.x + delta.y * delta.y;
    let radius_sum = circle_a.radius + circle_b.radius;
    if distance_squared >= radius_sum * radius_sum {
        return None;
    }
    let distance = distance_squared.sqrt();
    let normal = if distance < 1e-9 { Vec2::new(1.0, 0.0) } else { delta / distance };
    let depth = PenetrationDepth::new(radius_sum - distance);
    let point = a.position + normal * (circle_a.radius - depth.as_f64() * 0.5);
    Some(Collision {
        a: a_index,
        b: b_index,
        normal,
        depth,
        point,
    })
}
