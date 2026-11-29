//! Separating-axis and closest-point tests for `Obb`/`Convex`
//! collider pairs — both expand to CCW world polygons via
//! `Collider::polygon`.
//!
//! SAT: edge normals of both polygons as axes, the minimal-overlap
//! axis gives normal + depth; contact points are the 1–2 endpoints of
//! the incident edge — deliberately no face clipping. Circles test
//! against the closest polygon feature instead.

use crate::PenetrationDepth;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Vec2;

/// The raw result of a polygon-involving narrowphase test.
pub(crate) struct PolygonContact<U> {
    /// Contact normal, pointing from the first shape toward the
    /// second.
    pub(crate) normal: Vec2<U>,
    /// Penetration depth in units `U`.
    pub(crate) depth: PenetrationDepth,
    /// Contact points in world space — the first `count` entries
    /// are the 1–2 support points of the incident feature.
    pub(crate) points: [Vec2<U>; 2],
    /// How many entries of `points` are valid — 1–2 by convention.
    pub(crate) count: usize,
}

/// The scalar interval a polygon covers on a SAT axis — in unit `U`,
/// the axis coordinate of the lowest/highest vertex projection.
struct Interval<U> {
    /// The lowest vertex projection on the axis.
    min: Distance<U>,
    /// The highest vertex projection on the axis.
    max: Distance<U>,
}

impl<U> Interval<U> {
    /// The length both intervals share on the axis — negative when
    /// the projections are separated.
    fn overlap(&self, other: &Self) -> Distance<U> {
        self.max.min(other.max) - self.min.max(other.min)
    }
}

/// The separating-axis test of two CCW world polygons with centers
/// `center_a`/`center_b`.
pub(crate) fn sat<U: Copy>(a: &Polygon<U>, b: &Polygon<U>, center_a: Vec2<U>, center_b: Vec2<U>) -> Option<PolygonContact<U>> {
    let mut min_overlap = Distance::new(f64::INFINITY);
    let mut best_axis = Vec2::new(1.0, 0.0);
    let mut axis_from_a = true;
    for (polygon, from_a) in [(a, true), (b, false)] {
        for axis in edge_axes(polygon) {
            let overlap = project(a, axis).overlap(&project(b, axis));
            if overlap < Distance::ZERO {
                return None;
            }
            if overlap < min_overlap {
                min_overlap = overlap;
                best_axis = axis;
                axis_from_a = from_a;
            }
        }
    }
    let mut normal = best_axis;
    let toward_b: f64 = (center_b - center_a).dot(&best_axis);
    if toward_b < 0.0 {
        normal = -normal;
    }
    let incident = incident_edge(if axis_from_a { b } else { a }, normal);
    Some(PolygonContact {
        normal,
        depth: PenetrationDepth::new(min_overlap.as_f64()),
        points: incident.0,
        count: incident.1,
    })
}

/// The closest-point test of a circle against a CCW world polygon —
/// normal points from the circle toward the polygon.
pub(crate) fn circle_polygon<U: Copy>(center: Vec2<U>, radius: f64, polygon: &Polygon<U>) -> Option<PolygonContact<U>> {
    let mut inside = true;
    let mut best_outward = Vec2::new(1.0, 0.0);
    let mut best_distance = f64::NEG_INFINITY;
    for segment in polygon.segments() {
        let outward = -(segment.to - segment.from).perpendicular().normalized();
        if outward.magnitude_f64() < 1e-9 {
            continue;
        }
        let distance: f64 = (center - segment.from).dot(&outward);
        if distance > 0.0 {
            inside = false;
        }
        if distance > best_distance {
            best_distance = distance;
            best_outward = outward;
        }
    }
    if inside {
        // Circle center inside the polygon: escape along the inward
        // normal of the least-distance face.
        let depth = PenetrationDepth::new(radius - best_distance);
        let point = center - best_outward * best_distance;
        return Some(PolygonContact {
            normal: -best_outward,
            depth,
            points: [point, point],
            count: 1,
        });
    }
    let closest = closest_point(center, polygon)?;
    let delta = closest - center;
    let distance = delta.magnitude_f64();
    if distance >= radius {
        return None;
    }
    let normal = if distance < 1e-9 { Vec2::new(1.0, 0.0) } else { delta / distance };
    Some(PolygonContact {
        normal,
        depth: PenetrationDepth::new(radius - distance),
        points: [closest, closest],
        count: 1,
    })
}

/// The normalized edge axes of a CCW polygon — degenerate edges
/// produce a sub-ε axis skipped by the `normalized()` ε-guard.
fn edge_axes<U: Copy>(polygon: &Polygon<U>) -> impl Iterator<Item = Vec2<U>> + '_ {
    polygon.segments().map(|segment| (segment.to - segment.from).perpendicular().normalized())
}

/// The projection interval of a polygon on an axis.
fn project<U>(polygon: &Polygon<U>, axis: Vec2<U>) -> Interval<U> {
    let mut interval = Interval {
        min: Distance::new(f64::INFINITY),
        max: Distance::new(f64::NEG_INFINITY),
    };
    for vertex in polygon.iter() {
        let projection = Distance::new(vertex.dot::<f64>(&axis));
        interval.min = interval.min.min(projection);
        interval.max = interval.max.max(projection);
    }
    interval
}

/// The 1–2 endpoints of the edge of `polygon` most facing `normal`
/// (the incident edge, no clipping) as array plus valid count.
fn incident_edge<U: Copy>(polygon: &Polygon<U>, normal: Vec2<U>) -> ([Vec2<U>; 2], usize) {
    let mut incident = None;
    let mut best_alignment = f64::NEG_INFINITY;
    for segment in polygon.segments() {
        // For CCW polygons `edge.perpendicular()` is the inward
        // normal — the edge facing the reference body aligns with
        // `normal`.
        let alignment: f64 = (segment.to - segment.from).perpendicular().normalized().dot(&normal);
        if alignment > best_alignment {
            best_alignment = alignment;
            incident = Some(segment);
        }
    }
    incident.map_or(([Vec2::new(0.0, 0.0); 2], 0), |segment| ([segment.from, segment.to], 2))
}

/// The closest boundary point of a polygon to `point`.
fn closest_point<U: Copy>(point: Vec2<U>, polygon: &Polygon<U>) -> Option<Vec2<U>> {
    polygon
        .segments()
        .filter_map(|segment| segment.nearest(&point).map(|nearest| nearest.point))
        .min_by(|a, b| a.distance_f64(&point).total_cmp(&b.distance_f64(&point)))
}
