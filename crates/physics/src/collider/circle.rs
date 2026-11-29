//! [`Circle`] — the radial collider centered on the body pose.

use crate::PhysicsError;
use serde::Deserialize;
use serde::Serialize;
use std::marker::PhantomData;

/// A circular collider — radius in units `U`, centered on the body
/// pose (position + angle). Cheap to test and the right fit for
/// tokens, fingers and pucks.
///
/// [`Clone`]/[`Copy`]/[`PartialEq`] are manual impls: `PhantomData<U>`
/// carries no value, so `Circle<U>` must not derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Circle<U = ()> {
    /// The radius in units `U`.
    pub radius: f64,
    /// Phantom marker tagging the coordinate unit; not serialized.
    #[serde(skip)]
    unit: PhantomData<U>,
}

impl<U> Circle<U> {
    /// A circle of `radius` — [`PhysicsError::DegenerateCollider`]
    /// when the radius is not positive.
    pub fn new(radius: f64) -> Result<Self, PhysicsError> {
        if radius <= 0.0 {
            return Err(PhysicsError::DegenerateCollider {
                reason: "circle radius must be positive",
            });
        }
        Ok(Self { radius, unit: PhantomData })
    }
}

impl<U> Copy for Circle<U> {}

impl<U> Clone for Circle<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> PartialEq for Circle<U> {
    fn eq(&self, other: &Self) -> bool {
        self.radius == other.radius
    }
}
