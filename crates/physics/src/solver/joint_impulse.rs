//! Explicit spring impulses — the soft joint pass of `World::step`,
//! run after the contact warm start and before the `iterations`
//! velocity loop so the converged contacts land on top of the spring
//! contribution.

use crate::Body;
use crate::BodyArena;
use crate::JointArena;
use crate::JointKind;
use crate::SolverConfig;
use crate::joint::world_anchor;
use crate::solver::EffectiveMass;
use crate::solver::JointConstraint;
use crate::solver::JointRow;
use crate::solver::JointRowKind;
use smearor_commons_geometry::Radians;
use smearor_commons_geometry::RotationRad;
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

impl<U> BodyArena<U> {
    /// One sequential-impulse pass over the joint constraints — runs
    /// `SolverConfig::iterations` times per step alongside the contact
    /// pass, before it (hard contacts get the last word of each
    /// iteration).
    ///
    /// Two-sided rows (`Hinge`/`Rigid`/`Slide` equalities) drive the
    /// row's relative velocity to zero with an unclamped accumulator —
    /// they push *and* pull. One-sided rows (`Distance` outside its
    /// band) clamp the accumulator `>= 0` and only fire while the pair
    /// approaches on the axis — the contact pattern without a
    /// restitution target. Angular rows drive `ω_rel → 0` directly on
    /// `angular_velocity` via `K_ang = invI_a + invI_b`.
    ///
    /// Sub-threshold velocities don't count as `applied` — like the
    /// contact bleed, a converged constraint set must not keep the
    /// early-out hot. Returns whether any impulse was applied.
    pub(crate) fn resolve_joint_velocities(&mut self, constraints: &mut [JointConstraint<U>], config: &SolverConfig) -> bool
    where
        U: Copy,
    {
        let mut applied = false;
        for constraint in constraints.iter_mut() {
            for row in constraint.rows.iter_mut() {
                if row.effective_mass == EffectiveMass::ZERO {
                    continue;
                }
                let Some((a, b)) = self.two_mut_by_id(constraint.pair.0, constraint.pair.1) else {
                    break;
                };
                match row.kind {
                    JointRowKind::Linear {
                        axis,
                        radius_a,
                        radius_b,
                        one_sided,
                    } => {
                        let normal_velocity: f64 = (b.velocity_at(radius_b) - a.velocity_at(radius_a)).dot(&axis);
                        let j = if one_sided {
                            if normal_velocity < 0.0 {
                                -normal_velocity / row.effective_mass.as_f64()
                            } else if row.accumulated.as_f64() > 0.0 && normal_velocity > config.rest_threshold.as_f64() {
                                // separating past the band — bleed the
                                // stored pull back out, clamped so the
                                // accumulator never goes negative
                                (-normal_velocity / row.effective_mass.as_f64()).max(-row.accumulated.as_f64())
                            } else {
                                0.0
                            }
                        } else if normal_velocity.abs() > config.rest_threshold.as_f64() {
                            -normal_velocity / row.effective_mass.as_f64()
                        } else {
                            0.0
                        };
                        if j != 0.0 {
                            applied = true;
                            row.accumulated += j;
                            let impulse = axis * j;
                            a.apply_impulse_at(-impulse, radius_a);
                            b.apply_impulse_at(impulse, radius_b);
                        }
                    }
                    JointRowKind::Angular => {
                        let relative = b.angular_velocity.as_f64() - a.angular_velocity.as_f64();
                        if relative.abs() > config.rest_angular_threshold.as_f64().abs() {
                            applied = true;
                            let j = -relative / row.effective_mass.as_f64();
                            row.accumulated += j;
                            a.angular_velocity = Radians::new(a.angular_velocity.as_f64() - a.mobility.inverse_inertia().as_f64() * j);
                            b.angular_velocity = Radians::new(b.angular_velocity.as_f64() + b.mobility.inverse_inertia().as_f64() * j);
                        }
                    }
                }
                a.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
                b.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
            }
        }
        applied
    }

    /// Baumgarte positional correction over the joint constraints —
    /// pushes each row's setup-sampled `error` toward zero by
    /// `β·max(0, |err| − slop)`, weighted by inverse masses. Unlike
    /// contacts the sign convention pulls *together* along the row
    /// axis, and angular rows correct the captured angle offset with
    /// no slop — joint drift accumulates without the correction
    /// (contacts skip angular correction because cards are single
    /// contacts; joints hold durable relations).
    ///
    /// Skipped entirely when [`SolverConfig::joint_position_correction`]
    /// is `false` — the hard-joint bypass for consumers that only want
    /// the velocity solve.
    pub(crate) fn correct_joint_positions(&mut self, constraints: &[JointConstraint<U>], config: &SolverConfig)
    where
        U: Copy,
    {
        if !config.joint_position_correction {
            return;
        }
        for constraint in constraints {
            for row in constraint.rows.iter() {
                let correction = config.baumgarte.as_f64() * (row.error.as_f64().abs() - config.slop.as_f64()).max(0.0) * row.error.as_f64().signum();
                if correction == 0.0 {
                    continue;
                }
                let Some((a, b)) = self.two_mut_by_id(constraint.pair.0, constraint.pair.1) else {
                    break;
                };
                match row.kind {
                    JointRowKind::Linear { axis, .. } => {
                        let inverse_mass_sum = a.mobility.inverse_mass() + b.mobility.inverse_mass();
                        if inverse_mass_sum == crate::InverseMass::ZERO {
                            continue;
                        }
                        // axis points from a toward b (or b→a on the
                        // `min` side): `a` moves along it, `b` against
                        // it — the pair closes the signed error
                        let push = axis * (correction / inverse_mass_sum.as_f64());
                        a.position += push * a.mobility.inverse_mass().as_f64();
                        b.position -= push * b.mobility.inverse_mass().as_f64();
                    }
                    JointRowKind::Angular => {
                        // no slop on the angle — drift is monotonic,
                        // never micro-jitter, so the whole `β·err`
                        // fraction corrects
                        let correction = config.baumgarte.as_f64() * row.error.as_f64();
                        let inverse_inertia_sum = a.mobility.inverse_inertia().as_f64() + b.mobility.inverse_inertia().as_f64();
                        if inverse_inertia_sum == 0.0 {
                            continue;
                        }
                        a.angle = RotationRad::new(a.angle.as_f64() + correction * a.mobility.inverse_inertia().as_f64() / inverse_inertia_sum);
                        b.angle = RotationRad::new(b.angle.as_f64() - correction * b.mobility.inverse_inertia().as_f64() / inverse_inertia_sum);
                    }
                }
            }
        }
    }
}

/// Applies the impulse `j` of `row` to both bodies — linear rows
/// impulse along `axis` at the stored levers, angular rows apply
/// `invI·j` directly to `angular_velocity`. Shared by the warm start,
/// the velocity pass and the seed re-application.
pub(crate) fn apply_row_impulse<U: Copy>(a: &mut Body<U>, b: &mut Body<U>, row: &JointRow<U>, j: f64) {
    match row.kind {
        JointRowKind::Linear { axis, radius_a, radius_b, .. } => {
            let impulse = axis * j;
            a.apply_impulse_at(-impulse, radius_a);
            b.apply_impulse_at(impulse, radius_b);
        }
        JointRowKind::Angular => {
            a.angular_velocity = Radians::new(a.angular_velocity.as_f64() - a.mobility.inverse_inertia().as_f64() * j);
            b.angular_velocity = Radians::new(b.angular_velocity.as_f64() + b.mobility.inverse_inertia().as_f64() * j);
        }
    }
}
