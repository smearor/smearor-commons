//! [`Obb`] — the oriented-box collider: half extents in units `U`;
//! the rotation always comes from `Body::angle`.

use crate::PhysicsError;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// An oriented box centered on the body pose — `half_extents` in
/// units `U`, rotated by `Body::angle`. The right fit for cards,
/// tiles and board edges.
///
/// `Clone`/`Copy`/`PartialEq` are manual impls: the generic `U` only
/// tags the coordinate unit, so `Obb<U>` must not derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Obb<U = ()> {
    /// Half extents along the box axes, in units `U`.
    pub half_extents: Vec2<U>,
}

impl<U> Obb<U> {
    /// A box of `half_extents` — [`PhysicsError::DegenerateCollider`]
    /// when any extent is not positive.
    pub fn new(half_extents: Vec2<U>) -> Result<Self, PhysicsError> {
        if half_extents.x <= 0.0 || half_extents.y <= 0.0 {
            return Err(PhysicsError::DegenerateCollider {
                reason: "obb half extents must be positive",
            });
        }
        Ok(Self { half_extents })
    }

    /// The box as a CCW polygon in world space — expanded from
    /// `half_extents` + `angle` around `position`.
    pub(crate) fn polygon(&self, position: Vec2<U>, angle: RotationRad) -> Polygon<U> {
        let half_extents = self.half_extents;
        Polygon::new(
            [
                Vec2::new(-half_extents.x, -half_extents.y),
                Vec2::new(half_extents.x, -half_extents.y),
                Vec2::new(half_extents.x, half_extents.y),
                Vec2::new(-half_extents.x, half_extents.y),
            ]
            .into_iter()
            .map(|corner| position + corner.rotated(angle))
            .collect(),
        )
    }
}

impl<U> Copy for Obb<U> {}

impl<U> Clone for Obb<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> PartialEq for Obb<U> {
    fn eq(&self, other: &Self) -> bool {
        self.half_extents == other.half_extents
    }
}
