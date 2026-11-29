//! Sequential impulse resolution — linear normal impulses plus
//! Baumgarte positional correction in P1; rotational and Coulomb
//! friction terms land in P2.

use crate::ArenaIndex;
use crate::Body;
use crate::Material;
use crate::SolverConfig;
use crate::Speed;
use crate::solver::narrow_phase::Collision;
use smearor_commons_geometry::Vec2;

/// One velocity pass over all collisions — sequential impulses, run
/// `SolverConfig::iterations` times per step.
///
/// For each contact the normal impulse `j = −(1+e)·vn / (invM1+invM2)`
/// fires only while the pair approaches (`vn < 0`); restitution
/// combines as `max`. Resting bodies that receive an impulse over the
/// rest threshold wake; under it they re-freeze at `v = 0` — a light
/// brush does not disturb a settled card.
pub(crate) fn resolve_velocities<U>(bodies: &mut [Option<Body<U>>], collisions: &[Collision<U>], config: &SolverConfig) {
    for collision in collisions {
        let (Some(a), Some(b)) = two_bodies_mut(bodies, collision.a, collision.b) else {
            continue;
        };
        let inverse_mass_a = a.mobility.inverse_mass();
        let inverse_mass_b = b.mobility.inverse_mass();
        let inverse_mass_sum = inverse_mass_a + inverse_mass_b;
        if inverse_mass_sum == 0.0 {
            continue;
        }
        let relative_velocity = b.velocity - a.velocity;
        let normal_velocity: f64 = relative_velocity.dot(&collision.normal);
        if normal_velocity >= 0.0 {
            continue;
        }
        let restitution = Material::combined_restitution(&a.material, &b.material).as_f64();
        let j = -(1.0 + restitution) * normal_velocity / inverse_mass_sum;
        a.velocity -= collision.normal * (j * inverse_mass_a);
        b.velocity += collision.normal * (j * inverse_mass_b);
        settle_or_wake(a, config);
        settle_or_wake(b, config);
    }
}

/// Baumgarte positional correction — pushes overlapping bodies apart
/// by `β·max(0, depth − slop)`, weighted by inverse masses so
/// immovable bodies never shift.
pub(crate) fn correct_positions<U>(bodies: &mut [Option<Body<U>>], collisions: &[Collision<U>], config: &SolverConfig) {
    for collision in collisions {
        let correction = config.baumgarte.as_f64() * (collision.depth.as_f64() - config.slop.as_f64()).max(0.0);
        if correction <= 0.0 {
            continue;
        }
        let (Some(a), Some(b)) = two_bodies_mut(bodies, collision.a, collision.b) else {
            continue;
        };
        let inverse_mass_sum = a.mobility.inverse_mass() + b.mobility.inverse_mass();
        if inverse_mass_sum == 0.0 {
            continue;
        }
        let push = collision.normal * (correction / inverse_mass_sum);
        a.position -= push * a.mobility.inverse_mass();
        b.position += push * b.mobility.inverse_mass();
    }
}

/// Wakes a resting body whose speed crossed the rest threshold, or
/// re-freezes it at `v = 0` when the contact impulse stayed a brush.
fn settle_or_wake<U>(body: &mut Body<U>, config: &SolverConfig) {
    if !body.resting {
        return;
    }
    if Speed::new(body.velocity.magnitude_f64()) >= config.rest_threshold {
        body.resting = false;
    } else {
        body.velocity = Vec2::new(0.0, 0.0);
    }
}

/// Two disjoint `&mut` handles into the arena — the pair index order
/// `a < b` holds by broadphase construction.
fn two_bodies_mut<U>(bodies: &mut [Option<Body<U>>], a: ArenaIndex, b: ArenaIndex) -> (Option<&mut Body<U>>, Option<&mut Body<U>>) {
    debug_assert!(a < b);
    let (head, tail) = bodies.split_at_mut(b.as_usize());
    (head[a.as_usize()].as_mut(), tail[0].as_mut())
}
