//! [`JointConstraint`] — the per-step solver rows of a joint, built
//! once per [`crate::World::step`] after the spring pass: anchor
//! geometry, effective masses, errors and the warm-start seed
//! application — the `Collision` counterpart for joints.

use crate::Body;
use crate::BodyArena;
use crate::BodyId;
use crate::Joint;
use crate::JointArena;
use crate::JointId;
use crate::JointKind;
use crate::SolverConfig;
use crate::joint::world_anchor;
use crate::solver::ConstraintError;
use crate::solver::EffectiveMass;
use crate::solver::JointRow;
use crate::solver::JointRowKind;
use crate::solver::JointRows;
use crate::solver::JointSeed;
use crate::solver::RowFeature;
use crate::solver::apply_row_impulse;
use crate::solver::seed_j;
use smearor_commons_geometry::Radians;
use smearor_commons_geometry::Vec2;

/// Angular rest-error slop — a joint pair only skips building when
/// the angle offset drifts under this too; position slop of linear
/// rows is `SolverConfig::slop`.
const ANGULAR_ERROR_SLOP: Radians = Radians::new(0.05);

/// The solver rows of one joint for this step — built at setup,
/// iterated by [`crate::BodyArena::resolve_joint_velocities`],
/// corrected by [`crate::BodyArena::correct_joint_positions`] and
/// harvested as the next step's [`JointSeed`].
#[derive(Debug)]
pub(crate) struct JointConstraint<U> {
    /// The joint these rows were built from — the seed key.
    pub(crate) joint: JointId,
    /// The endpoint bodies, in joint (not arena) order — the
    /// `two_mut_by_id` lookup of the passes.
    pub(crate) pair: (BodyId, BodyId),
    /// The active solver rows — named slots, no positional indexing.
    pub(crate) rows: JointRows<U>,
}

/// Rebuilds `constraints` from the live joints — the setup pass of
/// `World::step`, run after the explicit spring impulses and before
/// the iterations loop.
///
/// Per non-`Spring` joint: resolve endpoints (stale ids drop out),
/// sample world anchors and errors into the row slots, then re-apply
/// the joint's stored seed impulses as warm start. A pair is skipped
/// without rows when *both* endpoints are `resting` and every row
/// error sits under the slops — a joint with a moving
/// `Kinematic`/`Static` side always rebuilds, since those endpoints
/// never carry `resting`.
pub(crate) fn build_constraints<U: Copy>(
    joints: &JointArena<U>,
    bodies: &mut BodyArena<U>,
    seeds: &[JointSeed],
    config: &SolverConfig,
    constraints: &mut Vec<JointConstraint<U>>,
) {
    constraints.clear();
    for (joint_id, joint) in joints.iter() {
        if matches!(joint.kind, JointKind::Spring(_)) {
            continue;
        }
        let (Some(a), Some(b)) = (bodies.get(joint.body_a), bodies.get(joint.body_b)) else {
            continue;
        };
        let rows = build_rows(joint, a, b);
        // Rest rule: skip only when the joint is satisfied *and* both
        // sides sleep — a driven endpoint re-evaluates every step.
        let satisfied = rows.iter().all(|row| match row.kind {
            JointRowKind::Angular => row.error.as_f64().abs() <= ANGULAR_ERROR_SLOP.as_f64(),
            JointRowKind::Linear { .. } => row.error.as_f64().abs() <= config.slop.as_f64(),
        });
        if rows.len() == 0 || (a.resting && b.resting && satisfied) {
            continue;
        }
        let mut constraint = JointConstraint {
            joint: joint_id,
            pair: (joint.body_a, joint.body_b),
            rows,
        };
        // Warm start — re-apply last step's accumulated row impulses
        // so a settled constraint starts converged.
        let Some((a, b)) = bodies.two_mut_by_id(joint.body_a, joint.body_b) else {
            continue;
        };
        for row in constraint.rows.iter_mut() {
            let j = seed_j(seeds, joint_id, row.feature);
            if j == 0.0 {
                continue;
            }
            apply_row_impulse(a, b, row, j);
            row.accumulated = crate::solver::AccumulatedImpulse::new(j);
        }
        a.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
        b.settle_or_wake(config.rest_threshold, config.rest_angular_threshold);
        constraints.push(constraint);
    }
}

