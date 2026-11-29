//! `Vec2`-based velocity and impulse aliases — semantic names for the
//! solver API without wrapper arithmetic getting in the way.

use smearor_commons_geometry::Radians;
use smearor_commons_geometry::Vec2;

/// Linear velocity in `U` per second — an alias, not a newtype: solver
/// math (damping, impulses, integration) stays free of wrapper noise.
pub type Velocity<U> = Vec2<U>;

/// An impulse in `U·s` — the [`crate::World::apply_impulse`] payload.
pub type Impulse<U> = Vec2<U>;

/// Angular velocity in rad/s.
pub type AngularVelocity = Radians;
