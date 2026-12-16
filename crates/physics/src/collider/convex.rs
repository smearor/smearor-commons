//! [`Convex`] — the convex-polygon collider: vertices in units `U`
//! around the body origin, convexity validated at construction; the
//! rotation always comes from `Body::angle`.

use crate::PhysicsError;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Triangle;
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

impl<U: Copy> TryFrom<Polygon<U>> for Convex<U> {
    type Error = PhysicsError;

    /// A collider adopting a polygon's ring — redundant collinear
    /// vertices are dropped first ([`Polygon::without_collinear`]:
    /// clipping pipelines leave them mid-edge), then the strict
    /// [`Convex::new`] validation applies. A Voronoi cell (convex by
    /// construction) passes; a concave ring reports
    /// [`PhysicsError::NonConvexCollider`].
    fn try_from(vertices: Polygon<U>) -> Result<Self, Self::Error> {
        Self::new(vertices.without_collinear().0)
    }
}

impl<U: Copy> TryFrom<Triangle<U>> for Convex<U> {
    type Error = PhysicsError;

    /// A collider for a Delaunay shard triangle — degenerate
    /// (collinear) triangles report [`PhysicsError::DegenerateCollider`].
    fn try_from(triangle: Triangle<U>) -> Result<Self, Self::Error> {
        Self::try_from(triangle.to_polygon())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::VoronoiDiagram;

    #[test]
    fn voronoi_cells_convert_into_convex_colliders() {
        // A 2x2 site grid partitions the rect into four convex
        // cells - every cell converts.
        let bounds = Rect::<()>::new(Vec2::new(0.0, 0.0), Vec2::new(100.0, 100.0));
        let sites = vec![Vec2::new(25.0, 25.0), Vec2::new(75.0, 25.0), Vec2::new(25.0, 75.0), Vec2::new(75.0, 75.0)];
        for cell in &VoronoiDiagram::new(sites, bounds).cells {
            Convex::try_from(cell.polygon.clone()).expect("voronoi cells are convex");
        }
    }

    #[test]
    fn concave_polygon_is_rejected() {
        let concave = Polygon::new(vec![
            Vec2::<()>::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(2.0, 2.0),
            Vec2::new(0.0, 4.0),
        ]);
        assert!(matches!(Convex::try_from(concave), Err(PhysicsError::NonConvexCollider)));
    }

    #[test]
    fn triangle_converts_into_a_three_vertex_collider() {
        let triangle = Triangle::new(Vec2::<()>::new(0.0, 0.0), Vec2::new(4.0, 0.0), Vec2::new(0.0, 4.0));
        let convex = Convex::try_from(triangle).expect("non-degenerate triangle");
        assert_eq!(convex.vertices.len(), 3);
    }
}