/// The solver rows of `joint` at the endpoints' current poses —
/// `K` denominators, signed errors and features included.
fn build_rows<U: Copy>(joint: &Joint<U>, a: &Body<U>, b: &Body<U>) -> JointRows<U> {
    let world_a = world_anchor(a, joint.anchor_a);
    let world_b = world_anchor(b, joint.anchor_b);
    let radius_a = world_a - a.position;
    let radius_b = world_b - b.position;
    let delta = world_b - world_a;
    let distance = delta.magnitude_f64();
    match &joint.kind {
        JointKind::Hinge | JointKind::Rigid => {
            let (normal_row, tangent_row) = if distance > f64::EPSILON {
                let normal = delta / distance;
                let tangent = normal.perpendicular();
                (
                    Some(JointRow::linear(
                        normal,
                        radius_a,
                        radius_b,
                        lever_mass(a, b, normal, radius_a, radius_b),
                        ConstraintError::new(distance),
                        RowFeature::Normal,
                        false,
                    )),
                    Some(JointRow::linear(
                        tangent,
                        radius_a,
                        radius_b,
                        lever_mass(a, b, tangent, radius_a, radius_b),
                        ConstraintError::ZERO,
                        RowFeature::Tangent,
                        false,
                    )),
                )
            } else {
                (None, None)
            };
            let angular = matches!(joint.kind, JointKind::Rigid).then(|| angular_row(a, b, angle_error(a, b, joint.captured.angle.as_f64())));
            JointRows {
                normal: normal_row,
                tangent: tangent_row,
                angular,
            }
        }
        JointKind::Slide { axis } => {
            let direction = Vec2::new(axis.as_f64().cos(), axis.as_f64().sin()).rotated(a.angle);
            let normal = direction.perpendicular();
            let error = delta.dot::<f64>(&normal) - joint.captured.offset.as_f64();
            JointRows {
                normal: Some(JointRow::linear(
                    normal,
                    radius_a,
                    radius_b,
                    lever_mass(a, b, normal, radius_a, radius_b),
                    ConstraintError::new(error),
                    RowFeature::Normal,
                    false,
                )),
                tangent: None,
                angular: Some(angular_row(a, b, angle_error(a, b, joint.captured.angle.as_f64()))),
            }
        }
        JointKind::Distance { min, max } => {
            let normal = if distance > max.as_f64() {
                // too far — pull together, axis a→b, one-sided like a contact
                let axis = delta / distance;
                Some(JointRow::linear(
                    axis,
                    radius_a,
                    radius_b,
                    lever_mass(a, b, axis, radius_a, radius_b),
                    ConstraintError::new(distance - max.as_f64()),
                    RowFeature::DistanceMax,
                    true,
                ))
            } else if distance < min.as_f64() {
                // too close — push apart, axis b→a
                let axis = if distance > f64::EPSILON { -delta / distance } else { Vec2::new(1.0, 0.0) };
                Some(JointRow::linear(
                    axis,
                    radius_a,
                    radius_b,
                    lever_mass(a, b, axis, radius_a, radius_b),
                    ConstraintError::new(min.as_f64() - distance),
                    RowFeature::DistanceMin,
                    true,
                ))
            } else {
                None
            };
            JointRows {
                normal,
                tangent: None,
                angular: None,
            }
        }
        JointKind::Spring(_) => JointRows::EMPTY,
    }
}

/// The effective mass along `axis` through the anchor levers — the
/// contact denominator `invM_a + invM_b + invI_a·(r_a×axis)² + invI_b·(r_b×axis)²`.
fn lever_mass<U: Copy>(a: &Body<U>, b: &Body<U>, axis: Vec2<U>, radius_a: Vec2<U>, radius_b: Vec2<U>) -> EffectiveMass {
    let cross_a: f64 = radius_a.cross(&axis);
    let cross_b: f64 = radius_b.cross(&axis);
    EffectiveMass::new(
        a.mobility.inverse_mass().as_f64()
            + b.mobility.inverse_mass().as_f64()
            + a.mobility.inverse_inertia().as_f64() * cross_a * cross_a
            + b.mobility.inverse_inertia().as_f64() * cross_b * cross_b,
    )
}

/// The angular equality row — `K = invI_a + invI_b`, error `0` when
/// the relative angle sits at the captured offset.
fn angular_row<U>(a: &Body<U>, b: &Body<U>, error: f64) -> JointRow<U> {
    JointRow::angular(
        EffectiveMass::new(a.mobility.inverse_inertia().as_f64() + b.mobility.inverse_inertia().as_f64()),
        ConstraintError::new(error),
    )
}

/// The relative-angle error `angle_b − angle_a − captured`, wrapped
/// to `[-π, π]`.
fn angle_error<U>(a: &Body<U>, b: &Body<U>, captured: f64) -> f64 {
    smearor_commons_geometry::RotationRad::new(b.angle.as_f64() - a.angle.as_f64() - captured)
        .normalized()
        .as_f64()
}
