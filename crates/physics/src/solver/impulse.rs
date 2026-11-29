//! Sequential impulse resolution — normal impulses with rotational
//! terms, Coulomb-capped tangential friction, and Baumgarte
//! positional correction.

use crate::Body;
use crate::BodyArena;
use crate::Material;
use crate::SolverConfig;
use crate::solver::Solver;
use crate::solver::narrow_phase::Collision;
use smearor_commons_geometry::Vec2;

impl<U> Solver<U> for BodyArena<U> {
    /// One velocity pass over all collisions — sequential impulses, run
    /// `SolverConfig::iterations` times per step.
    ///
    /// Per contact point the normal impulse `j = −(1+e)·vn/K` fires
    /// only while the pair approaches (`vn < 0`), with the effective
    /// mass `K = invM1 + invM2 + invI1·(r1×n)² + invI2·(r2×n)²` —
    /// eccentric hits spin the body. Restitution combines as `max`.
    /// The tangential impulse is Coulomb-capped at `|jt| ≤ μ·j` with
    /// `μ = sqrt(μa·μb)`; `μ = 0` means frictionless.
    ///
    /// Resting bodies that receive an impulse over the rest threshold
    /// wake; under it they re-freeze at `v = ω = 0` — a light brush
    /// does not disturb a settled card.
    ///
    /// The pass accumulates normal impulses per contact point
    /// (`Collision::accumulated`): the seed is the warm start, each
    /// pass adds the delta that still approaches (`vn < 0`), and a
    /// separating point bleeds its stored impulse back toward the
    /// impact's `target` separating velocity instead of keeping a
    /// stale seed that would pull the pair together next step.
    ///
    /// Returns whether any impulse was applied — a pass without one
    /// is converged (no contact is approaching and no stored impulse
    /// overshot), so `World::step` stops iterating early instead of
    /// running all `iterations`.
    fn resolve_velocities(&mut self, collisions: &mut [Collision<U>], config: &SolverConfig) -> bool {
        let mut applied = false;
        for collision in collisions.iter_mut() {
            for i in 0..collision.count {
                let point = collision.points[i];
                let Some((a, b)) = self.two_mut(collision.a, collision.b) else {
                    break;
                };
                let inverse_mass_a = a.mobility.inverse_mass().as_f64();
                let inverse_mass_b = b.mobility.inverse_mass().as_f64();
                let inverse_inertia_a = a.mobility.inverse_inertia().as_f64();
                let inverse_inertia_b = b.mobility.inverse_inertia().as_f64();
                let radius_a = point - a.position;
                let radius_b = point - b.position;
                let cross_normal_a: f64 = radius_a.cross(&collision.normal);
                let cross_normal_b: f64 = radius_b.cross(&collision.normal);
                let effective_mass =
                    inverse_mass_a + inverse_mass_b + inverse_inertia_a * cross_normal_a * cross_normal_a + inverse_inertia_b * cross_normal_b * cross_normal_b;
                if effective_mass == 0.0 {
                    continue;
                }
                let normal_velocity: f64 = (b.velocity_at(radius_b) - a.velocity_at(radius_a)).dot(&collision.normal);
                if normal_velocity < 0.0 {
                    applied = true;
                    let restitution = Material::combined_restitution(&a.material, &b.material).as_f64();
                    if collision.target[i] == 0.0 {
                        // first approach seen this step — the target
                        // separating velocity for this impact
                        collision.target[i] = restitution * -normal_velocity;
                    }
                    let j = -(1.0 + restitution) * normal_velocity / effective_mass;
                    collision.accumulated[i] += j;
                    let impulse = collision.normal * j;
                    a.apply_impulse_at(-impulse, radius_a);
                    b.apply_impulse_at(impulse, radius_b);
                    let friction = Material::combined_friction(&a.material, &b.material).as_f64();
                    if friction > 0.0 && j > 0.0 {
                        apply_friction(a, b, collision.normal, radius_a, radius_b, friction * j);
                    }
                } else if collision.accumulated[i] > 0.0 {
                    // the stored impulse overshot what this point
                    // needs — bleed the excess back down toward the
                    // impact's target separating velocity (clamped so
                    // the accumulator never goes negative). Below the
                    // rest threshold the overshoot is noise — bleeding
                    // it would keep `applied` hot and defeat the
                    // early-out of a converged contact set.
                    let excess = normal_velocity - collision.target[i];
                    if excess > config.rest_threshold.as_f64() {
                        applied = true;
                        let j = (-excess / effective_mass).max(-collision.accumulated[i]);
                        collision.accumulated[i] += j;
                        let impulse = collision.normal * j;
                        a.apply_impulse_at(-impulse, radius_a);
                        b.apply_impulse_at(impulse, radius_b);
                    }
                }
                a.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
                b.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
            }
        }
        applied
    }

    /// Baumgarte positional correction — pushes overlapping bodies
    /// apart by `β·max(0, depth − slop)`, weighted by inverse masses so
    /// immovable bodies never shift. Linear only — no angular
    /// correction (cards are single contacts, stacking is a non-goal).
    fn correct_positions(&mut self, collisions: &[Collision<U>], config: &SolverConfig) {
        for collision in collisions {
            let correction = config.baumgarte.as_f64() * (collision.depth.as_f64() - config.slop.as_f64()).max(0.0);
            if correction <= 0.0 {
                continue;
            }
            let Some((a, b)) = self.two_mut(collision.a, collision.b) else {
                continue;
            };
            let inverse_mass_sum = a.mobility.inverse_mass() + b.mobility.inverse_mass();
            if inverse_mass_sum == crate::InverseMass::ZERO {
                continue;
            }
            let push = collision.normal * (correction / inverse_mass_sum.as_f64());
            a.position -= push * a.mobility.inverse_mass().as_f64();
            b.position += push * b.mobility.inverse_mass().as_f64();
        }
    }
}

/// Applies the Coulomb-capped tangential impulse for a contact —
/// `|jt| ≤ cap` with `cap = μ·j`.
fn apply_friction<U>(a: &mut Body<U>, b: &mut Body<U>, normal: Vec2<U>, radius_a: Vec2<U>, radius_b: Vec2<U>, cap: f64) {
    let tangent = normal.perpendicular();
    let cross_a: f64 = radius_a.cross(&tangent);
    let cross_b: f64 = radius_b.cross(&tangent);
    let inverse_mass_a = a.mobility.inverse_mass().as_f64();
    let inverse_mass_b = b.mobility.inverse_mass().as_f64();
    let inverse_inertia_a = a.mobility.inverse_inertia().as_f64();
    let inverse_inertia_b = b.mobility.inverse_inertia().as_f64();
    let effective_mass = inverse_mass_a + inverse_mass_b + inverse_inertia_a * cross_a * cross_a + inverse_inertia_b * cross_b * cross_b;
    if effective_mass == 0.0 {
        return;
    }
    let tangent_velocity: f64 = (b.velocity_at(radius_b) - a.velocity_at(radius_a)).dot(&tangent);
    let jt = (-tangent_velocity / effective_mass).clamp(-cap, cap);
    let impulse = tangent * jt;
    a.apply_impulse_at(-impulse, radius_a);
    b.apply_impulse_at(impulse, radius_b);
}
