//! Explicit spring impulses — the soft joint pass of `World::step`,
//! run after the contact warm start and before the `iterations`
//! velocity loop so the converged contacts land on top of the spring
//! contribution.

use crate::BodyArena;
use crate::JointArena;
use crate::JointKind;
use crate::SolverConfig;
use crate::joint::world_anchor;
use std::time::Duration;

/// Applies the explicit spring-damper impulse of every
/// [`JointKind::Spring`] joint — `F = −k·(dist − L)·n̂ − c·(v_rel·n̂)·n̂`
/// applied as `J = F·dt` at the world anchor points of both bodies.
///
/// The impulse is two-sided (springs push *and* pull, unlike
/// contacts); `apply_impulse_at` delivers the angular response through
/// the anchor lever, and `Kinematic`/`Static` endpoints absorb nothing
/// by construction (`InverseMass::ZERO`) — a leash on a kinematic
/// driver only moves the dynamic side. Bodies waking over the rest
/// thresholds are un-frozen by `settle_or_wake`; a light spring brush
/// re-freezes them.
///
/// Stability: explicit integration holds while `k·dt/m_eff < 2` —
/// stiffer springs need substeps (`step(dt/4)`).
pub(crate) fn apply_spring_impulses<U: Copy>(joints: &JointArena<U>, bodies: &mut BodyArena<U>, dt: Duration, config: &SolverConfig) {
    let dt = dt.as_secs_f64();
    for (_, joint) in joints.iter() {
        let JointKind::Spring(spring) = &joint.kind else {
            continue;
        };
        let Some((a, b)) = bodies.two_mut_by_id(joint.body_a, joint.body_b) else {
            continue;
        };
        let world_a = world_anchor(a, joint.anchor_a);
        let world_b = world_anchor(b, joint.anchor_b);
        let delta = world_b - world_a;
        let distance = delta.magnitude_f64();
        if distance <= f64::EPSILON {
            // coincident anchors have no line direction — zero force anyway.
            continue;
        }
        let normal = delta / distance;
        let radius_a = world_a - a.position;
        let radius_b = world_b - b.position;
        let relative: f64 = (b.velocity_at(radius_b) - a.velocity_at(radius_a)).dot(&normal);
        let force = -spring.stiffness.as_f64() * (distance - spring.rest_length.as_f64()) - spring.damping.as_f64() * relative;
        let impulse = normal * (force * dt);
        a.apply_impulse_at(-impulse, radius_a);
        b.apply_impulse_at(impulse, radius_b);
        a.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
        b.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
    }
}
