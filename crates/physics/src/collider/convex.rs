//! [`Convex`] — the convex-polygon collider: vertices in units `U`
//! around the body origin, convexity validated at construction; the
//! rotation always comes from `Body::angle`.

use crate::PhysicsError;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A strictly convex polygon collider centered on the body pose —
/// `vertices` in units `U`, normalized to counterclockwise winding at
/// construction. The right fit for tokens with cut corners and
/// regular n-gons (hexes for a Catan board).
///
/// `Clone`/`PartialEq` are manual impls: the generic `U` only tags
/// the coordinate unit, so `Convex<U>` must not derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Convex<U = ()> {
    /// Local-space vertex ring in CCW order, in units `U`.
    pub vertices: Polygon<U>,
}

impl<U> Convex<U> {
    /// A convex polygon of `vertices` — normalized to CCW winding.
    /// [`PhysicsError::DegenerateCollider`] when fewer than 3 vertices
    /// form an area; [`PhysicsError::NonConvexCollider`] when the
    /// edge cross products are not strictly same-sign.
    pub fn new(mut vertices: Vec<Vec2<U>>) -> Result<Self, PhysicsError> {
        if vertices.len() < 3 {
            return Err(PhysicsError::DegenerateCollider {
                reason: "convex polygon needs at least 3 vertices",
            });
        }
        let mut signed_area = 0.0;
        for index in 0..vertices.len() {
            let next = vertices[(index + 1) % vertices.len()];
            signed_area += vertices[index].cross::<f64>(&next);
        }
        if signed_area.abs() < 1e-9 {
            return Err(PhysicsError::DegenerateCollider {
                reason: "convex polygon vertices are collinear",
            });
        }
        if signed_area < 0.0 {
            vertices.reverse();
        }
        for index in 0..vertices.len() {
            let first = vertices[(index + 1) % vertices.len()] - vertices[index];
            let second = vertices[(index + 2) % vertices.len()] - vertices[(index + 1) % vertices.len()];
            if first.cross::<f64>(&second) <= 1e-9 {
                return Err(PhysicsError::NonConvexCollider);
            }
        }
        Ok(Self {
            vertices: Polygon::new(vertices),
        })
    }

    /// The polygon in world space — vertices rotated by `angle`
    /// around `position`.
    pub(crate) fn polygon(&self, position: Vec2<U>, angle: RotationRad) -> Polygon<U> {
        Polygon::new(self.vertices.iter().map(|vertex| position + vertex.rotated(angle)).collect())
    }
}

impl<U> Clone for Convex<U> {
    fn clone(&self) -> Self {
        Self {
            vertices: self.vertices.clone(),
        }
    }
}

impl<U> PartialEq for Convex<U> {
    fn eq(&self, other: &Self) -> bool {
        self.vertices == other.vertices
    }
}
