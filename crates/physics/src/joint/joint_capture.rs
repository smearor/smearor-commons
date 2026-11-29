//! [`JointCapture`] — the pose offsets a joint records at
//! [`crate::World::insert_joint`], the lock targets the solved
//! constraints (MS2) hold against.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::RotationRad;

/// The pose offsets captured when a joint is inserted — solver state
/// the constraint kinds lock against, serialized with the joint so a
/// snapshot keeps them.
///
/// `angle` is the relative angle `angle_b − angle_a` at insert — the
/// lock target of `Rigid` and `Slide`. `offset` is the signed distance
/// of the anchor separation along the `Slide` axis normal at insert —
/// the rail's rest position. `Spring`, `Hinge` and `Distance` capture
/// nothing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct JointCapture<U = ()> {
    /// The relative angle at insert — the rotation lock target.
    pub(crate) angle: RotationRad,
    /// The anchor separation along the `Slide` axis normal at insert —
    /// the rail offset.
    pub(crate) offset: Distance<U>,
}

impl<U> JointCapture<U> {
    /// Nothing captured — `Spring`, `Hinge` and `Distance` carry no
    /// lock target.
    pub(crate) const ZERO: Self = Self {
        angle: RotationRad::ZERO,
        offset: Distance::ZERO,
    };
}
