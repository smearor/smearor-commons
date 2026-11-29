//! [`KinematicState`] — the pose-and-velocity payload that drives a
//! kinematic body from outside.

use crate::AngularVelocity;
use crate::Velocity;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// Pose plus motion state the consumer drives a `Kinematic` body
/// with — a drag loop, a finger on the touch surface. Rotation is
/// included so orbit drags (grabbing a card off-center) carry spin.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct KinematicState<U = ()> {
    /// World-space center.
    pub position: Vec2<U>,
    /// Pose rotation.
    pub angle: RotationRad,
    /// Linear velocity (`U` per second).
    pub velocity: Velocity<U>,
    /// Angular velocity (rad/s).
    pub angular_velocity: AngularVelocity,
}

impl<U> KinematicState<U> {
    /// A driver state — pose plus linear and angular velocity.
    pub fn new(position: Vec2<U>, angle: RotationRad, velocity: Velocity<U>, angular_velocity: AngularVelocity) -> Self {
        Self {
            position,
            angle,
            velocity,
            angular_velocity,
        }
    }
}
