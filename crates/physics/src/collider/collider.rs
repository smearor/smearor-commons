//! [`Collider`] — the collision-shape enum of a body.

use crate::Circle;
use serde::Deserialize;
use serde::Serialize;

/// The collision shape of a body.
///
/// `Circle` only for now — `Obb` and `Convex` land with the SAT
/// narrowphase in P2. The orientation of shaped colliders always
/// comes from `Body::angle`; colliders carry extents only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum Collider<U = ()> {
    /// A circle centered on the body pose.
    Circle(Circle<U>),
}

impl<U> Collider<U> {
    /// The circle shape of the collider — `None` for `Obb`/`Convex`
    /// (land in P2).
    pub(crate) fn as_circle(&self) -> Option<&Circle<U>> {
        match self {
            Self::Circle(circle) => Some(circle),
        }
    }
}

impl<U> From<Circle<U>> for Collider<U> {
    fn from(circle: Circle<U>) -> Self {
        Self::Circle(circle)
    }
}
