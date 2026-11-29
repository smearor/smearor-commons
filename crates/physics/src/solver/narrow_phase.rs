//! Narrowphase dispatch — circle×circle distance test, circle×polygon
//! closest-point and polygon×polygon SAT (see
//! `concepts/planned/PHYSICS.md`).

use crate::ArenaIndex;
use crate::Body;
use crate::Collider;
use crate::PenetrationDepth;
use crate::solver::sat;
use smearor_commons_geometry::Circle as GeometryCircle;
use smearor_commons_geometry::Vec2;

/// A raw collision between two arena slots — the internal solver
/// currency; `World::step` maps it onto public `Contact`s carrying
/// `BodyId`s.
pub(crate) struct Collision<U> {
    /// Arena index of the first body.
    pub(crate) a: ArenaIndex,
    /// Arena index of the second body.
    pub(crate) b: ArenaIndex,
    /// Contact normal, pointing from `a` toward `b`.
    pub(crate) normal: Vec2<U>,
    /// Penetration depth in units `U`.
    pub(crate) depth: PenetrationDepth,
    /// Contact points in world space — 1–2 support points of the
    /// contact feature.
    pub(crate) points: Vec<Vec2<U>>,
}

/// Computes the collision of a body pair at their current poses.
pub(crate) fn collide<U: Copy>(a_index: ArenaIndex, a: &Body<U>, b_index: ArenaIndex, b: &Body<U>) -> Option<Collision<U>> {
    let contact = match (&a.collider, &b.collider) {
        (Collider::Circle(circle_a), Collider::Circle(circle_b)) => circle_circle(a.position, circle_a.radius, b.position, circle_b.radius),
        (Collider::Circle(circle), _) => {
            let polygon = b.collider.polygon(b.position, b.angle)?;
            sat::circle_polygon(a.position, circle.radius, &polygon)
        }
        (_, Collider::Circle(circle)) => {
            let polygon = a.collider.polygon(a.position, a.angle)?;
            // Tested as circle→polygon, so the normal comes back
            // pointing b→a and needs flipping.
            let mut contact = sat::circle_polygon(b.position, circle.radius, &polygon)?;
            contact.normal = -contact.normal;
            Some(contact)
        }
        _ => {
            let polygon_a = a.collider.polygon(a.position, a.angle)?;
            let polygon_b = b.collider.polygon(b.position, b.angle)?;
            sat::sat(&polygon_a, &polygon_b, a.position, b.position)
        }
    }?;
    Some(Collision {
        a: a_index,
        b: b_index,
        normal: contact.normal,
        depth: contact.depth,
        points: contact.points,
    })
}

/// The distance test of two circles — the geometric overlap comes
/// from [`Circle::overlap`]; this maps it onto the solver's
/// `PolygonContact` currency.
fn circle_circle<U>(position_a: Vec2<U>, radius_a: f64, position_b: Vec2<U>, radius_b: f64) -> Option<sat::PolygonContact<U>> {
    let overlap = GeometryCircle::new(position_a, radius_a).overlap(&GeometryCircle::new(position_b, radius_b))?;
    Some(sat::PolygonContact {
        normal: overlap.normal,
        depth: PenetrationDepth::new(overlap.depth.as_f64()),
        points: vec![overlap.point],
    })
}
