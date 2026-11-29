//! [`Collider`] — the collision-shape enum of a body.

use crate::Circle;
use crate::Convex;
use crate::Obb;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// The collision shape of a body.
///
/// The orientation of shaped colliders always comes from
/// `Body::angle`; colliders carry extents only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum Collider<U = ()> {
    /// A circle centered on the body pose.
    Circle(Circle<U>),
    /// An oriented box centered on the body pose.
    Obb(Obb<U>),
    /// A convex polygon centered on the body pose.
    Convex(Convex<U>),
}

impl<U> Collider<U> {
    /// The shape as a CCW polygon in world space — `None` for
    /// circles, which have no edge axes.
    pub(crate) fn polygon(&self, position: Vec2<U>, angle: RotationRad) -> Option<Polygon<U>> {
        match self {
            Self::Circle(_) => None,
            Self::Obb(obb) => Some(obb.polygon(position, angle)),
            Self::Convex(convex) => Some(convex.polygon(position, angle)),
        }
    }

    /// The axis-aligned bounding box `(min, max)` of the shape at the
    /// given pose — the broadphase prefilter.
    pub(crate) fn aabb(&self, position: Vec2<U>, angle: RotationRad) -> (Vec2<U>, Vec2<U>)
    where
        U: Copy,
    {
        match self {
            Self::Circle(circle) => {
                let extent = Vec2::new(circle.radius, circle.radius);
                (position - extent, position + extent)
            }
            Self::Obb(obb) => {
                let half = obb.half_extents.rotated_bounds(angle);
                (position - half, position + half)
            }
            Self::Convex(convex) => {
                let Some(bounds) = convex.polygon(position, angle).bounding_box() else {
                    return (position, position);
                };
                (bounds.min, bounds.max())
            }
        }
    }
}

impl<U> From<Circle<U>> for Collider<U> {
    fn from(circle: Circle<U>) -> Self {
        Self::Circle(circle)
    }
}

impl<U> From<Obb<U>> for Collider<U> {
    fn from(obb: Obb<U>) -> Self {
        Self::Obb(obb)
    }
}

impl<U> From<Convex<U>> for Collider<U> {
    fn from(convex: Convex<U>) -> Self {
        Self::Convex(convex)
    }
}
