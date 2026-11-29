//! [`JointRow`] — one equality row of a solved joint constraint.
//!
//! Solved joints ([`JointKind::Rigid`], [`JointKind::Hinge`],
//! [`JointKind::Slide`], [`JointKind::Distance`]) decompose into a
//! small set of rows the sequential-impulse solver treats like contact
//! constraints: the velocity pass drives the relative velocity along
//! each row to zero, the positional pass decays the sampled `error`
//! by Baumgarte. Accumulated impulses warm-start across steps via
//! [`JointSeed`] — and through it survive `serde` snapshots for a
//! bit-identical replay.
//!
//! [`JointSeed`]: crate::solver::JointSeed

use crate::solver::AccumulatedImpulse;
use crate::solver::ConstraintError;
use crate::solver::EffectiveMass;
use crate::solver::JointRowKind;
use crate::solver::RowFeature;
use smearor_commons_geometry::Vec2;

/// One equality row of a [`JointConstraint`]: a fixed axis direction
/// (linear) or the relative rotation (angular), its `K` denominator,
/// the signed violation, and the accumulated impulse.
///
/// [`JointConstraint`]: crate::solver::JointConstraint
#[derive(Debug, Clone, Copy)]
pub(crate) struct JointRow<U> {
    /// Linear or angular — carries the axis and lever arms for linear
    /// rows.
    pub(crate) kind: JointRowKind<U>,
    /// The inverse-mass denominator `K` — `0.0` degenerates the row
    /// (two unmovable endpoints cannot exchange impulse).
    pub(crate) effective_mass: EffectiveMass,
    /// The signed constraint violation sampled at setup.
    pub(crate) error: ConstraintError,
    /// The impulse accumulated over this step's passes — seeded by
    /// warm start, grown by iterations, stored as next step's seed.
    pub(crate) accumulated: AccumulatedImpulse,
    /// The stable warm-start identity — linear rows [`RowFeature::Normal`]
    /// /[`RowFeature::Tangent`], the angular row [`RowFeature::Angular`],
    /// `Distance` violations [`RowFeature::DistanceMax`]/[`RowFeature::DistanceMin`]
    /// so a flipped violation side cold-starts instead of applying a
    /// backwards seed.
    pub(crate) feature: RowFeature,
}

impl<U> JointRow<U> {
    /// Builds a linear row: axis, lever arms, `K`, and the signed
    /// violation.
    pub(crate) fn linear(
        axis: Vec2<U>,
        radius_a: Vec2<U>,
        radius_b: Vec2<U>,
        effective_mass: EffectiveMass,
        error: ConstraintError,
        feature: RowFeature,
        one_sided: bool,
    ) -> Self {
        Self {
            kind: JointRowKind::Linear {
                axis,
                radius_a,
                radius_b,
                one_sided,
            },
            effective_mass,
            error,
            accumulated: AccumulatedImpulse::ZERO,
            feature,
        }
    }

    /// Builds the angular row — no lever arms, `K = invI_a + invI_b`.
    pub(crate) fn angular(effective_mass: EffectiveMass, error: ConstraintError) -> Self {
        Self {
            kind: JointRowKind::Angular,
            effective_mass,
            error,
            accumulated: AccumulatedImpulse::ZERO,
            feature: RowFeature::Angular,
        }
    }
}
