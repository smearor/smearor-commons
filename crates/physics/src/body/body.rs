//! [`Body`] — a simulated rigid body: pose, velocities, collider,
//! material.

use crate::AngularVelocity;
use crate::Collider;
use crate::Mass;
use crate::Material;
use crate::Mobility;
use crate::MomentOfInertia;
use crate::PhysicsError;
use crate::RestCounter;
use crate::Speed;
use crate::Velocity;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Radians;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A simulated rigid body.
///
/// `Dynamic` bodies integrate forces, damping and impulses;
/// `Kinematic` bodies integrate the velocity the consumer drives them
/// with but are immune to impulses; `Static` bodies never move.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Body<U = ()> {
    /// Mobility: `Dynamic` with finite mass, `Kinematic`/`Static`
    /// impulse-immune — the enum carries the mass invariant.
    pub mobility: Mobility,
    /// World-space center.
    pub position: Vec2<U>,
    /// Center at the previous step — the `prev → cur` interpolation
    /// source for render smoothing under fixed timesteps.
    pub prev_position: Vec2<U>,
    /// Pose rotation — the single source of collider orientation.
    pub angle: RotationRad,
    /// Rotation at the previous step — the `prev → cur`
    /// interpolation source.
    pub prev_angle: RotationRad,
    /// Linear velocity (`U` per second).
    pub velocity: Velocity<U>,
    /// Angular velocity (rad/s).
    pub angular_velocity: AngularVelocity,
    /// Collision shape.
    pub collider: Collider<U>,
    /// Surface response coefficients.
    pub material: Material,
    /// `true` while the body sits under the rest thresholds — freezes
    /// `v`/`ω` at `0` (no island sleep); woken by
    /// [`crate::World::apply_impulse`] or a contact impulse over the
    /// rest threshold. Only ever `true` on `Dynamic` bodies.
    pub resting: bool,
    /// Steps spent under the rest thresholds so far.
    pub(crate) rest_counter: RestCounter,
}

impl<U> Body<U> {
    /// A freely simulated body — [`PhysicsError::InvalidMass`] when
    /// `mass` or `inertia` is not positive.
    pub fn dynamic(mass: Mass, inertia: MomentOfInertia, collider: Collider<U>, material: Material) -> Result<Self, PhysicsError> {
        if mass.as_f64() <= 0.0 || inertia.as_f64() <= 0.0 {
            return Err(PhysicsError::InvalidMass { mass, inertia });
        }
        Ok(Self::new(Mobility::Dynamic { mass, inertia }, collider, material))
    }

    /// A consumer-driven body — a dragged card, a finger on the touch
    /// surface; pushed via [`crate::World::set_kinematic_state`].
    pub fn kinematic(collider: Collider<U>, material: Material) -> Self {
        Self::new(Mobility::Kinematic, collider, material)
    }

    /// An immovable body — a wall or table edge.
    pub fn static_body(collider: Collider<U>, material: Material) -> Self {
        Self::new(Mobility::Static, collider, material)
    }

    fn new(mobility: Mobility, collider: Collider<U>, material: Material) -> Self {
        Self {
            mobility,
            position: Vec2::new(0.0, 0.0),
            prev_position: Vec2::new(0.0, 0.0),
            angle: RotationRad::ZERO,
            prev_angle: RotationRad::ZERO,
            velocity: Vec2::new(0.0, 0.0),
            angular_velocity: Radians::ZERO,
            collider,
            material,
            resting: false,
            rest_counter: RestCounter::ZERO,
        }
    }

    /// The velocity of the body's material point at `offset` from its
    /// center — `v + ω×r` with `ω×r = ω·perpendicular(r)` in 2D.
    pub(crate) fn velocity_at(&self, offset: Vec2<U>) -> Vec2<U> {
        self.velocity + offset.perpendicular() * self.angular_velocity.as_f64()
    }

    /// Applies `impulse` at `offset` from the center — `Δv = j·invM`
    /// linear, `Δω = invI·cross(offset, j)` angular. Immovable bodies
    /// carry [`crate::InverseMass::ZERO`]/`InverseInertia::ZERO` and
    /// stay untouched by construction.
    pub(crate) fn apply_impulse_at(&mut self, impulse: Vec2<U>, offset: Vec2<U>) {
        self.velocity += impulse * self.mobility.inverse_mass().as_f64();
        self.angular_velocity = self.angular_velocity + Radians::new(self.mobility.inverse_inertia().as_f64() * offset.cross::<f64>(&impulse));
    }

    /// Wakes a resting body whose speed or spin crossed the rest
    /// thresholds, or re-freezes it at `v = ω = 0` when the impulse it
    /// just received stayed a light brush — called from impulse
    /// resolution.
    pub(crate) fn settle_or_wake(&mut self, speed_threshold: Speed, angular_threshold: AngularVelocity) {
        if !self.resting {
            return;
        }
        if Speed::new(self.velocity.magnitude_f64()) >= speed_threshold || self.angular_velocity.abs() >= angular_threshold.abs() {
            self.resting = false;
        } else {
            self.velocity = Vec2::new(0.0, 0.0);
            self.angular_velocity = Radians::ZERO;
        }
    }
}
